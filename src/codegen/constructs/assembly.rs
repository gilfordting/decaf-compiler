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
use crate::codegen::types::registers::Register;
use crate::ir::types::IrComparisonOp;
use crate::regalloc::types::{SsaRegBasicBlock, SsaRegInstruction, SsaRegProgram, SsaRegVariable, SsaRegValue};
use crate::ssa::types::SsaVariable;

use super::functions::{
    assemble_function_body_cleanup, assemble_function_body_setup, assemble_method_call,
};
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
        block_conditional: Option<(SsaRegVariable, Option<IrComparisonOp>)>,
    ) -> Vec<Instruction> {
        match self {
            SsaRegInstruction::Assign { dest, source } => {
                // Check if dest and source are both SsaRegVariables that are stored in the same register
                if let SsaRegValue::Variable(source_var) = source {
                    if let (Some(dest_reg), Some(source_reg)) = (dest.dest_reg, source_var.dest_reg) {
                        if dest_reg == source_reg {
                            // If they're in the same register, don't emit any instructions
                            return vec![Instruction::Comment(format!(
                                "Skipped assignment: {} and {} are in the same register {:?}",
                                dest.ssa_var, source_var.ssa_var, dest_reg
                            ))];
                        }
                    }
                }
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
            } => assemble_binop(
                table,
                dest.clone(),
                op.clone(),
                left.clone(),
                right.clone(),
                block_conditional,
            ),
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
            "Main instructions in block body".to_string(),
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
                    instructions.extend(inst.to_inst_sequence(
                        &mut table,
                        method_entries.clone(),
                        self.conditional.clone(),
                    ));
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
                    // println!("String assign: {} = {}", dest, value);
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
        // println!("Data section table: {:#?}", table);
        let mut blocks = Vec::new();
        let mut dropped_methods = Vec::new();
        // Print method names and traverse blocks in BFS order for each method
        let mut process_blocks = |start_block_index: usize, table: StackManager| {
            // BFS queue starting from method's entry block
            let table_clone = table.clone();
            let mut dfs_stack: Vec<(usize, StackManager)> = vec![(start_block_index, table_clone)];
            let mut visited = HashSet::new();

            while let Some((current_index, table)) = dfs_stack.pop() {
                // Skip if already visited or if it's the exit block
                if !visited.insert(current_index) || current_index == 0 {
                    continue;
                }

                // Get current block and process it
                let block = self
                    .graph
                    .node_weight(NodeIndex::new(current_index))
                    .unwrap();
                let (current_block, next_table, done, method_dropped) =
                    block.to_code_block(table.clone(), current_index, self.method_entries.clone());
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
                    if let Some((var, _)) = block.conditional.clone() {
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
                                panic!(
                                    "unconditional edge attached to block with conditional branch"
                                )
                            }
                        };

                        // let true_label = self
                        //     .graph
                        //     .node_weight(NodeIndex::new(true_target))
                        //     .unwrap()
                        //     .block_label(true_target);

                        let false_label = self
                            .graph
                            .node_weight(NodeIndex::new(false_target))
                            .unwrap()
                            .block_label(false_target);

                        let mut instructions = Vec::new();

                        // Assume that the comparison flags were set by the cmp instruction.
                        // TODO: this probably breaks for bool literals. Like `cond` = true.
                        // But those get directly set anyways?
                        // if let Some(source_op) = source_op {
                        //     let cond_code = source_op.to_cond_code();
                        //     instructions.push(Instruction::make_cond_jump(
                        //         cond_code,
                        //         true_label.clone(),
                        //     ));
                        //     instructions
                        //         .push(Instruction::jump_to_label(Label { name: false_label }));
                        // } else {
                        // No associated source op, so it's just a literal? We need to read the register.
                        // Load the condition variable into scratch1
                        if let Some(id) = var.dest_reg {
                            instructions.push(Instruction::make_mov(
                                InstOpValue::make_register(id),
                                Location::make_scratch1(),
                            ))
                        } else {
                            let loc = table.get_num_var_location(var.ssa_var);
                            instructions.push(Instruction::make_mov(
                                InstOpValue::make_location(loc),
                                Location::make_scratch1(),
                            ))
                        }

                        // test scratch1, scratch1
                        instructions.push(Instruction::test_scratch1());

                        // jz false_label
                        instructions.push(Instruction::Comment(format!(
                            "jump to block {}'s label, for false case",
                            false_target
                        )));
                        instructions.push(Instruction::jump_if_zero(Label { name: false_label }));

                        // jmp true_label
                        instructions.push(Instruction::Comment(format!(
                            "Fallthrough to {}'s label, for true case",
                            true_target
                        )));
                        // instructions.push(Instruction::jump_to_label(Label { name: true_label }));
                        // }

                        blocks.push(current_block.append_instructions(instructions));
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

                        // Back edge? Needs explicit jump.
                        if visited.contains(&target_index) {
                            let label = self
                                .graph
                                .node_weight(edge_ref.target())
                                .unwrap()
                                .block_label(target_index);
                            jmp_instructions
                                .push(Instruction::jump_to_label(Label { name: label }));
                        } else {
                            jmp_instructions.push(Instruction::Comment(format!(
                                "Fallthrough to block {}'s label",
                                target_index
                            )));
                        }

                        // just jump straight to label
                        // jmp_instructions.push(Instruction::jump_to_label(Label { name: label }));

                        blocks.push(current_block.append_instructions(jmp_instructions));
                    }
                } else {
                    blocks.push(current_block);
                }
                // Add next blocks to queue if they exist
                // this is copied from prev section, not super proud of this
                let edges: Vec<petgraph::graph::EdgeReference<'_, CfgEdgeType>> = self
                    .graph
                    .edges_directed(NodeIndex::new(current_index), petgraph::Direction::Outgoing)
                    .collect();
                if block.conditional.is_some() {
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
                    dfs_stack.push((false_target, next_table.clone()));
                    dfs_stack.push((true_target, next_table.clone()));
                } else if edges.len() == 1 {
                    let edge_ref = edges[0];
                    assert_eq!(*edge_ref.weight(), CfgEdgeType::Unconditional);
                    dfs_stack.push((edge_ref.target().index(), next_table.clone()));
                }
                // for neighbor in self.graph.neighbors(NodeIndex::new(current_index)) {
                //     queue.push((neighbor.index(), next_table.clone()))
                // }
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

    fn to_program(&self) -> AssemblyProgram {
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
