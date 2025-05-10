use std::collections::{HashMap, HashSet};

use petgraph::graph::NodeIndex;
use petgraph::visit::EdgeRef;

use crate::cfg_v2::types::{CfgEdgeType, CfgVarOrigin, CfgVarType};
use crate::codegen::traits::{Assemble, AssembleBlock, AssembleProgram};
use crate::codegen::types::immediates::{Immediate, ImmediateSize};
use crate::codegen::types::instructions::{
    DataMoveInst, DirectiveInst, InstOpSize, InstOpValue, Instruction, JumpTarget, ProcCallInst,
};
use crate::codegen::types::labels::Label;
use crate::codegen::types::locations::{Location, StackManager};
use crate::codegen::types::memory::MemoryLocation;
use crate::codegen::types::program::{AssemblyProgram, CodeBlock, CodeSection, DataSection};
use crate::codegen::types::registers::{ARGUMENT_REGISTERS, CALLEE_SAVED_REGISTERS};
use crate::regalloc::registers::REGALLOC_REGS;
use crate::regalloc::types::{SsaRegBasicBlock, SsaRegInstruction, SsaRegProgram};
use crate::ssa::types::SsaVariable;

use super::functions::assemble_method_call;
use super::operations::{assemble_binop, assemble_cast};
use super::variables::{assemble_array_read, assemble_array_write, assemble_assign};
use super::spills::{assemble_spill, assemble_reload};
// TODO handle control dropped
// impl Assemble for CfgIrControlDroppedError {
//     fn to_inst_sequence(
//         &self,
//         _table: &mut AsmLookupTable,
//         _mapping: &BlockLabelMapping,
//     ) -> Vec<Instruction> {
//         vec![]
//     }
// }

// Only called on
impl Assemble for SsaRegInstruction {
    fn to_inst_sequence(
        &self,
        table: &mut StackManager,
        method_entries: HashMap<String, usize>,
    ) -> Vec<Instruction> {
        match self {
            SsaRegInstruction::Assign { dest, source } => {
                assemble_assign(table, dest.clone(), source.clone())
            }
            SsaRegInstruction::ArrayRead { dest, arr, index } => {
                assemble_array_read(table, dest.clone(), arr.clone(), index.clone())
            }
            SsaRegInstruction::ArrayWrite { arr, index, value } => {
                assemble_array_write(table, arr.clone(), index.clone(), value.clone())
            }
            SsaRegInstruction::StringAssign { .. } => {
                panic!("should not call to_inst_sequence on string assign")
            }
            SsaRegInstruction::VariableDef(..) => {
                panic!("should not call to_inst_sequence on variable def")
            }
            SsaRegInstruction::ArrayDef { .. } => {
                panic!("should not call to_inst_sequence on array def")
            }
            SsaRegInstruction::ArgumentDef { .. } => {
                panic!("should not call to_inst_sequence on argument def")
            }
            SsaRegInstruction::BinaryOp {
                dest,
                op,
                left,
                right,
            } => assemble_binop(table, dest.clone(), op.clone(), left.clone(), right.clone()),
            SsaRegInstruction::Cast { dest, source } => {
                assemble_cast(table, dest.clone(), source.clone())
            }
            SsaRegInstruction::MethodCall {
                dest,
                method_name,
                args,
            } => assemble_method_call(
                table,
                dest.clone(),
                method_name.clone(),
                method_entries.get(method_name).copied(),
                args.clone(),
            ),
            SsaRegInstruction::Return(_) => {
                panic!("should not call to_inst_sequence on return")
            }
            SsaRegInstruction::ControlDroppedError(_) => {
                panic!("should not call to_inst_sequence on control dropped error")
            }
            SsaRegInstruction::Spill(ssa_reg_variable) => {
                assemble_spill(table, ssa_reg_variable.clone())
            }
            SsaRegInstruction::Reload(ssa_reg_variable) => {
                assemble_reload(table, ssa_reg_variable.clone())
            }
        }
    }
}

