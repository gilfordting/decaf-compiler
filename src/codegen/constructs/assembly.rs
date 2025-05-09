use std::collections::{HashMap, HashSet};

use petgraph::graph::NodeIndex;
use petgraph::visit::EdgeRef;

use crate::cfg_v2::types::{CfgEdgeType, CfgVarOrigin, CfgVarType};
use crate::codegen::traits::{Assemble, AssembleBlock, AssembleProgram, ToX86};
use crate::codegen::types::immediates::{Immediate, ImmediateSize};
use crate::codegen::types::instructions::{
    ComparisonOp, DataMoveInst, DirectiveInst, InstOpSize, InstOpValue, Instruction, JumpTarget,
    ProcCallInst,
};
use crate::codegen::types::labels::Label;
use crate::codegen::types::locations::{AsmLookupTable, Location};
use crate::codegen::types::memory::MemoryLocation;
use crate::codegen::types::program::{AssemblyProgram, CodeBlock, CodeSection, DataSection};
use crate::codegen::types::registers::ARGUMENT_REGISTERS;
use crate::ssa::types::{SsaBasicBlock, SsaInstruction, SsaProgram, SsaValue, SsaVariable};

use super::functions::assemble_method_call;
use super::operations::{assemble_binop, assemble_cast};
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
impl Assemble for SsaInstruction {
    fn to_inst_sequence(
        &self,
        table: &mut AsmLookupTable,
        method_entries: HashMap<String, usize>,
    ) -> Vec<Instruction> {
        match self {
            SsaInstruction::Assign { dest, source } => {
                assemble_assign(table, dest.clone(), source.clone())
            }
            SsaInstruction::ArrayRead { dest, arr, index } => {
                assemble_array_read(table, dest.clone(), arr.clone(), index.clone())
            }
            SsaInstruction::ArrayWrite { arr, index, value } => {
                assemble_array_write(table, arr.clone(), index.clone(), value.clone())
            }
            SsaInstruction::StringAssign { .. } => {
                panic!("should not call to_inst_sequence on string assign")
            }
            SsaInstruction::VariableDef(..) => {
                panic!("should not call to_inst_sequence on variable def")
            }
            SsaInstruction::ArrayDef { .. } => {
                panic!("should not call to_inst_sequence on array def")
            }
            SsaInstruction::ArgumentDef { .. } => {
                panic!("should not call to_inst_sequence on argument def")
            }
            SsaInstruction::BinaryOp {
                dest,
                op,
                left,
                right,
            } => assemble_binop(table, dest.clone(), op.clone(), left.clone(), right.clone()),
            SsaInstruction::Cast { dest, source } => {
                assemble_cast(table, dest.clone(), source.clone())
            }
            SsaInstruction::MethodCall {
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
            SsaInstruction::Return(_) => {
                panic!("should not call to_inst_sequence on return")
            }
            SsaInstruction::ControlDroppedError(_) => {
                panic!("should not call to_inst_sequence on control dropped error")
            }
            SsaInstruction::Phi { .. } => {
                panic!("should not call to_inst_sequence on phi")
            }
        }
    }
}

// Should only be called on blocks that are not global declarations or the exit block?
// returns a codeblock, the number of allocations in the prefix, and a new lookup table.
// last one is a String if a control dropped error was encountered
impl AssembleBlock for SsaBasicBlock {
    fn to_code_block(
        &self,
        table: &mut AsmLookupTable,
        node_index: usize,
        method_entries: HashMap<String, usize>,
        num_alloc_cumulative: usize,
    ) -> (CodeBlock, usize, AsmLookupTable, bool, Option<String>) {
        let mut table = table.clone();
        let mut instructions = Vec::new();
        let mut num_alloc = num_alloc_cumulative; // Keep track of number of times allocate_* was called on the table -- we free the memory at the very end of the method
        if self.is_method_entry_block {
            // First, perform the pre-call ritual
            instructions.extend(Instruction::pre_call_ritual());
            // This will realign the stack pointer, since `call` already made it an odd offset (by pushing return address)
            // TODO: callee-saved registers
        }

        // Filter out the variable defs: arguments, regular variables, arrays
        let (args, vars, arrays) = self.filter_var_defs();
        let total_array_vars = arrays.iter().map(|(_, size)| size).sum::<usize>();

        // Number of variables = #args, #local vars, #sum(array lengths)
        let mut num_vars = args.len() + vars.len() + total_array_vars;

        // If number of variables is odd, we need to tack on a dummy variable, to make sure the stack is 16-byte aligned
        if num_vars % 2 == 1 {
            instructions.push(Instruction::Comment(String::from(
                "one dummy variable needed for stack alignment",
            )));
            table.allocate_dummy_var();
            num_vars += 1;
            num_alloc += 1;
            // Don't actually need any push instructions, because we don't need to do anything with the allocated space.
        }

        // Only bother with stack management if there are a nonzero number of variables
        let mut stack_args = Vec::new(); // Will only end up with stuff if is a function
        if num_vars > 0 {
            // Allocate space on the stack, decrementing the stack pointer
            instructions.push(Instruction::Comment(format!(
                "make space on stack for {} variables; args: {:?}; locals: {:?}; arrays: {:?}",
                num_vars, args, vars, arrays
            )));
            instructions.push(Instruction::alloc_stack_var_space(num_vars));

            // Modify the lookup table: first locations for args, then local vars, then arrays
            table.allocate_vars(args.clone());
            table.allocate_vars(vars.clone());
            num_alloc += 2;
            for (var, length) in arrays.clone() {
                table.allocate_array(var, length);
                num_alloc += 1;
            }

            // All argument values must end up on the stack, so we need to explicitly move them
            for (i, arg_name) in args.iter().enumerate() {
                if i == 0 {
                    instructions.push(Instruction::Comment(String::from(
                        "move arguments from registers to the stack",
                    )))
                }
                if i < ARGUMENT_REGISTERS.len() {
                    // Move arguments from the first 6 registers to their stack locations
                    instructions.extend(Instruction::move_sequence(
                        InstOpValue::make_register(ARGUMENT_REGISTERS[i]),
                        table.get_num_var_location(arg_name.clone()),
                    ));
                } else {
                    stack_args.push(arg_name.clone());
                }
            }
        }

        instructions.push(Instruction::Comment(String::from(
            "moving stack arguments to their new stack location",
        )));
        // Because *we are getting called*, the caller already pushed in reverse order; popping in the canonical order is the opposite
        for (i, arg_name) in stack_args.iter().enumerate() {
            // Arguments beyond the 6th were pushed onto the stack, with the last one topmost; must read from *original* stack position and move to new allocated position. Local variables already allocated a position

            // we need an offset of -16 to start with, because %rsp had `call` and then pre-call ritual
            let base_offset_bytes: i32 = 16;
            let arg_offset_bytes = base_offset_bytes + 8 * i as i32; // Offset from the *original* stack pointer at the very beginning of the method
            let total_offset_bytes = arg_offset_bytes + 8 * num_vars as i32;

            // // TODO past Phase 3: get rid of 8
            // let base_offset_bytes = (num_vars * 8) as i32; // This is how much the stack pointer was decremented by, so we need to add this back to get to the base frame before stack space allocation
            // let arg_offset = (num_stack_args - 1) - stack_arg_index; // the 0th stack argument has the greatest offset, since the stack grows top down

            // // We add 3 to arg_offset because:
            // // the function args were passed in, and then `call` and pre-call ritual added another 16 bytes
            // // and then if there were an odd number of function arguments, we know we pushed another dummy variable on
            // let extra_offset = 2 + if args.len() % 2 == 1 { 1 } else { 0 };
            // let arg_offset_bytes = ((arg_offset + extra_offset) * 8) as i32;

            let source = InstOpValue::make_stack_variable(total_offset_bytes);
            let dest = table.get_num_var_location(arg_name.clone());
            instructions.extend(Instruction::move_sequence(source, dest));
        }

        // For each variable, print out the location the table returns; do this for args, local_vars, local_arrays (base address)
        instructions.push(Instruction::Comment(format!(
            "variable locations: args={:?}, locals={:?}, arrays={:?}",
            args.iter()
                .map(|arg| (arg, table.get_num_var_location(arg.clone()).to_x86()))
                .collect::<Vec<_>>(),
            vars.iter()
                .map(|var| (var, table.get_num_var_location(var.clone()).to_x86()))
                .collect::<Vec<_>>(),
            arrays
                .iter()
                .map(|(var, _)| (var, table.get_num_var_location(var.clone()).to_x86()))
                .collect::<Vec<_>>()
        )));

        // Now we iterate over all instructions and aggregate instructions!
        // TODO: handle exit and return
        let mut return_found = false;
        let mut return_val = None;
        let mut control_drop_method = None;
        for inst in self.instructions.iter() {
            match inst {
                SsaInstruction::Return(val) => {
                    return_found = true;
                    return_val = val.clone();
                    // Start cleanup!
                    break;
                }
                SsaInstruction::ArgumentDef { .. }
                | SsaInstruction::ArrayDef { .. }
                | SsaInstruction::VariableDef(_) => continue,
                SsaInstruction::ControlDroppedError(method_name) => {
                    control_drop_method = Some(method_name.clone())
                }
                _ => instructions.extend(inst.to_inst_sequence(&mut table, method_entries.clone())),
            }
        }

        // TODO: what if we don't finish processing all but we hit a return statement?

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
            // TODO: restore caller-saved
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

impl AssembleProgram for SsaProgram {
    fn gen_data_section(&self, table: &mut AsmLookupTable) -> DataSection {
        let globals_block = self.graph[NodeIndex::new(self.globals_entry)].clone();
        let mut defs = Vec::new();
        for instruction in globals_block.instructions {
            defs.push(match instruction {
                SsaInstruction::StringAssign { dest, value } => {
                    DirectiveInst::from_string_assign(table, dest, value)
                }
                SsaInstruction::VariableDef(cfg_variable) => {
                    DirectiveInst::from_variable_def(table, cfg_variable)
                }
                SsaInstruction::ArrayDef { arr, size } => DirectiveInst::from_array_def(table, arr, size),
                _ => panic!("Globals block had an instruction that was not string assignment, variable definition, or array definition"),
            })
        }

        DataSection { defs }
    }

    fn gen_code_section(&self, table: &mut AsmLookupTable) -> (CodeSection, Vec<String>) {
        let mut blocks = Vec::new();
        let mut dropped_methods = Vec::new();
        // Print method names and traverse blocks in BFS order for each method
        let mut process_blocks = |start_block_index: usize, table: &mut AsmLookupTable| {
            // BFS queue starting from method's entry block
            let table_clone = table.clone();
            let mut queue: Vec<(usize, usize, AsmLookupTable)> =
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

                            // Load the condition variable into %rax
                            let cond_var_loc = table.get_num_var_location(var.clone());
                            cond_jmp_instructions.push(Instruction::make_mov(
                                InstOpValue::make_location(cond_var_loc),
                                Location::make_rax(),
                            ));

                            // test rax, rax
                            cond_jmp_instructions.push(Instruction::CompareTest {
                                op: ComparisonOp::Test,
                                source_2: InstOpValue::make_rax(),
                                source_1: InstOpValue::make_rax(),
                            });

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
        self.de_ssa();

        // Generate visualization of program after de-SSA conversion
        let _ = self.to_graphviz("de_ssa.dot");

        let mut table = AsmLookupTable::new();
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
            let directive_inst = DirectiveInst::StringAlloc {
                var: SsaVariable {
                    origin: CfgVarOrigin::FalloffErrorMessage(str_label.clone()),
                    id: 0,
                    var_type: CfgVarType::String,
                    sequence_number: 0,
                    is_global: false,
                },
                value: fmt_str,
            };
            directives.push(directive_inst);
            let block_label = control_dropped_label(method_name.clone());
            blocks.push(CodeBlock {
                label: Label { name: block_label },
                body: vec![
                    // Load error string into rdi, move 0 into %rax, call printf, move 60 into rax, move -1 into rdi, syscall
                    Instruction::load_string(
                        Location::Memory(MemoryLocation::make_string(str_label)),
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
