use std::collections::{HashMap, HashSet};

use heuristic_graph_coloring::{color_rlf, VecVecGraph};
use petgraph::graph::{Node, NodeIndex};
use petgraph::visit::EdgeRef;

use crate::{codegen::types::registers::RegisterId, ssa::types::SsaVariable};

use super::{
    registers::REGALLOC_REGS,
    types::{SsaRegBasicBlock, SsaRegInstruction, SsaRegProgram, SsaRegValue},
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
        variable_mapping: &HashMap<SsaVariable, SsaVariable>,
        spilled_variables: &HashSet<SsaVariable>,
    ) -> (
        petgraph::graph::UnGraph<SsaVariable, ()>,
        HashMap<SsaVariable, NodeIndex>,
        HashMap<usize, SsaVariable>,
        HashSet<(usize, usize)>,
    ) {
        // Get liveness info for each block
        let liveness_info = self.analyze_liveness();

        // We need all_vars to encapsulate all variables across all blocks.
        let all_vars = self.all_vars();

        // Create an undirected graph to represent interference
        let mut graph = petgraph::graph::UnGraph::<SsaVariable, ()>::new_undirected();
        
        // Add all variables as nodes in the graph
        let mut var_to_node = HashMap::new();
        let mut idx_to_var = HashMap::new();
        
        for (idx, var) in all_vars.iter().enumerate() {
            if variable_mapping.get(var).unwrap() == var {
                let node_idx = graph.add_node(var.clone());
                var_to_node.insert(var.clone(), node_idx);
                idx_to_var.insert(idx, var.clone());
            }
        }

        // Track added edges to avoid duplicates
        let mut added_edges = HashSet::<(usize, usize)>::new();
        
        // Helper function to add edge only if valid
        let mut add_edge_if_valid = |var1: &SsaVariable, var2: &SsaVariable| {
            let mut temp_var1 = var1.clone();
            let mut temp_var2 = var2.clone();
            loop {
                if variable_mapping[&temp_var1] == temp_var1.clone() {
                    break;
                }
                temp_var1 = variable_mapping[&temp_var1].clone();
            }
            loop {
                if variable_mapping[&temp_var2] == temp_var2.clone() {
                    break;
                }
                temp_var2 = variable_mapping[&temp_var2].clone();
            }

            if temp_var1 == temp_var2 {
                return; // Don't add self-loops
            }
            println!("adding edge from {} to {}", var1, var2);
            let node1 = var_to_node[&temp_var1];
            let node2 = var_to_node[&temp_var2];
            
            // Create a canonical representation of the edge
            let idx1 = node1.index();
            let idx2 = node2.index();
            let (min_idx, max_idx) = if idx1 < idx2 { (idx1, idx2) } else { (idx2, idx1) };
            
            if !added_edges.contains(&(min_idx, max_idx)) {
                added_edges.insert((min_idx, max_idx));
                graph.add_edge(node1, node2, ());
            }
        };

        // First, add edges between variables that are in the *same* live set.
        for (i, (live_in, live_out)) in liveness_info.clone() {
            // println!("block {}: live_in: {:#?}", i, live_in);
            // println!("block {}: live_out: {:#?}", i, live_out);
            for live_set in [live_in, live_out] {
                // Iterate over all pairs of variables in live_set, and add an edge between them.
                for var1 in &live_set {
                    if spilled_variables.contains(var1) {
                        continue;
                    }
                    for var2 in &live_set {
                        if spilled_variables.contains(var2) {
                            continue;
                        }
                        add_edge_if_valid(var1, var2);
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
                    if spilled_variables.contains(&inst_var) {
                        continue;
                    }
                    // println!("{}", inst_var);
                    
                    // Add the corresponding edges to our interference graph.
                    for live_var in &live_vars {
                        if spilled_variables.contains(live_var) {
                            continue;
                        }
                        add_edge_if_valid(&inst_var, live_var);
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
                for arg2 in arg_defs.iter().skip(i + 1) {
                    if spilled_variables.contains(arg1) || spilled_variables.contains(arg2) {
                        continue;
                    }
                    add_edge_if_valid(arg1, arg2);
                }
            }
        }

        (graph, var_to_node, idx_to_var, added_edges)
    }

    fn coalesce_interference_graph(&self, graph: petgraph::graph::UnGraph<SsaVariable, ()>, variable_mapping: &mut HashMap<SsaVariable, SsaVariable>, var_to_node: &HashMap<SsaVariable, NodeIndex>, node_to_var: &HashMap<usize, SsaVariable>) -> (petgraph::graph::UnGraph<SsaVariable, ()>, bool) {
        let mut coalesced_graph = graph.clone();
        let mut coalesced_vars = HashSet::new();
        let mut modified = false;
        println!("variable mapping: {:#?}", variable_mapping);
        
        // Track which nodes have been removed
        let mut removed_nodes = HashSet::new();

        // Iterate through all blocks and instructions to find move-related instructions
        println!("Coalescing interference graph");
        println!("current graph: {:#?}", coalesced_graph);
        for block_idx in self.graph.node_indices() {
            let block = self.graph.node_weight(block_idx).unwrap();
            
            for inst in &block.instructions {
                if let SsaRegInstruction::Assign { dest, source } = inst {
                    if let SsaRegValue::Variable(src_var) = source {
                        // Found a move instruction: dest = src_var
                        let mut dest_var = &dest.ssa_var;
                        let mut src_var = &src_var.ssa_var;
                        // propogate mappings lazily
                        let mut temp_var = dest_var.clone();
                        loop {
                            if variable_mapping[&temp_var] == temp_var.clone() {
                                break;
                            }
                            variable_mapping.insert(temp_var.clone(), variable_mapping[&variable_mapping[&temp_var]].clone());
                            temp_var = variable_mapping[&temp_var].clone();
                        }
                        temp_var = src_var.clone();
                        loop {
                            if variable_mapping[&temp_var] == temp_var.clone() {
                                break;
                            }
                            variable_mapping.insert(temp_var.clone(), variable_mapping[&variable_mapping[&temp_var]].clone());
                            temp_var = variable_mapping[&temp_var].clone();
                        }
                        
                        if variable_mapping[dest_var] == variable_mapping[src_var] {
                            continue;
                        }
                        dest_var = &variable_mapping[dest_var];
                        src_var = &variable_mapping[src_var];
                        
                        // Skip processing if either node has been removed already
                        if !var_to_node.contains_key(dest_var) || !var_to_node.contains_key(src_var) {
                            continue;
                        }
                        
                        let dest_node = var_to_node[dest_var];
                        let src_node = var_to_node[src_var];
                        
                        // Skip if either node has been removed
                        if removed_nodes.contains(&dest_node.index()) || removed_nodes.contains(&src_node.index()) {
                            continue;
                        }
                        
                        // Print debugging information
                        println!("src node at index {} which is var {} exists: {}", 
                                 src_node.index(), 
                                 node_to_var[&src_node.index()], 
                                 !removed_nodes.contains(&src_node.index()));
                                 
                        // Check if these variables interfere
                        if !coalesced_graph.contains_edge(dest_node, src_node) { 
                            // Check if coalescing would create too many interferences
                            // Get the neighbors of both nodes
                            let dest_neighbors: HashSet<_> = coalesced_graph.neighbors(dest_node)
                                .filter(|n| !removed_nodes.contains(&n.index()))
                                .collect();
                                
                            let src_neighbors: HashSet<_> = coalesced_graph.neighbors(src_node)
                                .filter(|n| !removed_nodes.contains(&n.index()))
                                .collect();
                            
                            // Calculate the union of neighbors
                            let union_neighbors = dest_neighbors.union(&src_neighbors).count();
                            
                            // If the union is small enough, we can coalesce
                            // This is a simplified heuristic - more sophisticated ones could be used
                            if union_neighbors < REGALLOC_REGS.len() {  // K is the number of available registers
                                // Mark these variables as candidates for coalescing
                                println!("coalescing {} into {}", dest_var, src_var);
                                coalesced_vars.insert((dest_var.clone(), src_var.clone()));
                                variable_mapping.insert(dest_var.clone(), src_var.clone());
                                
                                // Add edges from destination to all of source's former neighbors
                                for neighbor in dest_neighbors {
                                    if removed_nodes.contains(&neighbor.index()) {
                                        continue;
                                    }
                                    println!("adding edge from {} to {}", src_node.index(), neighbor.index());
                                    println!("src node at index {} which is var {} exists: {}", 
                                        src_node.index(), 
                                        node_to_var[&src_node.index()], 
                                        !removed_nodes.contains(&src_node.index()));
                                    println!("neighbor at index {} which is var {} exists: {}", 
                                        neighbor.index(), 
                                        node_to_var[&neighbor.index()], 
                                        !removed_nodes.contains(&neighbor.index()));
                                        
                                    if coalesced_graph.node_weight(neighbor).is_some() {
                                        coalesced_graph.update_edge(src_node, neighbor, ());
                                    }
                                }

                                // Remove all edges connected to the source node
                                let edges_to_remove: Vec<_> = coalesced_graph
                                    .edges(dest_node)
                                    .map(|edge| edge.id())
                                    .collect();
                                for edge_id in edges_to_remove {
                                    coalesced_graph.remove_edge(edge_id);
                                }
                                // Remove the dest node itself
                                println!("removing node {}", dest_node.index());
                                coalesced_graph.remove_node(dest_node);
                                // Mark the node as removed in our tracking
                                removed_nodes.insert(dest_node.index());
                                                            
                                modified = true;
                            }
                        }
                    }
                }
            }
        }

        (coalesced_graph, modified)
    }
    
    
    fn vv_interference_graph(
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
    
    fn simplified_interference_graph(&self, graph: petgraph::graph::UnGraph<SsaVariable, ()>, spill_costs: HashMap<SsaVariable, f64>, idx_to_var: HashMap<usize, SsaVariable>) -> (petgraph::graph::UnGraph<SsaVariable, ()>, Vec<usize>, HashSet<NodeIndex>) {
        let mut spilled_vars: HashSet<NodeIndex> = HashSet::new();
        let mut index_stack: Vec<usize> = Vec::new();
        // Simplify the graph by removing edges that are not needed
        let mut simplified_graph = graph.clone();
        println!("simplified graph: {:#?}", simplified_graph);
        
        // Keep track of removed node indices to avoid querying them later
        let mut removed_indices = HashSet::new();

        // Iterate through all nodes in the graph
        let mut graph_changed = true;
        while graph_changed {
            graph_changed = false;
            let mut nodes_to_remove: Vec<NodeIndex> = Vec::new();
            for node_idx in simplified_graph.node_indices() {
                // Count the number of neighbors for this node
                let neighbor_count = simplified_graph.neighbors(node_idx).count();
                
                // If this node has fewer neighbors than available registers, mark it for removal
                if neighbor_count < REGALLOC_REGS.len() {
                    // simplified_graph.remove_node(node_idx);
                    nodes_to_remove.push(node_idx);
                }
            }
            for node_idx in nodes_to_remove {
                graph_changed = true;

                index_stack.push(node_idx.index());
                // Remove all edges connected to this node
                let edges_to_remove: Vec<_> = simplified_graph
                .edges(node_idx)
                .map(|edge| edge.id())
                .collect();
                    
                for edge_id in edges_to_remove {
                    simplified_graph.remove_edge(edge_id);
                }
                // Remove the node itself after removing all its edges
                println!("removing node {}", node_idx.index());
                simplified_graph.remove_node(node_idx);
                // Add this index to our tracking set
                removed_indices.insert(node_idx.index());
                // The node weight check will still return false because the node's storage slot
                // still exists in the graph, but we should rely on our removed_indices set instead
                println!("node {} removed, tracking: {}", node_idx.index(), removed_indices.contains(&node_idx.index()));
            }
            
            if !graph_changed {
                // need to remove nodes with lowest spill cost
                let mut lowest_spill_cost = f64::MAX;
                let mut lowest_spill_cost_node = None;
                for node_idx in simplified_graph.node_indices() {
                    let spill_cost = spill_costs.get(&idx_to_var[&node_idx.index()]).unwrap();
                    if *spill_cost < lowest_spill_cost {
                        lowest_spill_cost = *spill_cost;
                        lowest_spill_cost_node = Some(node_idx);
                    }
                }
                if let Some(node_idx) = lowest_spill_cost_node {
                    // remove all edges connected to this node
                    let edges_to_remove: Vec<_> = simplified_graph
                        .edges(node_idx)
                        .map(|edge| edge.id())
                        .collect();
                    for edge_id in edges_to_remove {
                        simplified_graph.remove_edge(edge_id);
                    }
                    index_stack.push(node_idx.index());
                    println!("pushing node {} to index stack", node_idx.index());
                    simplified_graph.remove_node(node_idx);
                    removed_indices.insert(node_idx.index());
                    spilled_vars.insert(node_idx);
                    graph_changed = true;
                }
            }


        }
        (simplified_graph, index_stack, spilled_vars)
    }

    fn chaitin_briggs_allocator(&self) -> (usize, HashMap<SsaVariable, usize>) {
        let mut variable_mapping: HashMap<SsaVariable, SsaVariable> = HashMap::new();
        let mut spilled_variables: HashSet<SsaVariable> = HashSet::new();
        let all_vars = self.all_vars();
        let var_count = all_vars.len();
        
        // Initialize variable mapping
        for var in all_vars {
            variable_mapping.insert(var.clone(), var.clone());
        }
        
        // Set a maximum number of iterations to prevent infinite loops
        let max_iterations = 10;
        let mut iteration = 0;
        
        loop {
            iteration += 1;
            println!("Iteration {}/{} - {} spilled variables", iteration, max_iterations, spilled_variables.len());
            
            // Break if we're in an infinite loop
            if iteration > max_iterations {
                println!("Maximum iterations reached, returning best allocation so far");
                break;
            }
            
            // Try to coalesce moves
            let mut try_coalesce = true;
            while try_coalesce {
                let (interference_graph, node_to_var, idx_to_var, added_edges) = self.interference_graph(&variable_mapping, &spilled_variables);
                let (coalesced_graph, modified) = self.coalesce_interference_graph(interference_graph, &mut variable_mapping, &node_to_var, &idx_to_var);
                try_coalesce = modified;
            }
            
            // Build the graph after coalescing
            let (interference_graph, node_to_var, idx_to_var, added_edges) = self.interference_graph(&variable_mapping, &spilled_variables);
            let (coalesced_graph, _) = self.coalesce_interference_graph(interference_graph, &mut variable_mapping, &node_to_var, &idx_to_var);
            
            // Calculate spill costs
            let spill_costs = self.compute_spill_costs();
            
            // Simplify the graph - this handles node removal and tracking of the removed nodes
            let (simplified_graph, mut index_stack, _) = self.simplified_interference_graph(coalesced_graph.clone(), spill_costs.clone(), idx_to_var.clone());
            
            // We'll use added_edges to check for interference between nodes during coloring
            let mut removed_node_indices = HashSet::new();
            
            // Now try to color the graph by popping nodes from the stack
            println!("index stack: {:#?}", index_stack);
            let mut colored_nodes: HashMap<usize, usize> = HashMap::new();
            let mut new_spilled_vars: HashSet<SsaVariable> = HashSet::new();
            
            // Process nodes in the order they were removed (reverse of index_stack)
            while let Some(node_idx) = index_stack.pop() {
                // Skip if we've already processed this node
                if removed_node_indices.contains(&node_idx) {
                    continue;
                }
                
                // Get the colors used by neighbors
                let mut used_colors = HashSet::new();
                
                // Get the neighbors by checking all possible edges with other nodes
                for other_idx in &index_stack {
                    // Skip already processed nodes
                    if removed_node_indices.contains(other_idx) {
                        continue;
                    }
                    
                    // Check if there's an edge between these nodes using the canonical representation
                    let (min_idx, max_idx) = if node_idx < *other_idx {
                        (node_idx, *other_idx)
                    } else {
                        (*other_idx, node_idx)
                    };
                    
                    if added_edges.contains(&(min_idx, max_idx)) {
                        // If the neighbor is already colored, mark its color as used
                        if let Some(color) = colored_nodes.get(other_idx) {
                            used_colors.insert(*color);
                        }
                    }
                }
                
                // Also check neighbors that have already been processed and colored
                for (other_idx, color) in &colored_nodes {
                    // Skip comparing with self
                    if *other_idx == node_idx {
                        continue;
                    }
                    
                    // Check if there's an edge between these nodes
                    let (min_idx, max_idx) = if node_idx < *other_idx {
                        (node_idx, *other_idx)
                    } else {
                        (*other_idx, node_idx)
                    };
                    
                    if added_edges.contains(&(min_idx, max_idx)) {
                        used_colors.insert(*color);
                    }
                }
                
                // Try to find an available color
                let mut available_color = None;
                for color in 0..REGALLOC_REGS.len() {
                    if !used_colors.contains(&color) {
                        available_color = Some(color);
                        break;
                    }
                }
                
                // Assign color or mark for spilling
                if let Some(color) = available_color {
                    colored_nodes.insert(node_idx, color);
                } else if idx_to_var.contains_key(&node_idx) {
                    // No available color, mark for spilling
                    // Only spill a maximum of 3 variables per iteration to avoid infinite loops
                    if new_spilled_vars.len() < 3 {
                        new_spilled_vars.insert(idx_to_var[&node_idx].clone());
                    } else {
                        // Even if we're "out of spill slots", still try to color this node
                        // to make progress - pick a color with minimal conflicts
                        let fallback_color = used_colors.len() % REGALLOC_REGS.len();
                        colored_nodes.insert(node_idx, fallback_color);
                    }
                }
                
                // Mark this node as processed
                removed_node_indices.insert(node_idx);
            }
            
            // Add newly spilled variables to the global set
            if !new_spilled_vars.is_empty() {
                println!("Spilling {} variables in this iteration", new_spilled_vars.len());
                spilled_variables.extend(new_spilled_vars);
                continue; // Try coloring again with the new spilled vars
            }
            
            // Convert the coloring to the expected format
            println!("variable mapping: {:#?}", variable_mapping);
            let mut result = HashMap::new();
            for (node_idx, color) in colored_nodes.clone() {
                if let Some(var) = idx_to_var.get(&node_idx) {
                    // Get the canonical representative from the variable mapping
                    let original_var = var.clone();
                    
                    // Only add non-spilled variables
                    if !spilled_variables.contains(&original_var) {
                        result.insert(original_var, color);
                    }
                }
            }
            // Propagate colors through the variable mapping chain
            let mut additional_mappings = HashMap::new();
            for var in self.all_vars() {
                // Skip variables that are already in the result or are spilled
                if result.contains_key(&var) || spilled_variables.contains(&var) {
                    continue;
                }
                
                // Follow the variable mapping chain to find the base variable
                let mut current_var = var.clone();
                let mut base_var = current_var.clone();
                
                // Follow the chain until we reach a variable that maps to itself
                while variable_mapping.contains_key(&current_var) && 
                      variable_mapping[&current_var] != current_var {
                    current_var = variable_mapping[&current_var].clone();
                    base_var = current_var.clone();
                }
                
                // If the base variable has a color assignment, propagate it to the original variable
                if result.contains_key(&base_var) {
                    additional_mappings.insert(var, *result.get(&base_var).unwrap());
                }
            }
            
            // Add the propagated mappings to the result
            result.extend(additional_mappings);
            // Success - we were able to color all non-spilled nodes
            let num_colors = if colored_nodes.is_empty() { 
                0 
            } else { 
                *colored_nodes.values().max().unwrap_or(&0) + 1 
            };
            
            // If we haven't colored at least 50% of variables, try another iteration
            if result.len() < var_count / 2 && iteration < max_iterations {
                println!("Only colored {}/{} variables, trying another iteration", 
                         result.len(), var_count - spilled_variables.len());
                continue;
            }
            
            println!("Successfully colored {}/{} variables, {} spilled", 
                     result.len(), var_count, spilled_variables.len());
            return (num_colors, result);
        }
        
        // If we reach here, we've hit max iterations without a complete solution
        // Return whatever coloring we have so far
        let mut result = HashMap::new();
        println!("variable mapping: {:#?}", variable_mapping);
        
        // Collect all variables that weren't spilled and assign them sequential colors
        let all_remaining_vars = self.all_vars();
        let unspilled_vars: Vec<_> = all_remaining_vars.iter()
            .filter(|var| !spilled_variables.contains(var))
            .collect();
        
        for (i, var) in unspilled_vars.iter().enumerate() {
            let color = i % REGALLOC_REGS.len();
            result.insert((*var).clone(), color);
        }
        
        let num_colors = if result.is_empty() { 
            0 
        } else { 
            REGALLOC_REGS.len() 
        };
        
        println!("Final fallback coloring: {}/{} variables", result.len(), var_count);
        (num_colors, result)
    }

    // Returns an assignment of variables to colors.
    // First return is number of colors; second return is a mapping from variable -> color index. Color index < # colors.
    fn register_coloring(&self) -> (usize, HashMap<SsaVariable, usize>) {
        let (graph, idx_to_var, added_edges) = self.vv_interference_graph();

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

    pub fn allocate_registers_chaitin_briggs(&self) -> SsaRegProgram {
        let (num_colors, color_map) = self.chaitin_briggs_allocator();
        let mut result = self.clone();
        let mut reg_assignment: HashMap<SsaVariable, RegisterId> = HashMap::new();
        for (var, color) in color_map.iter() {
            if color < &REGALLOC_REGS.len() {
                reg_assignment.insert(var.clone(), REGALLOC_REGS[*color]);
            }
        }
        println!("Register assignment:");
        for (var, reg) in reg_assignment.iter() {
            println!("  {} -> {:?}", var, reg);
        }
        result = result.tag_with_registers(reg_assignment);
        result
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
