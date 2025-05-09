use std::collections::{HashMap, HashSet};

use heuristic_graph_coloring::{color_rlf, VecVecGraph};
use petgraph::graph::NodeIndex;

use crate::{codegen::types::registers::RegisterId, ssa::types::SsaVariable};

use super::{
    registers::REGALLOC_REGS,
    types::{SsaRegBasicBlock, SsaRegInstruction, SsaRegProgram},
};

// Functions for:
// computing interference graph
// coloring the graph
// attempting to assign registers to colors
// inserting spill instructions if register assignment did not work

impl SsaRegInstruction {
    fn all_vars(&self) -> HashSet<SsaVariable> {
        let mut vars = HashSet::new();
        if let Some(def) = self.get_def() {
            vars.insert(def);
        }
        vars.extend(self.get_uses().iter().cloned());
        vars
    }
}

impl SsaRegBasicBlock {
    fn all_vars(&self) -> HashSet<SsaVariable> {
        let mut all_vars = HashSet::new();
        for inst in &self.instructions {
            all_vars.extend(inst.all_vars().iter().cloned());
        }
        all_vars
    }
}

impl SsaRegProgram {
    pub fn all_vars(&self) -> HashSet<SsaVariable> {
        let mut all_vars = HashSet::new();
        for node_idx in self.graph.node_indices() {
            let block = self.graph.node_weight(node_idx).unwrap();
            all_vars.extend(block.all_vars().iter().cloned());
        }
        all_vars
    }

    fn interference_graph(&self) -> (VecVecGraph, HashMap<usize, SsaVariable>) {
        // Get liveness info for each block
        let liveness_info = self.analyze_liveness();

        // We need all_vars to encapsulate all variables across all blocks.
        let all_vars = self.all_vars();

        // // Count unique variables across all live_in and live_out sets
        // let mut all_vars = HashSet::new();
        // for (_, (live_in, live_out)) in liveness_info.clone() {
        //     all_vars.extend(live_in.iter().cloned());
        //     all_vars.extend(live_out.iter().cloned());
        // }

        println!("All variables: {:#?}", all_vars);

        // We need to be able to map variables to their graph index (0 to `num_vars`-1) and vice versa, because we are using a different library.
        let mut var_to_idx = HashMap::new();
        let mut idx_to_var = HashMap::new();
        for (idx, var) in all_vars.iter().enumerate() {
            var_to_idx.insert(var.clone(), idx);
            idx_to_var.insert(idx, var.clone());
        }

        let mut graph = VecVecGraph::new(all_vars.len());
        let mut added_edges = HashSet::<(usize, usize)>::new();
        // From documentation: "Note: avoid adding edges multiple times or adding an edge of a vertex to itself (a loop) as this confuses the algorithms."
        // Helper function to add edge only if valid: no adding multiple times or adding edge of vertex to itself. Edges are canonicalized with a < b.
        let mut add_edge_if_valid = |a: usize, b: usize| {
            let (min, max) = if a < b { (a, b) } else { (b, a) };
            if min != max && !added_edges.contains(&(min, max)) {
                added_edges.insert((min, max));
                graph.add_edge(min, max);
            }
        };

        // First, add edges between variables that are in the *same* live set.
        for (_, (live_in, live_out)) in liveness_info.clone() {
            for live_set in [live_in, live_out] {
                // Iterate over all pairs of variables in live_set, and add an edge between them.
                for var1 in live_set.clone() {
                    let idx1 = var_to_idx.get(&var1).unwrap();
                    for var2 in live_set.clone() {
                        let idx2 = var_to_idx.get(&var2).unwrap();
                        add_edge_if_valid(*idx1, *idx2);
                    }
                }
            }
        }

        // Next, process each block.
        for (block_idx, (_, live_out)) in liveness_info.clone() {
            let block = self.graph.node_weight(NodeIndex::new(block_idx)).unwrap();
            let mut live_vars = live_out.clone();
            // Iterate through the instructions in each block, in reverse order.
            for inst in block.instructions.iter().rev() {
                // ok supposedly if you are doing ssa then u can just treat spills and reloads as uses and defs, respectively
                // match inst {
                // SsaRegInstruction::Spill(ssa_reg_variable) => todo!(),
                // SsaRegInstruction::Reload(ssa_reg_variable) => {
                //     // If we encounter a reload instruction while going backwards, the variable must *already* be in our live set.
                //     // If this is not the case, we did not split a range.
                //     // There must be some def-use chain that then gets turned into def spill reload use.
                //     let inst_var = ssa_reg_variable.to_no_reg_form();
                //     assert!(live_vars.contains(&inst_var));
                //     // We explicitly remove it from our live set in order to split the liveness range.
                //     live_vars.remove(&inst_var);
                //     // But we don't add any edges to the interference graph.
                // }
                // _ => {
                // If we encounter a regular def, it must intefere with everything in `live_vars`.
                if let Some(inst_var) = inst.get_def() {
                    println!("{}", inst_var);
                    let inst_var_idx = var_to_idx.get(&inst_var).unwrap();

                    // Add the corresponding edges to our interference graph.
                    for live_var in live_vars.clone() {
                        let live_var_idx = var_to_idx.get(&live_var).unwrap();
                        add_edge_if_valid(*inst_var_idx, *live_var_idx);
                    }

                    // Then update our live_vars set. Remove anything defined by the instruction; add anything used by the instruction.
                    live_vars.remove(&inst_var);
                    live_vars.extend(inst.get_uses());
                }
                // }
            }
        }

        (graph, idx_to_var)
    }

    // Returns an assignment of variables to colors.
    // First return is number of colors; second return is a mapping from variable -> color index. Color index < # colors.
    fn register_coloring(&self) -> (usize, HashMap<SsaVariable, usize>) {
        let (graph, idx_to_var) = self.interference_graph();

        // Use the best algorithm for now
        let coloring = color_rlf(&graph);
        let num_colors = coloring.iter().max().unwrap() + 1;

        let mut mapping = HashMap::new();

        for (var_idx, color) in coloring.iter().enumerate() {
            let var = idx_to_var.get(&var_idx).unwrap();
            mapping.insert(var.clone(), *color);
        }

        (num_colors, mapping)
    }

    // If a register assignment is possible, return it as a Some.
    // Otherwise, we complain that it's not possible by returning a None.
    fn try_register_assignment(&self) -> Option<HashMap<SsaVariable, RegisterId>> {
        let (num_colors, color_map) = self.register_coloring();

        if num_colors > REGALLOC_REGS.len() {
            return None;
        }

        let mut reg_map = HashMap::new();
        for (var, color) in color_map.iter() {
            reg_map.insert(var.clone(), REGALLOC_REGS[*color]);
        }

        Some(reg_map)
    }

    pub fn optimize(&self) -> SsaRegProgram {
        let mut result = self.clone();
        // While we have register pressure > 12, keep optimizing.
        while let Some((ssa_var, spill_loc, reload_locs)) = result.find_best_spill_location() {
            result = result.insert_spills_reloads(ssa_var, spill_loc, reload_locs);
        }
        // Now we don't have any locations with register pressure > 12.
        let regalloc_result = result.try_register_assignment();
        if regalloc_result.is_none() {
            panic!("removed all locations with register pressure > num regs available, but could not color graph with less than num_regs colors")
        }

        let reg_assignment = regalloc_result.unwrap();
        result = result.tag_with_registers(reg_assignment);
        result
    }
}

// So overall flow is as such:
// try register assignment
// if it doesn't work, split the longest chain, insert spills and reloads, and try again
