// THIS IS NO LONGER FUNCTIONAL
// I CHANGED SOME OF THE TYPES THAT THIS USES AND SOME OF THE SSA CONVENTION
// IN PROCESS OF UPDATING, WILL BE FIXED SOON

use std::collections::{BTreeMap, HashMap};

use crate::cfg::builder::CfgBuilder;
use crate::cfg::types::*;
use crate::ssa::types::{SsaBlock, SsaProgram, SsaVariable, SsaIrInstruction, SsaPhiInstruction};
use crate::ir::types::*;

pub struct SsaDestructor {
    ssa_programs: HashMap<String, SsaProgram>,
    next_temp_id: usize,
}

impl SsaDestructor {
    pub fn new(ssa_programs: HashMap<String, SsaProgram>) -> Self {
        Self {
            ssa_programs,
            next_temp_id: 0,
        }
    }

    pub fn destruct_ssa(&mut self) -> Result<CfgBuilder, String> {
        let mut cfg_builder = CfgBuilder::new();
        
        // Create exit block (0) and imports/fields block (1)
        let mut exit_block = CfgBlock::new();
        exit_block.instructions.push(CfgIrInstruction::Exit);
        cfg_builder.blocks.insert(0, exit_block);
        
        let imports_and_fields_block = CfgBlock::new();
        cfg_builder.blocks.insert(1, imports_and_fields_block);

        // Convert each SSA program (method) back to CFG
        for (method_name, ssa_program) in &self.ssa_programs {
            self.convert_method_to_cfg(method_name, ssa_program, &mut cfg_builder)?;
        }

        Ok(cfg_builder)
    }

    fn convert_method_to_cfg(
        &mut self,
        method_name: &str,
        ssa_program: &SsaProgram,
        cfg_builder: &mut CfgBuilder,
    ) -> Result<(), String> {
        // First, collect all phi nodes and create temporary variables for them
        let mut phi_temp_vars: HashMap<(usize, String), CfgIrVariable> = HashMap::new();
        let mut phi_assignments: HashMap<usize, Vec<CfgIrInstruction>> = HashMap::new();

        // Process each block to handle phi nodes
        for (&block_idx, block) in &ssa_program.blocks {
            let mut phi_instructions = Vec::new();
            
            // First pass: create temp vars for all phi nodes
            for instruction in &block.instructions {
                if let SsaIrInstruction::Phi(phi) = instruction {
                    // Create a temp variable for this phi node
                    let temp_var = CfgIrVariable {
                        name: format!("phi_temp_{}", self.next_temp_id),
                        var_type: phi.dest.var_type.clone(),
                    };
                    self.next_temp_id += 1;

                    // Store the temp var for this phi node
                    phi_temp_vars.insert((block_idx, phi.dest.name.clone()), temp_var.clone());
                }
            }

            // Second pass: create assignments for predecessor blocks
            for instruction in &block.instructions {
                if let SsaIrInstruction::Phi(phi) = instruction {
                    let temp_var = phi_temp_vars.get(&(block_idx, phi.dest.name.clone())).unwrap();

                    // For each predecessor, create an assignment to the temp var
                    for (&pred_idx, source_var) in &phi.sources {
                        let assign = CfgIrInstruction::Assign(CfgIrAssign {
                            dest: temp_var.clone(),
                            source: CfgIrValue::Variable(CfgIrVariable {
                                name: format!("{}_{}", source_var.name, source_var.version),
                                var_type: source_var.var_type.clone(),
                            }),
                            result_type: phi.dest.var_type.clone(),
                        });

                        // Add assignment to predecessor's phi assignments
                        phi_assignments.entry(pred_idx)
                            .or_insert_with(Vec::new)
                            .push(assign);
                    }

                    // Create assignment from temp var to phi destination
                    phi_instructions.push(CfgIrInstruction::Assign(CfgIrAssign {
                        dest: CfgIrVariable {
                            name: format!("{}_{}", phi.dest.name, phi.dest.version),
                            var_type: phi.dest.var_type.clone(),
                        },
                        source: CfgIrValue::Variable(temp_var.clone()),
                        result_type: phi.dest.var_type.clone(),
                    }));
                }
            }

            // Create new CFG block
            let mut cfg_block = CfgBlock::new();
            cfg_block.method_name = method_name.to_string();
            cfg_block.method_index = block_idx;

            // Add phi assignments at the start of the block
            cfg_block.instructions.extend(phi_instructions);

            // Convert remaining SSA instructions to CFG instructions
            for instruction in &block.instructions {
                if let SsaIrInstruction::CfgInstruction(cfg_instr) = instruction {
                    cfg_block.instructions.push(cfg_instr.clone());
                }
            }

            // Set successors
            cfg_block.next_true_block_index = if block.successors.is_empty() { 0 } else { block.successors[0] };
            cfg_block.next_false_block_index = block.successors.get(1).copied();

            // Insert the block into CFG
            cfg_builder.blocks.insert(block_idx, cfg_block);
        }

        // Add phi assignments to predecessor blocks
        for (pred_idx, assignments) in phi_assignments {
            if let Some(block) = cfg_builder.blocks.get_mut(&pred_idx) {
                // Insert assignments before any jump/branch instructions
                let jump_pos = block.instructions.iter()
                    .position(|instr| matches!(instr, 
                        CfgIrInstruction::Jump(_) | 
                        CfgIrInstruction::JumpConditional(_) |
                        CfgIrInstruction::Return(_) |
                        CfgIrInstruction::Exit
                    ));

                if let Some(pos) = jump_pos {
                    // Insert before the jump
                    for assign in assignments {
                        block.instructions.insert(pos, assign);
                    }
                } else {
                    // No jump found, append to end
                    block.instructions.extend(assignments);
                }
            }
        }

        Ok(())
    }
}
