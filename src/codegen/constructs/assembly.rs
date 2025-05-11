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
use crate::codegen::types::registers::{Register, ARGUMENT_REGISTERS, CALLEE_SAVED_REGISTERS};
use crate::regalloc::types::{
    SsaRegBasicBlock, SsaRegInstruction, SsaRegProgram, SsaRegValue, SsaRegVariable,
};
use crate::ssa::types::SsaVariable;

use super::functions::assemble_method_call;
use super::operations::{assemble_binop, assemble_cast};
use super::spills::{assemble_reload, assemble_spill};
use super::variables::{assemble_array_read, assemble_array_write, assemble_assign};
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
        table: StackManager,
        node_index: usize,
        method_entries: HashMap<String, usize>,
    ) -> (CodeBlock, StackManager, bool, Option<String>) {
        let mut table = table.clone();
        let mut instructions = Vec::new();
        let (all_args, all_vars, arrays) = self.filter_var_defs();
        if self.is_method_entry_block {
            // mutates stack mapping as necessary
            instructions.extend(assemble_function_body_setup(
                &mut table, all_args, all_vars, arrays,
            ));
        } else {
            assert_eq!(
                all_args.len() + all_vars.len() + arrays.len(),
                0,
                "should not be allocating variables if not function entrypoint"
            )
        }

        // Now we iterate over all instructions and aggregate instructions!
        // TODO: handle exit and return
        instructions.push(Instruction::Comment(
            "Main instructions in body of function".to_string(),
        ));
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
                _ => {
                    instructions.extend(inst.to_inst_sequence(&mut table, method_entries.clone()));
                }
            }
        }

        // If we're returning from a function, there are some extra steps
        if return_found {
            instructions.extend(assemble_function_body_cleanup(
                &mut table,
                return_val,
                self.method_name.clone().unwrap(),
            ));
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
            table.clone(),
            return_found, // TODO: this is a band-aid fix for return statements going to non-exit block
            control_drop_method.clone(),
        )
    }
}

