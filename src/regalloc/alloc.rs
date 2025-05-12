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
        if let Some((var, _)) = &self.conditional {
            all_vars.insert(var.ssa_var.clone());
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

    /*
    // Get all variables and create mappings
    let all_vars = self.all_vars();
    // println!("Number of variables: {}", all_vars.len());

    let mut var_to_idx = HashMap::new();
    let mut idx_to_var = HashMap::new();
    for (idx, var) in all_vars.iter().enumerate() {
        var_to_idx.insert(var.clone(), idx);
        idx_to_var.insert(idx, var.clone());
        // println!("Variable {}: {}", idx, var);
    }

    // Create empty graph
    let mut graph = VecVecGraph::new(all_vars.len());
    let mut added_edges = HashSet::<(usize, usize)>::new();

    // Helper to add edge
    let mut add_edge = |a: usize, b: usize| {
        if a != b {
            // Don't add self-loops
            let (min, max) = if a < b { (a, b) } else { (b, a) };
            if !added_edges.contains(&(min, max)) {
                added_edges.insert((min, max));
                graph.add_edge(min, max);
                // println!(
                //     "Added edge between {} and {}",
                //     idx_to_var[&min], idx_to_var[&max]
                // );
            }
        }
    };

    // Process each block in the program
    for block_idx in self.graph.node_indices() {
        let block = self.graph.node_weight(block_idx).unwrap();
        // println!("Processing block {}", block_idx.index());

        // For each instruction, compute the set of variables that are live after it
        let mut live_after = vec![HashSet::new(); block.instructions.len()];

        // First, do a backward pass to compute live variables after each instruction
        let mut live_vars = HashSet::new();

        // Handle the end of the block (conditional)
        if let Some(cond) = &block.conditional {
            if var_to_idx.contains_key(&cond.ssa_var) {
                live_vars.insert(cond.ssa_var.clone());
            }
        }

        // Process instructions in reverse order to compute liveness
        for i in (0..block.instructions.len()).rev() {
            let inst = &block.instructions[i];

            // Remove variables defined by this instruction from live set
            if let Some(def_var) = inst.get_def() {
                live_vars.remove(&def_var);
            }

            // Add variables used by this instruction to live set
            live_vars.extend(inst.get_uses());

            // Record live variables after executing this instruction
            live_after[i] = live_vars.clone();
        }

        // Now, do a forward pass to check for interferences
        let mut defined_vars = HashSet::new();

        for i in 0..block.instructions.len() {
            let inst = &block.instructions[i];

            // If this instruction defines a variable
            if let Some(def_var) = inst.get_def() {
                if var_to_idx.contains_key(&def_var) {
                    let def_idx = *var_to_idx.get(&def_var).unwrap();

                    // The newly defined variable interferes with all currently live variables
                    for live_var in &live_after[i] {
                        if var_to_idx.contains_key(live_var) {
                            let live_idx = *var_to_idx.get(live_var).unwrap();
                            add_edge(def_idx, live_idx);
                        }
                    }

                    // Also, this definition interferes with all previously defined variables
                    // that are used later
                    for other_var in &defined_vars {
                        // Check if other_var is used after this point (is in any live set)
                        for j in i..block.instructions.len() {
                            if live_after[j].contains(other_var) {
                                if var_to_idx.contains_key(other_var) {
                                    let other_idx = *var_to_idx.get(other_var).unwrap();
                                    add_edge(def_idx, other_idx);
                                    break;
                                }
                            }
                        }
                    }

                    // Add this variable to the set of defined variables
                    defined_vars.insert(def_var);
                }
            }
        }
    }

    // println!("Interference graph has {} edges", added_edges.len());
    // println!("mapping: {:#?}", idx_to_var);
    (graph, idx_to_var)
    */

    fn interference_graph(
        &self,
    ) -> (
        VecVecGraph,
        HashMap<usize, SsaVariable>,
        HashSet<(usize, usize)>,
    ) {
        // Get liveness info for each block
        let liveness_info = self.analyze_liveness();

        // We need all_vars to encapsulate all variables across all blocks.
        let all_vars = self.all_vars();

        // println!("All variables: {:#?}", all_vars);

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
        for (i, (live_in, live_out)) in liveness_info.clone() {
            // println!("block {}: live_in: {:#?}", i, live_in);
            // println!("block {}: live_out: {:#?}", i, live_out);
            for live_set in [live_in, live_out] {
                // Iterate over all pairs of variables in live_set, and add an edge between them.
                for var1 in live_set.clone() {
                    // println!("var1 = {}", var1);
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
                // If we encounter a regular def, it must intefere with everything in `live_vars`.
                if let Some(inst_var) = inst.get_def() {
                    // println!("{}", inst_var);
                    let inst_var_idx = var_to_idx.get(&inst_var).unwrap();

                    // Add the corresponding edges to our interference graph.
                    for live_var in live_vars.clone() {
                        let live_var_idx = var_to_idx.get(&live_var).unwrap();
                        add_edge_if_valid(*inst_var_idx, *live_var_idx);
                    }

                    // Then update our live_vars set. Remove anything defined by the instruction; add anything used by the instruction.
                    live_vars.remove(&inst_var);
                    live_vars.extend(inst.get_uses());
                } else {
                    live_vars.extend(inst.get_uses());
                }
            }
        }

        // Add interference edges between all pairs of arguments in each block
        for block_idx in self.graph.node_indices() {
            let block = self.graph.node_weight(block_idx).unwrap();

            // Find all argument definitions in this block
            let mut arg_defs = Vec::new();
            for inst in &block.instructions {
                if let SsaRegInstruction::ArgumentDef { var, .. } = inst {
                    arg_defs.push(var.ssa_var.clone());
                }
            }

            // Add interference edges between all pairs of arguments
            for (i, arg1) in arg_defs.iter().enumerate() {
                let idx1 = var_to_idx.get(arg1).unwrap();
                for arg2 in arg_defs.iter().skip(i + 1) {
                    let idx2 = var_to_idx.get(arg2).unwrap();
                    add_edge_if_valid(*idx1, *idx2);
                }
            }
        }

        (graph, idx_to_var, added_edges)
    }

    // Returns an assignment of variables to colors.
    // First return is number of colors; second return is a mapping from variable -> color index. Color index < # colors.
    fn register_coloring(&self) -> (usize, HashMap<SsaVariable, usize>) {
        let (graph, idx_to_var, added_edges) = self.interference_graph();

        // Print graph for debugging
        // println!("Interference graph:");

        for (node_idx, var) in &idx_to_var {
            // Collect neighbors
            let mut neighbors = Vec::new();

            for (other_idx, other_var) in &idx_to_var {
                if node_idx == other_idx {
                    continue; // Skip self
                }

                // Check if there's an edge using the same edge canonicalization as in the original code
                let (min, max) = if node_idx < other_idx {
                    (*node_idx, *other_idx)
                } else {
                    (*other_idx, *node_idx)
                };
                if added_edges.contains(&(min, max)) {
                    neighbors.push(other_var.to_string());
                }
            }

            // println!("  {} -> [{}]", var, neighbors.join(", "));
        }

        // Use the best algorithm for now
        let coloring = color_rlf(&graph);
        if coloring.is_empty() {
            return (0, HashMap::new());
        }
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
            // Identify variables that need to be spilled due to high connectivity
            return None;
        }

        let mut reg_map = HashMap::new();
        for (var, color) in color_map.iter() {
            reg_map.insert(var.clone(), REGALLOC_REGS[*color]);
        }

        Some(reg_map)
    }

    pub fn allocate_registers(&self) -> SsaRegProgram {
        let mut result = self.clone();
        // While we have register pressure > 12, keep optimizing.
        /*
        while let Some((ssa_var, spill_loc, reload_locs)) = result.find_best_spill_location() {
            result = result.insert_spills_reloads(ssa_var, spill_loc, reload_locs);
        }
        */
        // Now we don't have any locations with register pressure > 12.
        // let regalloc_result = result.try_register_assignment();
        let regalloc_result: (usize, HashMap<SsaVariable, usize>) = result.register_coloring();
        // Print register assignment for debugging
        /*
        if let Some(assignment) = &regalloc_result {
            println!("Register assignment:");
            for (var, reg) in assignment.iter() {
                println!("  {} -> {:?}", var, reg);
            }
        }
        if regalloc_result.is_none() {
            panic!("removed all locations with register pressure > num regs available, but could not color graph with less than num_regs colors")
        }
        */

        let mut reg_assignment: HashMap<SsaVariable, RegisterId> = HashMap::new();
        for (var, color) in regalloc_result.1.iter() {
            if color < &REGALLOC_REGS.len() {
                reg_assignment.insert(var.clone(), REGALLOC_REGS[*color]);
            }
        }

        result = result.tag_with_registers(reg_assignment);
        result
    }
}

// So overall flow is as such:
// try register assignment
// if it doesn't work, split the longest chain, insert spills and reloads, and try again