// Should only be called on blocks that are not global declarations or the exit block?
// returns a codeblock, the number of allocations in the prefix, and a new lookup table.
// last one is a String if a control dropped error was encountered
// the one before that is whether a return was encountered
impl AssembleBlock for SsaRegBasicBlock {
    fn to_code_block(
        &self,
        table: &mut StackManager,
        node_index: usize,
        method_entries: HashMap<String, usize>,
        num_alloc_cumulative: usize,
    ) -> (CodeBlock, usize, StackManager, bool, Option<String>) {
        let mut table = table.clone();
        let mut instructions = Vec::new();
        let mut num_alloc = num_alloc_cumulative; // Keep track of number of times allocate_* was called on the table -- we free the memory at the very end of the method
        if self.is_method_entry_block {
            // First, perform the pre-call ritual
            instructions.extend(Instruction::pre_call_ritual());
            // This will realign the stack pointer, since `call` already made it an odd offset (by pushing return address)
            // Save callee-saved registers
            instructions.push(Instruction::Comment(
                "saving callee-saved registers to the stack".to_string(),
            ));
            for id in CALLEE_SAVED_REGISTERS {
                instructions.push(Instruction::stack_push_reg(id));
            }
            table.allocate_pushed_vars(CALLEE_SAVED_REGISTERS.len());
            num_alloc += 1;
        }

        // ------ Allocating space on the stack for variables ------
        // Filter out the variable defs: arguments, regular variables, arrays
        let (all_args, all_vars, arrays) = self.filter_var_defs();
        let total_array_vars = arrays.iter().map(|(_, size)| size).sum::<usize>();
        // Separate args and vars into registered and non-registered ones
        let mut stack_args = Vec::new();
        let mut reg_args = Vec::new();
        for (arg_num, arg) in all_args.iter().enumerate() {
            if arg.dest_reg.is_none() {
                stack_args.push((arg.ssa_var.clone(), arg_num))
            } else {
                reg_args.push((arg.ssa_var.clone(), arg.dest_reg.unwrap(), arg_num))
            }
        }
        let mut stack_vars = Vec::new();
        let mut reg_vars = Vec::new();
        for var in all_vars.iter() {
            if var.dest_reg.is_none() {
                stack_vars.push(var.ssa_var.clone())
            } else {
                reg_vars.push((var.ssa_var.clone(), var.dest_reg.unwrap()))
            }
        }
        // Arrays always go on the stack.
        // Argument defs might get assigned a register, although it's not always the one they originate in.
        // Vars might get a register.

        // Number of variables = #args without registers + #local vars without registers + #sum(array lengths)
        let mut num_stack_vars = stack_args.len() + stack_vars.len() + total_array_vars;

        // If number of variables is odd, we need to tack on a dummy variable, to make sure the stack is 16-byte aligned
        if num_stack_vars % 2 == 1 {
            instructions.push(Instruction::Comment(String::from(
                "one dummy variable needed for stack alignment",
            )));
            table.allocate_dummy_var();
            num_stack_vars += 1;
            num_alloc += 1;
            // Don't actually need any push instructions, because we don't need to do anything with the allocated space.
        }

        // Only bother with stack management if there are a nonzero number of variables
        if num_stack_vars > 0 {
            // Allocate space on the stack, decrementing the stack pointer
            instructions.push(Instruction::Comment(format!(
                "make space on stack for {} variables; args: {:?}; locals: {:?}; arrays: {:?}",
                num_stack_vars, stack_args, stack_vars, arrays
            )));
            instructions.push(Instruction::alloc_stack_var_space(num_stack_vars));

            // Modify the lookup table: first locations for arrays, then local vars, then args
            for (var, length) in arrays.clone() {
                table.allocate_array(var, length);
                num_alloc += 1;
            }
            table.allocate_vars(stack_vars.clone());
            table.allocate_vars(stack_args.iter().map(|(var, _)| var.clone()).collect());
            num_alloc += 2;

            // // For all the *register* args, we need to move the right value into the register they're assigned to.
            // // We achieve this by pushing them onto the stack, and then moving them into the correct register.
            // for (var, id, arg_num) in reg_args {
            //     //
            // }

            // // All argument values must end up on the stack, so we need to explicitly move them
            // for (i, arg_name) in args.iter().enumerate() {
            //     if i == 0 {
            //         instructions.push(Instruction::Comment(String::from(
            //             "move arguments from registers to the stack",
            //         )))
            //     }
            //     if i < ARGUMENT_REGISTERS.len() {
            //         // Move arguments from the first 6 registers to their stack locations
            //         instructions.extend(Instruction::move_sequence(
            //             InstOpValue::make_register(ARGUMENT_REGISTERS[i]),
            //             table.get_num_var_location(arg_name.clone()),
            //         ));
            //     } else {
            //         stack_args.push(arg_name.clone());
            //     }
            // }
        }

        // Basically, two axes:
        // The first 6 arguments are in registers, and after that they're on the stack.
        // Some of the args get assigned to registers; others get assigned to stack locations.
        // We need to handle all of these properly.

        // So let's take the first <= 6 arguments and push them onto the stack.
        // We'll pop all of them -- either we'll route them to the proper register, or we'll route them to the stack location they should be in.

        let num_args_in_registers = all_args.len().min(6);
        for i in 0..num_args_in_registers {
            instructions.push(Instruction::stack_push_reg(ARGUMENT_REGISTERS[i]));
            table.allocate_dummy_var();
            num_alloc += 1;
        }
        // Now pop them.
        for i in (0..num_args_in_registers).into_iter().rev() {
            // For a given arg index, need to determine if it should go in a register or on the stack.
            let mut register_match = false;
            for (_arg, id, arg_num) in reg_args.clone() {
                if i == arg_num {
                    // Found a match -- this one goes in a register.
                    instructions.push(Instruction::stack_pop_reg(id));
                    table.deallocate_latest();
                    num_alloc -= 1;
                    register_match = true;
                    break;
                }
            }
            if register_match {
                continue;
            }
            // So it must go on the stack.
            // The table kept track of locations for us. So we need to extract back the SsaVariable in order to figure out where in the table it must be.
            let var = all_args[i].ssa_var.clone();
            instructions.push(Instruction::stack_pop_reg(REGALLOC_REGS[0])); // Pop into scratch1
            table.deallocate_latest();
            num_alloc -= 1;
            instructions.push(Instruction::make_mov(
                InstOpValue::make_scratch1(),
                table.get_num_var_location(var),
            ))
        }

        // We're back. Let's look at the arguments that got passed to us on the stack.
        // First consider the ones that should go in registers.
        for (_var, id, arg_num) in reg_args {
            if arg_num >= 6 {
                // This is an argument that got passed on the stack, but should go in a register.
                let base_offset_bytes: i32 = 16;
                let arg_offset_bytes = base_offset_bytes + 8 * (arg_num as i32 - 6);
                let total_offset_bytes = arg_offset_bytes + 8 * num_stack_vars as i32;
                let source = InstOpValue::make_stack_variable(total_offset_bytes);
                instructions.push(Instruction::make_mov(source, Location::make_register(id)));
            }
        }
        // Next, moving from stack to other stack location.
        for (var, arg_num) in stack_args {
            if arg_num >= 6 {
                // This is an argument that got passed on the stack, but should go to another stack location.
                let base_offset_bytes: i32 = 16;
                let arg_offset_bytes = base_offset_bytes + 8 * (arg_num as i32 - 6);
                let total_offset_bytes = arg_offset_bytes + 8 * num_stack_vars as i32;
                let source = InstOpValue::make_stack_variable(total_offset_bytes);
                let dest = table.get_num_var_location(var);
                instructions.extend(Instruction::move_sequence(source, dest));
            }
        }

        // // For all the *register* args, we need to move the right value into the register they're assigned to.
        // // Separate register arguments into prefix (arg_num < 6) and suffix
        // let (reg_args_prefix, reg_args_suffix): (Vec<_>, Vec<_>) =
        //     reg_args.iter().partition(|(_, _, arg_num)| *arg_num < 6);

        // // Push the arguments that are stored in registers onto the stack.
        // for (var, id, arg_num) in reg_args_prefix {
        //     instructions.push(Instruction::stack_push_reg(ARGUMENT_REGISTERS[*arg_num]));
        // }
        // // Then pop them back into the requisite registers.
        // for (var, id, arg_num) in reg_args_prefix.iter().rev() {
        //     instructions.push(Instruction::stack_pop_reg(*id));
        // }

        // // For reg_args_suffix, we need to read from a memory location and move it into a register.

        // // And then for the stack_args, we need to

        // // We achieve this by pushing them onto the stack, moving them into the correct register.
        // // reg_vars we don't need to worry about.
        // // reg_args we have two cases: arg_num < 6 or arg_num >= 6.
        // for (i, (var, id, arg_num)) in reg_args.iter().enumerate() {
        //     if *arg_num < 6 {
        //         // just push the corresponding register onto the stack
        //         instructions.push(Instruction::stack_push_reg(ARGUMENT_REGISTERS[*arg_num]));
        //         table.allocate_dummy_var();
        //         num_alloc += 1;
        //     } else {
        //         //
        //     }
        // }

        // instructions.push(Instruction::Comment(String::from(
        //     "moving stack arguments to their new stack location",
        // )));
        // Because *we are getting called*, the caller already pushed in reverse order; popping in the canonical order is the opposite
        // for (i, arg_name) in stack_args.iter().enumerate() {
        //     // Arguments beyond the 6th were pushed onto the stack, with the last one topmost; must read from *original* stack position and move to new allocated position. Local variables already allocated a position

        //     // we need an offset of -16 to start with, because %rsp had `call` and then pre-call ritual
        //     let base_offset_bytes: i32 = 16;
        //     let arg_offset_bytes = base_offset_bytes + 8 * i as i32; // Offset from the *original* stack pointer at the very beginning of the method
        //     let total_offset_bytes = arg_offset_bytes + 8 * num_vars as i32;

        //     // // TODO past Phase 3: get rid of 8
        //     // let base_offset_bytes = (num_vars * 8) as i32; // This is how much the stack pointer was decremented by, so we need to add this back to get to the base frame before stack space allocation
        //     // let arg_offset = (num_stack_args - 1) - stack_arg_index; // the 0th stack argument has the greatest offset, since the stack grows top down

        //     // // We add 3 to arg_offset because:
        //     // // the function args were passed in, and then `call` and pre-call ritual added another 16 bytes
        //     // // and then if there were an odd number of function arguments, we know we pushed another dummy variable on
        //     // let extra_offset = 2 + if args.len() % 2 == 1 { 1 } else { 0 };
        //     // let arg_offset_bytes = ((arg_offset + extra_offset) * 8) as i32;

        //     let source = InstOpValue::make_stack_variable(total_offset_bytes);
        //     let dest = table.get_num_var_location(arg_name.clone());
        //     instructions.extend(Instruction::move_sequence(source, dest));
        // }

        // For each variable, print out the location the table returns; do this for args, local_vars, local_arrays (base address)
        // instructions.push(Instruction::Comment(format!(
        //     "variable locations: args={:?}, locals={:?}, arrays={:?}",
        //     args.iter()
        //         .map(|arg| (arg, table.get_num_var_location(arg.clone()).to_x86()))
        //         .collect::<Vec<_>>(),
        //     vars.iter()
        //         .map(|var| (var, table.get_num_var_location(var.clone()).to_x86()))
        //         .collect::<Vec<_>>(),
        //     arrays
        //         .iter()
        //         .map(|(var, _)| (var, table.get_num_var_location(var.clone()).to_x86()))
        //         .collect::<Vec<_>>()
        // )));

        // Now we iterate over all instructions and aggregate instructions!
        // TODO: handle exit and return
        let mut return_found = false;
        let mut return_val = None;
        let mut control_drop_method = None;
        for inst in self.instructions.iter() {
            match inst {
                SsaRegInstruction::Return(val) => {
                    return_found = true;
                    return_val = val.clone();
                    // Start cleanup!
                    break;
                }
                SsaRegInstruction::ArgumentDef { .. }
                | SsaRegInstruction::ArrayDef { .. }
                | SsaRegInstruction::VariableDef(_) => continue,
                SsaRegInstruction::ControlDroppedError(method_name) => {
                    control_drop_method = Some(method_name.clone())
                }
                _ => instructions.extend(inst.to_inst_sequence(&mut table, method_entries.clone())),
            }
        }

        // If we're returning from a function, there are some extra steps
        if return_found {
            // void main() must store $0 in %rax, according to C convention
            // here, we also don't need to deallocate dummies because we were called by an external source; we need to deallocate the first one because of the precall ritual, but `call` was external and we did not see it
            if let Some(val) = return_val {
                // Move return value into %rax
                instructions.push(Instruction::Comment(String::from(
                    "moving return value into %rax",
                )));
                instructions.push(Instruction::make_mov(
                    val.to_inst_op_value(&table),
                    Location::make_rax(),
                ));
            } else if let Some(name) = self.method_name.clone() {
                if name == "main" {
                    instructions.push(Instruction::Comment(String::from(
                        "C convention: main must return 0",
                    )));
                    instructions.push(Instruction::zero_rax());
                }
            }

            // Restore the stack pointer
            let mut total_num_vars = 0;
            for _ in 0..num_alloc {
                total_num_vars += table.deallocate_latest();
            }
            if total_num_vars > 0 {
                // Once all instructions have been processed, restore stack pointer
                instructions.push(Instruction::dealloc_stack_var_space(total_num_vars));
            }
            // TODO: restore callee-saved registers, in reverse order
            for id in CALLEE_SAVED_REGISTERS {
                instructions.push(Instruction::stack_pop_reg(id));
            }
            table.deallocate_latest();
            instructions.extend(Instruction::post_call_ritual());
            instructions.push(Instruction::func_return());
        }

        let name = if self.is_method_entry_block
            && self.method_name.is_some()
            && self.method_name.clone().unwrap() == "main"
        {
            "main".to_string()
        } else {
            self.block_label(node_index)
        };

        (
            CodeBlock {
                // label: mapping.get_label(self.method_index),
                label: Label { name },
                body: instructions,
            },
            num_alloc, // TODO: sussed out
            table,
            return_found, // TODO: this is a band-aid fix for return statements going to non-exit block
            control_drop_method.clone(),
        )
    }
}