fn assemble_function_body_setup(
    table: &mut StackManager,
    all_args: Vec<SsaRegVariable>, // in the same order they were passed in
    all_vars: Vec<SsaRegVariable>,
    arrays: Vec<(SsaVariable, usize)>,
) -> Vec<Instruction> {
    let mut instructions = Vec::new();

    // First, perform the pre-call ritual
    instructions.extend(Instruction::pre_call_ritual());
    // This will realign the stack pointer, since `call` already made it an odd offset (by pushing return address)

    // ------ Allocating space on the stack for variables ------
    // We can have arguments, regular variables, and arrays.
    // Arguments come in the argument registers, and then the rest come from the top down in the stack.
    // Arrays always get allocated on the stack.
    // And we also need to deal with callee-saved registers.

    // So how do we ensure that everything gets to the right location?
    // In particular, the argument registers might be assigned to some of these variables, so like x needs to go in %rdi.
    // But we can't just naively move things from register to register -- this might destroy a register's value before we need it.
    // An example: x, y are local variables that need to be allocated. x got assigned to register %rsi, while y got assigned to register %rdi.
    // But the value of x comes from %rdi (first argument); the value of y comes from %rsi (second argument).
    // Naive register movement will destroy one value before the other one can be read.
    // To solve this issue, we push all argument registers to the stack. Then, when we need to move these values to their destination locations (regs or memory locations), we just read from there.
    // But what if some of the argument *variables* get put on the stack? like func(int a, int b), and inside the body of `func` the mapping of `a` is to a memory location.

    // So the order of doing things is:
    // push all the callee-saved registers.
    // find out all the argument variables that need to put on the stack, and push those first.
    // Then push all the argument registers.
    // This means stack from top down is:
    // arg_1 (reg)
    // arg_2 (reg)
    // ...
    // arg_x (x being at most 6)
    // ---- arg_vars have explicit names, so any ordering is fine bc we can look up the locations with the name (arg num actually irrelevant)
    // arg_stack_var_x
    // ...
    // arg_stack_var_1
    // ----- callee-saved registers
    // callee_saved_1
    // callee_saved_2
    // ...
    // callee_saved_x
    // ----- this last section does not exist if the number of arguments used is <= 6.
    // arg_7
    // arg_8
    // ...

    // First: save callee-saved registers
    instructions.push(Instruction::Comment(
        "saving callee-saved registers to the stack".to_string(),
    ));
    for id in CALLEE_SAVED_REGISTERS {
        instructions.push(Instruction::stack_push_reg(id));
    }
    // Allocating space for callee-saved registers
    table.allocate_pushed_vars(CALLEE_SAVED_REGISTERS.len());
    // If there is an odd number of callee-saved registers, we need to push a dummy variable to maintain stack pointer alignment.
    if CALLEE_SAVED_REGISTERS.len() % 2 == 1 {
        instructions.push(Instruction::push_stack_dummy());
        table.allocate_dummy_var();
    }

    // Filter down to arg values whose destination is the stack, and make space for them.
    let arg_stack_dests: Vec<SsaVariable> = all_args
        .iter()
        .filter(|arg| arg.dest_reg.is_none())
        .map(|arg| arg.ssa_var.clone())
        .collect();
    println!(
        "Arguments that need to go on the stack: {:#?}",
        arg_stack_dests
    );
    table.allocate_vars(arg_stack_dests.clone());
    let num_vars = arg_stack_dests.len();
    instructions.push(Instruction::Comment(format!(
        "Allocating space for {} local variables",
        num_vars
    )));
    instructions.push(Instruction::alloc_stack_var_space(num_vars));
    // Deal with dummy variables
    if arg_stack_dests.len() % 2 == 1 {
        table.allocate_dummy_var();
        instructions.push(Instruction::push_stack_dummy());
    }

    // Next, push all the argument registers to the stack (reverse order)!
    instructions.push(Instruction::Comment(
        "Pushing values of argument registers to the stack".to_string(),
    ));
    for id in ARGUMENT_REGISTERS.iter().rev() {
        instructions.push(Instruction::stack_push_reg(*id));
    }
    table.allocate_pushed_vars(ARGUMENT_REGISTERS.len());

    // Helper function to calculate base offset for arg vars pushed to the stack
    let get_arg_stack_base_offset = |arg_idx: usize| {
        assert!(arg_idx >= ARGUMENT_REGISTERS.len());
        16 + ((arg_idx - ARGUMENT_REGISTERS.len()) as i32) * 8
    };

    instructions.push(Instruction::Comment(format!(
        "Register section size: {}",
        ARGUMENT_REGISTERS.len()
    )));
    instructions.push(Instruction::Comment(format!(
        "Stack dest section size: {}",
        arg_stack_dests.len(),
    )));
    instructions.push(Instruction::Comment(format!(
        "Callee saved section size: {}",
        CALLEE_SAVED_REGISTERS.len(),
    )));

    instructions.push(Instruction::Comment(
        "function call prep: move values to arg registers".to_string(),
    ));

    // Then we move values into the proper locations.
    for (arg_idx, arg) in all_args.iter().enumerate() {
        if arg_idx == ARGUMENT_REGISTERS.len() {
            instructions.push(Instruction::Comment(
                "function call prep: move values to stack".to_string(),
            ));
        }
        let source = if arg_idx < ARGUMENT_REGISTERS.len() {
            InstOpValue::make_stack_variable((arg_idx * 8) as i32)
        } else {
            InstOpValue::make_stack_base_variable(get_arg_stack_base_offset(arg_idx))
        };
        // let source = InstOpValue::make_stack_variable(get_arg_stack_offset(arg_idx));
        let dest = if let Some(id) = arg.dest_reg {
            Location::make_register(id)
        } else {
            println!("{} needs to go on the stack", arg.ssa_var);
            table.get_num_var_location(arg.ssa_var.clone())
        };
        instructions.extend(Instruction::move_sequence(source, dest));
    }

    // Remove the argument registers from the stack.
    // instructions.push(Instruction::Comment(
    //     "Deallocate the space that was used for argument values".to_string(),
    // ));
    table.deallocate_latest();
    instructions.push(Instruction::dealloc_stack_var_space(
        ARGUMENT_REGISTERS.len(),
    ));

    // Only down here do we allocate space for variables and arrays, once all our arg registers have the right values.
    // First, we allocate space for variables.
    // Regular variables are allocated on the stack if they don't have a destination register.
    let stack_vars: Vec<SsaVariable> = all_vars
        .iter()
        .filter(|var| var.dest_reg.is_none())
        .map(|var| var.ssa_var.clone())
        .collect();
    table.allocate_vars(stack_vars.clone());
    for var in stack_vars.clone() {
        println!("{}  needs to go on the stack", var);
    }
    for var in table.var_bindings() {
        println!("{}  has been allocated on the stack", var);
    }

    // Arrays are always allocated on the stack.
    let total_array_vars = arrays.iter().map(|(_, size)| size).sum::<usize>();
    for (arr, length) in arrays {
        table.allocate_array(arr, length);
    }
    instructions.push(Instruction::Comment(
        "Allocating space on the stack for variables and arrays".to_string(),
    ));
    let total_num_vars = stack_vars.len() + total_array_vars;
    // In real assembly we just have one instruction.
    instructions.push(Instruction::alloc_stack_var_space(total_num_vars));
    // If there was an odd number of variables, we need to add a dummy, for stack alignment.
    if total_num_vars % 2 == 1 {
        instructions.push(Instruction::push_stack_dummy());
        table.allocate_dummy_var();
    }

    instructions
}

