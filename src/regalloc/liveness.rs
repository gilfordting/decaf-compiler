// Liveness analysis on the SSA CFG.

use std::collections::{HashMap, HashSet, VecDeque};

use petgraph::{graph::NodeIndex, Direction};

use crate::{
    cfg_v2::types::CfgVarType,
    ssa::types::{SsaValue, SsaVariable},
};

use super::types::{
    SsaRegBasicBlock, SsaRegInstruction, SsaRegProgram, SsaRegValue, SsaRegVariable,
};

// An SSA instruction might define a variable.
// It might also use some other variables.
// Remember that argument definitions count as defs from the standpoint of liveness analysis!
// And load instructions are also defs.
impl SsaRegInstruction {
    // If a local variable is defined (assigned) in this instruction, we return it as a Some.
    pub fn get_def(&self) -> Option<SsaVariable> {
        match self {
            SsaRegInstruction::Assign {
                dest: SsaRegVariable { ssa_var, .. },
                ..
            }
            | SsaRegInstruction::ArrayRead {
                dest: SsaRegVariable { ssa_var, .. },
                ..
            }
            | SsaRegInstruction::BinaryOp {
                dest: SsaRegVariable { ssa_var, .. },
                ..
            }
            | SsaRegInstruction::Cast {
                dest: SsaRegVariable { ssa_var, .. },
                ..
            }
            | SsaRegInstruction::MethodCall {
                dest: Some(SsaRegVariable { ssa_var, .. }),
                ..
            }
            | SsaRegInstruction::ArgumentDef {
                var: SsaRegVariable { ssa_var, .. },
                ..
            }
            // Reloads count as a def for block-level liveness analysis.
            | SsaRegInstruction::Reload(SsaRegVariable { ssa_var, .. }) => {
                if ssa_var.can_go_in_register() {
                    // println!("instruction: {}", self);
                    // println!("can go in register: {}", ssa_var);
                    Some(ssa_var.clone())
                } else {
                   None
                }
            }
            _ => None,
        }
    }

    // Returns a HashSet of all the *local* variables in this instruction.
    pub fn get_uses(&self) -> HashSet<SsaVariable> {
        let mut uses = HashSet::new();
        // Helper function to add variable to uses if it's a non-global variable
        // If string not possible (i.e. use is outside a method call), raises an error if we get a string variable.
        let mut add_if_local_var = |val: &SsaRegValue, string_possible: bool| {
            if let SsaValue::Variable(var) = val.to_no_reg_form() {
                if !string_possible && matches!(var.var_type, CfgVarType::String) {
                    panic!("found use of string variable outside of a method call")
                }
                // Don't assert like before -- can have multiple uses. But only one def!
                if !var.is_global {
                    uses.insert(var.clone());
                }
            }
        };
        match self {
            SsaRegInstruction::Assign { source, .. } | SsaRegInstruction::Cast { source, .. } => {
                add_if_local_var(source, false);
            }
            SsaRegInstruction::ArrayRead {
                // Ignore arr field
                index,
                ..
            } => {
                add_if_local_var(index, false);
            }
            SsaRegInstruction::ArrayWrite { index, value, .. } => {
                // insert if index or value is variable
                for val in [index, value] {
                    add_if_local_var(val, false);
                }
            }
            SsaRegInstruction::BinaryOp { left, right, .. } => {
                // insert if index or value is variable
                for val in [left, right] {
                    add_if_local_var(val, false);
                }
            }
            SsaRegInstruction::MethodCall { args, .. } => {
                for val in args {
                    add_if_local_var(val, true);
                }
            }
            SsaRegInstruction::Return(Some(val)) => add_if_local_var(val, false),
            // Spills count as a use for block-level liveness analysis.
            SsaRegInstruction::Spill(SsaRegVariable { ssa_var, .. }) => {
                // Spills should only operate on variables that can be stored in registers.
                assert!(ssa_var.can_go_in_register());
                uses.insert(ssa_var.clone());
                // if ssa_var.can_go_in_register() {
                //     uses.insert(ssa_var.clone());
                // }

                // add_if_local_var(&ssa_var.to_reg_value(), false);
            }
            _ => {}
        }
        uses
    }
}

// After we insert spills and reloads, we can't just use these on their own, because a variable might get its range split *within* the block. We compute block-level liveness and then instruction-level liveness later.
impl SsaRegBasicBlock {
    // Get all the *local* variables defined in this block.
    // Ignores arrays writes and string assignments.
    // pub fn get_defs(&self) -> HashSet<SsaVariable> {
    //     let mut defs = HashSet::new();
    //     for inst in &self.instructions {
    //         if let Some(var) = inst.get_def() {
    //             // Guaranteed to be a local variable.
    //             assert!(
    //                 defs.insert(var.clone()),
    //                 "SSA variables should not be assigned multiple times in one block"
    //             );
    //         }
    //     }
    //     defs
    // }