// for the data block
fn control_dropped_fmt_string(method_name: String) -> (String, String) {
    (
        format!("{}_control_drop_fmt_str", method_name),
        format!("\"Control fell off the end of method {}\\n\"", method_name),
    )
}

// for the code block
fn control_dropped_label(method_name: String) -> String {
    format!("{}_control_drop", method_name)
}

impl AssembleProgram for SsaRegProgram {
    fn gen_data_section(&self, table: &mut StackManager) -> DataSection {
        let globals_block = self.graph[NodeIndex::new(self.globals_entry)].clone();
        let mut defs = Vec::new();
        for instruction in globals_block.instructions {
            defs.push(match instruction {
                SsaRegInstruction::StringAssign { dest, value } => {
                    DirectiveInst::from_string_assign(table, dest, value)
                }
                SsaRegInstruction::VariableDef(cfg_variable) => {
                    DirectiveInst::from_variable_def(table, cfg_variable.ssa_var)
                }
                SsaRegInstruction::ArrayDef { arr, size } => DirectiveInst::from_array_def(table, arr, size),
                _ => panic!("Globals block had an instruction that was not string assignment, variable definition, or array definition"),
            })
        }

        DataSection { defs }
    }

    fn gen_code_section(&self, table: &mut StackManager) -> (CodeSection, Vec<String>) {
        let mut blocks = Vec::new();
        let mut dropped_methods = Vec::new();
        // Print method names and traverse blocks in BFS order for each method
        let mut process_blocks = |start_block_index: usize, table: &mut StackManager| {
            // BFS queue starting from method's entry block
            let table_clone = table.clone();
            let mut queue: Vec<(usize, usize, StackManager)> =
                vec![(start_block_index, 0, table_clone)];
            let mut visited = HashSet::new();

            while let Some((current_index, num_alloc_cumulative, table)) = queue.pop() {
                // Skip if already visited or if it's the exit block
                if !visited.insert(current_index) || current_index == 0 {
                    continue;
                }

                // Get current block and process it
                if let Some(block) = self.graph.node_weight(NodeIndex::new(current_index)) {
                    let (current_block, num_alloc_next, next_table, done, method_dropped) = block
                        .to_code_block(
                            &mut table.clone(),
                            current_index,
                            self.method_entries.clone(),
                            num_alloc_cumulative,
                        );
                    if let Some(method_name) = method_dropped {
                        dropped_methods.push(method_name.clone());
                        blocks.push(current_block.append_instructions(vec![
                            Instruction::jump_to_label(Label {
                                name: control_dropped_label(method_name),
                            }),
                        ]));
                    }
                    // No return encountered -- keep going
                    else if !done {
                        // If a conditional exists, we have two branches
                        if let Some(var) = block.conditional.clone() {
                            // Otherwise, we have only one outgoing edge
                            // Get the target of the single unconditional edge
                            let edges: Vec<petgraph::graph::EdgeReference<'_, CfgEdgeType>> = self
                                .graph
                                .edges_directed(
                                    NodeIndex::new(current_index),
                                    petgraph::Direction::Outgoing,
                                )
                                .collect();
                            assert_eq!(edges.len(), 2);
                            let (true_target, false_target) = match edges[0].weight() {
                                CfgEdgeType::True => {
                                    assert!(matches!(edges[1].weight(), CfgEdgeType::False));
                                    (edges[0].target().index(), edges[1].target().index())
                                }
                                CfgEdgeType::False => {
                                    assert!(matches!(edges[1].weight(), CfgEdgeType::True));
                                    (edges[1].target().index(), edges[0].target().index())
                                }
                                CfgEdgeType::Unconditional => {
                                    panic!("unconditional edge attached to block with conditional branch")
                                }
                            };

                            let true_label = self
                                .graph
                                .node_weight(NodeIndex::new(true_target))
                                .unwrap()
                                .block_label(true_target);

                            let false_label = self
                                .graph
                                .node_weight(NodeIndex::new(false_target))
                                .unwrap()
                                .block_label(false_target);

                            let mut cond_jmp_instructions = Vec::new();

                            // Load the condition variable into scratch1
                            if let Some(id) = var.dest_reg {
                                cond_jmp_instructions.push(Instruction::make_mov(
                                    InstOpValue::make_register(id),
                                    Location::make_scratch1(),
                                ))
                            } else {
                                println!("{} does not have a register assigned?", var.ssa_var);
                                let loc = table.get_num_var_location(var.ssa_var);
                                cond_jmp_instructions.push(Instruction::make_mov(
                                    InstOpValue::make_location(loc),
                                    Location::make_scratch1(),
                                ))
                            }
                            // let cond_var_loc = table.get_num_var_location(var.clone());
                            // cond_jmp_instructions.push(Instruction::make_mov(
                            //     InstOpValue::make_location(cond_var_loc),
                            //     Location::make_rax(),
                            // ));

                            // test scratch1, scratch1
                            cond_jmp_instructions.push(Instruction::test_scratch1());

                            // jz false_label
                            cond_jmp_instructions.push(Instruction::Comment(format!(
                                "jump to block {}'s label, for false case",
                                false_target
                            )));
                            cond_jmp_instructions
                                .push(Instruction::jump_if_zero(Label { name: false_label }));

                            // jmp true_label
                            cond_jmp_instructions.push(Instruction::Comment(format!(
                                "jump to block {}'s label, for true case",
                                true_target
                            )));
                            cond_jmp_instructions
                                .push(Instruction::jump_to_label(Label { name: true_label }));

                            blocks.push(current_block.append_instructions(cond_jmp_instructions));
                        } else {
                            // Otherwise, we have only one outgoing edge
                            // Get the target of the single unconditional edge
                            let edges: Vec<petgraph::graph::EdgeReference<'_, CfgEdgeType>> = self
                                .graph
                                .edges_directed(
                                    NodeIndex::new(current_index),
                                    petgraph::Direction::Outgoing,
                                )
                                .collect();
                            assert_eq!(edges.len(), 1);
                            let edge_ref = edges[0];
                            assert_eq!(*edge_ref.weight(), CfgEdgeType::Unconditional);

                            let mut jmp_instructions = Vec::new();
                            let target_index = edge_ref.target().index();

                            let label = self
                                .graph
                                .node_weight(edge_ref.target())
                                .unwrap()
                                .block_label(target_index);

                            jmp_instructions.push(Instruction::Comment(format!(
                                "jump to block {}'s label",
                                target_index
                            )));

                            // just jump straight to label
                            jmp_instructions
                                .push(Instruction::jump_to_label(Label { name: label }));

                            blocks.push(current_block.append_instructions(jmp_instructions));
                        }
                    } else {
                        blocks.push(current_block);
                    }
                    // Add next blocks to queue if they exist
                    for neighbor in self.graph.neighbors(NodeIndex::new(current_index)) {
                        queue.push((neighbor.index(), num_alloc_next, next_table.clone()))
                    }
                }
            }
        };

        // Process main entry block
        process_blocks(self.main_entry, table);

        // Process other method entry blocks
        for start_block_index in self.method_entries.values() {
            process_blocks(*start_block_index, table);
        }

        (CodeSection { blocks }, dropped_methods)
    }