fn assemble_function_body_cleanup(
    table: &mut StackManager,
    return_val: Option<SsaRegValue>,
    method_name: String,
) -> Vec<Instruction> {
    let mut instructions = Vec::new();
    // void main() must store $0 in %rax, according to C convention
    // here, we also don't need to deallocate dummies because we were called by an external source; we need to deallocate the first one because of the precall ritual, but `call` was external and we did not see it
    if let Some(val) = return_val {
        // Move return value into %rax
        instructions.push(Instruction::Comment(String::from(
            "moving return value into %rax",
        )));
        instructions.push(Instruction::make_mov(
            val.to_inst_op_value(table),
            Location::make_rax(),
        ));
    } else if method_name == "main" {
        instructions.push(Instruction::Comment(String::from(
            "C convention: main must return 0",
        )));
        instructions.push(Instruction::zero_rax());
    }

    // Let's set %rsp to be correct first -- should be %rbp and then offset by the number of callee-saved registers.
    // TODO: if we want a more complicated scheme, our StackManager should keep track of this info. I think.
    // Also, in the function prologue, we exit. And the StackManager is no longer relevant. So we don't have to update it in this last section.
    instructions.push(Instruction::Comment(
        "restoring stack to base + offset from callee-saved".to_string(),
    ));
    instructions.push(Instruction::load_to_reg(
        Location::make_stack_base_variable(-8 * CALLEE_SAVED_REGISTERS.len() as i32),
        Register::make_rsp(),
    ));

    // stack pointer already stored in rbp, so no need to deallocate space
    // there should be nothing after return, so we don't need to do table cleanup either?
    instructions.push(Instruction::Comment(
        "restoring callee-saved registers".to_string(),
    ));
    // Restore callee-saved registers, in reverse order
    for id in CALLEE_SAVED_REGISTERS.iter().rev() {
        instructions.push(Instruction::stack_pop_reg(*id));
    }

    // If there is an odd number of callee-saved registers, we must have pushed a dummy variable.
    // if CALLEE_SAVED_REGISTERS.len() % 2 == 1 {
    //     instructions.push(Instruction::dealloc_stack_var_space(1));
    //     table.deallocate_latest();
    // }

    // This will restore the stack pointer for us!
    instructions.extend(Instruction::post_call_ritual());
    instructions.push(Instruction::func_return());

    instructions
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
    fn gen_data_section(&self) -> (DataSection, StackManager) {
        let globals_block = self.graph[NodeIndex::new(self.globals_entry)].clone();
        let mut defs = Vec::new();
        let mut stack_info = StackManager::new();
        for instruction in globals_block.instructions {
            defs.push(match instruction {
                SsaRegInstruction::StringAssign { dest, value } => {
                    println!("String assign: {} = {}", dest, value);
                    DirectiveInst::from_string_assign(&mut stack_info, dest, value)
                }
                SsaRegInstruction::VariableDef(cfg_variable) => {
                    DirectiveInst::from_variable_def(&mut stack_info, cfg_variable.ssa_var)
                }
                SsaRegInstruction::ArrayDef { arr, size } => DirectiveInst::from_array_def(&mut stack_info, arr, size),
                _ => panic!("Globals block had an instruction that was not string assignment, variable definition, or array definition"),
            })
        }

        (DataSection { defs }, stack_info)
    }

    fn gen_code_section(&self, table: StackManager) -> (CodeSection, Vec<String>) {
        println!("Data section table: {:#?}", table);
        let mut blocks = Vec::new();
        let mut dropped_methods = Vec::new();
        // Print method names and traverse blocks in BFS order for each method
        let mut process_blocks = |start_block_index: usize, table: StackManager| {
            // BFS queue starting from method's entry block
            let table_clone = table.clone();
            let mut queue: Vec<(usize, StackManager)> = vec![(start_block_index, table_clone)];
            let mut visited = HashSet::new();

            while let Some((current_index, table)) = queue.pop() {
                // Skip if already visited or if it's the exit block
                if !visited.insert(current_index) || current_index == 0 {
                    continue;
                }

                // Get current block and process it
                if let Some(block) = self.graph.node_weight(NodeIndex::new(current_index)) {
                    let (current_block, next_table, done, method_dropped) = block.to_code_block(
                        table.clone(),
                        current_index,
                        self.method_entries.clone(),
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
                        queue.push((neighbor.index(), next_table.clone()))
                    }
                }
            }
        };

        // Process main entry block
        process_blocks(self.main_entry, table.clone());

        // Process other method entry blocks
        for start_block_index in self.method_entries.values() {
            process_blocks(*start_block_index, table.clone());
        }
        (CodeSection { blocks }, dropped_methods)
    }


    fn de_ssa(&mut self) {
        // First collect all phi nodes and their sources
        let mut phi_nodes = Vec::new();
        for (block_idx, block) in self
            .graph
            .node_indices()
            .map(|idx| (idx.index(), &self.graph[idx]))
        {
            for (inst_idx, inst) in block.instructions.iter().enumerate() {
                if let SsaInstruction::Phi { dest, sources } = inst {
                    phi_nodes.push((block_idx, inst_idx, dest.clone(), sources.clone()));
                }
            }
        }

        // Track temporary variables and their method names
        let mut temp_vars: HashMap<String, Vec<SsaVariable>> = HashMap::new();

        // First add all assignments from phi nodes using temporary variables
        for (block_idx, inst_idx, dest, sources) in &phi_nodes {
            // Get the method name for this block
            let method_name = self.graph[NodeIndex::new(*block_idx)]
                .method_name
                .clone()
                .unwrap_or_else(|| "main".to_string());

            // Create a temporary variable with same properties as dest but sequence number usize::MAX
            let temp_var = SsaVariable {
                origin: dest.origin.clone(),
                id: dest.id,
                sequence_number: usize::MAX,
                var_type: dest.var_type.clone(),
                is_global: dest.is_global,
            };

            // Track this temp variable for its method
            temp_vars.entry(method_name).or_default().push(temp_var.clone());

            // For each source in the phi node
            for (pred_block_idx, source_var) in sources {
                // Get the predecessor block
                if let Some(pred_block) =
                    self.graph.node_weight_mut(NodeIndex::new(*pred_block_idx))
                {
                    // Add assignment to temp variable at the end of the predecessor block
                    pred_block.instructions.push(SsaInstruction::Assign {
                        dest: temp_var.clone(),
                        source: SsaValue::Variable(source_var.clone()),
                    });
                }
            }

            // Replace phi node with assignment from temp to dest
            if let Some(block) = self.graph.node_weight_mut(NodeIndex::new(*block_idx)) {
                // Directly replace the phi node at inst_idx with the assignment
                block.instructions[*inst_idx] = SsaInstruction::Assign {
                    dest: dest.clone(),
                    source: SsaValue::Variable(temp_var.clone()),
                };
            }
        }

        // Add variable definitions for temporary variables to their respective method entry blocks
        // Track which variables we've already defined for each method
        let mut defined_temps: HashMap<String, HashSet<(CfgVarOrigin, usize, CfgVarType)>> = HashMap::new();

        // Handle main entry block
        if let Some(main_block) = self.graph.node_weight_mut(NodeIndex::new(self.main_entry)) {
            if let Some(main_temps) = temp_vars.get("main") {
                for temp in main_temps {
                    let key = (temp.origin.clone(), temp.id, temp.var_type.clone());
                    if !defined_temps.entry("main".to_string()).or_default().contains(&key) {
                        main_block.instructions.insert(0, SsaInstruction::VariableDef(temp.clone()));
                        defined_temps.entry("main".to_string()).or_default().insert(key);
                    }
                }
            }
        }

        // Handle other method entry blocks
        for (method_name, entry_block_idx) in &self.method_entries {
            if let Some(entry_block) = self.graph.node_weight_mut(NodeIndex::new(*entry_block_idx)) {
                if let Some(method_temps) = temp_vars.get(method_name) {
                    for temp in method_temps {
                        let key = (temp.origin.clone(), temp.id, temp.var_type.clone());
                        if !defined_temps.entry(method_name.clone()).or_default().contains(&key) {
                            entry_block.instructions.insert(0, SsaInstruction::VariableDef(temp.clone()));
                            defined_temps.entry(method_name.clone()).or_default().insert(key);
                        }
                    }
                }
            }
        }
    }

    fn to_program(&mut self) -> AssemblyProgram {
        // First de-SSA the program
        // self.de_ssa();

        // // Generate visualization of program after de-SSA conversion
        // let _ = self.to_graphviz("de_ssa.dot");

        let (data, table) = self.gen_data_section();
        let (code_pre_methods, dropped_methods) = self.gen_code_section(table);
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
                    // Load error string into rdi, move 0 into %rax, call printf, move 60 into rax, move -1 into rdi, syscall,
                    Instruction::load_to_reg(
                        Location::Memory(MemoryLocation::make_string(var)),
                        Register::make_rdi(),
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
