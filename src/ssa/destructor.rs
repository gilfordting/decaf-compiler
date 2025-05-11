use std::collections::{HashMap, HashSet};

use petgraph::graph::NodeIndex;

use crate::cfg_v2::types::{CfgVarOrigin, CfgVarType};

use super::types::{SsaInstruction, SsaProgram, SsaValue, SsaVariable};

impl SsaProgram {
    pub fn de_ssa(&mut self) {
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
            temp_vars
                .entry(method_name)
                .or_default()
                .push(temp_var.clone());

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
        let mut defined_temps: HashMap<String, HashSet<(CfgVarOrigin, usize, CfgVarType)>> =
            HashMap::new();

        // Handle main entry block
        if let Some(main_block) = self.graph.node_weight_mut(NodeIndex::new(self.main_entry)) {
            if let Some(main_temps) = temp_vars.get("main") {
                for temp in main_temps {
                    let key = (temp.origin.clone(), temp.id, temp.var_type.clone());
                    if !defined_temps
                        .entry("main".to_string())
                        .or_default()
                        .contains(&key)
                    {
                        main_block
                            .instructions
                            .insert(0, SsaInstruction::VariableDef(temp.clone()));
                        defined_temps
                            .entry("main".to_string())
                            .or_default()
                            .insert(key);
                    }
                }
            }
        }

        // Handle other method entry blocks
        for (method_name, entry_block_idx) in &self.method_entries {
            if let Some(entry_block) = self.graph.node_weight_mut(NodeIndex::new(*entry_block_idx))
            {
                if let Some(method_temps) = temp_vars.get(method_name) {
                    for temp in method_temps {
                        let key = (temp.origin.clone(), temp.id, temp.var_type.clone());
                        if !defined_temps
                            .entry(method_name.clone())
                            .or_default()
                            .contains(&key)
                        {
                            entry_block
                                .instructions
                                .insert(0, SsaInstruction::VariableDef(temp.clone()));
                            defined_temps
                                .entry(method_name.clone())
                                .or_default()
                                .insert(key);
                        }
                    }
                }
            }
        }
    }
}
