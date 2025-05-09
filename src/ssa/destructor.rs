use petgraph::graph::NodeIndex;

use super::types::{SsaInstruction, SsaProgram, SsaValue};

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

        // First add all assignments from phi nodes
        for (block_idx, _, dest, sources) in &phi_nodes {
            // For each source in the phi node
            for (pred_block_idx, source_var) in sources {
                // Get the predecessor block
                if let Some(pred_block) =
                    self.graph.node_weight_mut(NodeIndex::new(*pred_block_idx))
                {
                    // Add assignment at the end of the predecessor block
                    pred_block.instructions.push(SsaInstruction::Assign {
                        dest: dest.clone(),
                        source: SsaValue::Variable(source_var.clone()),
                    });
                }
            }
        }

        // Now remove all phi nodes in reverse order to preserve indices
        for (block_idx, inst_idx, _, _) in phi_nodes.iter().rev() {
            if let Some(block) = self.graph.node_weight_mut(NodeIndex::new(*block_idx)) {
                block.instructions.remove(*inst_idx);
            }
        }
    }
}