    // Get all the *local* variables used in this method.
    // Exclude strings.
    // A usage of an array is turned into an ArrayRead instruction -- we just need to ignore those.
    // Arrays are already turned into ArrayRead/ArrayWrite, so we don't need to worry about them.
    // pub fn get_uses(&self) -> HashSet<SsaVariable> {
    //     let mut uses = HashSet::new();

    //     // Add uses from instructions
    //     for inst in &self.instructions {
    //         uses.extend(inst.get_uses());
    //     }

    //     // Add conditional var if local variable
    //     if let Some(cond) = &self.conditional {
    //         let cond = cond.to_no_reg_form();
    //         if !cond.is_global {
    //             uses.insert(cond.clone());
    //         }
    //     }

    //     uses
    // }

    // Calculates IN and OUT for this basic block
    // IN: variables that are live upon entering this block
    // OUT: variables that are live upon exiting this block
    pub fn updated_live_sets(
        &self,
        succ_ins: Vec<HashSet<SsaVariable>>,
    ) -> (HashSet<SsaVariable>, HashSet<SsaVariable>) {
        let mut live_out = HashSet::new();
        for var_set in succ_ins {
            live_out.extend(var_set);
        }

        let mut live_in = live_out.clone();
        // first, handle the conditional at the end -- this counts as a use
        if let Some(var) = self.conditional.clone() {
            live_in.insert(var.ssa_var);
        }

        // instruction-level updates
        for inst in self.instructions.iter().rev() {
            // if an instruction does both def and use, the def comes *after* the use.
            // so in reverse order, it is def and then use.
            // remove if def, add if use
            if let Some(var) = inst.get_def() {
                live_in.remove(&var);
            }
            for used_var in inst.get_uses() {
                live_in.insert(used_var);
            }
        }

        // in = use U (out - def)
        // let mut live_in = self.get_uses().clone();
        // live_in.extend(live_out.difference(&self.get_defs()).cloned());

        (live_in, live_out)
    }
}

impl SsaRegProgram {
    pub fn analyze_liveness(&self) -> HashMap<usize, (HashSet<SsaVariable>, HashSet<SsaVariable>)> {
        // Mapping of block index to live variables at enter and exit
        let mut live_ins = HashMap::new();
        let mut live_outs = HashMap::new();
        // Worklist for updating until stable state reached
        let mut worklist = VecDeque::new();
        for block_idx in self.graph.node_indices() {
            let idx = block_idx.index();
            // Initialize live_in and live_out to empty sets
            live_ins.insert(idx, HashSet::new());
            live_outs.insert(idx, HashSet::new());
            // All blocks are initially in the worklist
            worklist.push_back(idx);
        }

        let mut result = HashMap::new();
        // Track which blocks are already in the worklist to avoid duplicates
        let mut in_worklist = HashSet::new();
        for &idx in worklist.iter() {
            in_worklist.insert(idx);
        }

        while let Some(block_idx) = worklist.pop_front() {
            // Remove from in_worklist set
            in_worklist.remove(&block_idx);
            
            let node_idx = NodeIndex::new(block_idx);
            let block = self.graph.node_weight(node_idx).unwrap();
            // Get successors, and their live in sets.
            let successors: Vec<usize> = self
                .graph
                .neighbors_directed(node_idx, Direction::Outgoing)
                .map(|n| n.index())
                .collect();
            let succ_ins = successors
                .iter()
                .map(|succ| live_ins.get(succ).unwrap().clone())
                .collect();

            // Calculate new live sets for this block
            let (new_in, new_out) = block.updated_live_sets(succ_ins);

            let old_in = live_ins.get(&block_idx).unwrap().clone();
            let old_out = live_outs.get(&block_idx).unwrap().clone();
            // If liveness information changed, update sets and add predecessors to worklist
            if new_in != old_in || new_out != old_out {
                // Update the stored liveness information
                live_ins.insert(block_idx, new_in.clone());
                live_outs.insert(block_idx, new_out.clone());
                result.insert(block_idx, (new_in, new_out));
                
                // Add predecessors back to worklist (not successors)
                for pred in self.graph.neighbors_directed(node_idx, Direction::Incoming) {
                    let pred_idx = pred.index();
                    if !in_worklist.contains(&pred_idx) {
                        worklist.push_back(pred_idx);
                        in_worklist.insert(pred_idx);
                    }
                }
            } else if !result.contains_key(&block_idx) {
                // If no change but we haven't recorded this block yet, do so
                result.insert(block_idx, (new_in, new_out));
            }
        }
        
        println!("result: {:#?}", result);
        result
    }
}