    fn to_program(&mut self) -> AssemblyProgram {
        // // First de-SSA the program
        // self.de_ssa();

        // // Generate visualization of program after de-SSA conversion
        // let _ = self.to_graphviz("de_ssa.dot");

        let mut table = StackManager::new();
        let data = self.gen_data_section(&mut table);
        let (code_pre_methods, dropped_methods) = self.gen_code_section(&mut table);
        if dropped_methods.is_empty() {
            return AssemblyProgram {
                data,
                code: code_pre_methods,
            };
        }
        // Otherwise, make string labels for the dropped methods and code blocks as well
        let mut directives = data.defs;
        let mut blocks = code_pre_methods.blocks;
        for method_name in dropped_methods {
            let (str_label, fmt_str) = control_dropped_fmt_string(method_name.clone());
            let var = SsaVariable {
                origin: CfgVarOrigin::FalloffErrorMessage(str_label.clone()),
                id: 0,
                var_type: CfgVarType::String,
                sequence_number: 0,
                is_global: true,
            };
            let directive_inst = DirectiveInst::StringAlloc {
                var: var.clone(),
                value: fmt_str,
            };
            directives.push(directive_inst);
            let block_label = control_dropped_label(method_name.clone());
            blocks.push(CodeBlock {
                label: Label { name: block_label },
                body: vec![
                    // Load error string into rdi, move 0 into %rax, call printf, move 60 into rax, move -1 into rdi, syscall
                    Instruction::load_string(
                        Location::Memory(MemoryLocation::make_string(var)),
                        Location::make_rdi(),
                    ),
                    Instruction::zero_rax(),
                    Instruction::ProcCall(ProcCallInst::Call(JumpTarget::Label(Label {
                        name: "printf".to_string(),
                    }))),
                    Instruction::DataMovement {
                        suffix: InstOpSize::QuadWord,
                        inst: DataMoveInst::Move {
                            source: InstOpValue::Constant(Immediate {
                                size: ImmediateSize::Int,
                                value: 60,
                            }),
                            dest: Location::make_rax(),
                        },
                    },
                    Instruction::DataMovement {
                        suffix: InstOpSize::QuadWord,
                        inst: DataMoveInst::Move {
                            source: InstOpValue::Constant(Immediate {
                                size: ImmediateSize::Int,
                                value: -1,
                            }),
                            dest: Location::make_rdi(),
                        },
                    },
                    Instruction::Syscall,
                ],
            })
        }

        AssemblyProgram {
            data: DataSection { defs: directives },
            code: CodeSection { blocks },
        }
    }
}
