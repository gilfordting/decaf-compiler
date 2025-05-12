use std::collections::{HashMap, HashSet, VecDeque};

use petgraph::{
    algo::dominators::{self},
    graph::NodeIndex,
    Direction,
};

use crate::ssa::types::SsaVariable;

use super::{
    registers::REGALLOC_REGS,
    types::{SsaRegBasicBlock, SsaRegInstruction, SsaRegProgram},
};

#[derive(Debug, Clone)]

struct SpillCostMap {
    map: HashMap<SsaVariable, f64>,
}

impl SpillCostMap {
    fn new() -> Self {
        SpillCostMap {
            map: HashMap::new(),
        }
    }

    // Merges several SpillCostMaps into a single one, by taking minimum across all costs if a variable appears multiple times.
    fn merge(maps: Vec<Self>) -> Self {
        let mut overall_map = HashMap::new();
        for spill_map in maps {
            for (var, cost) in spill_map.map {
                let min = overall_map.get(&var).unwrap_or(&f64::INFINITY).min(cost);
                overall_map.insert(var, min);
            }
        }

        SpillCostMap { map: overall_map }
    }

    fn increment_all(&mut self) {
        for cost in self.map.values_mut() {
            *cost += 1.0;
        }
    }

    fn zero_vars(&mut self, vars: HashSet<SsaVariable>) {
        for var in vars {
            self.map.insert(var, 0.0);
        }
    }

    fn remove_var(&mut self, var: SsaVariable) {
        self.map.remove(&var);
    }

    fn num_live_vars(&self) -> usize {
        self.map.keys().len()
    }

    // Returns variables sorted by spill cost in descending order
    fn get_variables_decreasing_cost(&self) -> Vec<(SsaVariable, f64)> {
        let mut vars: Vec<(SsaVariable, f64)> = self
            .map
            .iter()
            .map(|(var, cost)| (var.clone(), *cost))
            .collect();
        vars.sort_by(|(_, cost1), (_, cost2)| cost2.partial_cmp(cost1).unwrap());
        vars
    }
}

// We insert the spill *right before* inst_idx.
#[derive(Debug, Clone)]
pub struct InstInsertLocation {
    block_idx: usize,
    inst_idx: usize,
}

impl PartialEq for SpillCostMap {
    fn eq(&self, other: &Self) -> bool {
        // First check that they have exactly the same set of keys
        let self_keys: HashSet<&SsaVariable> = self.map.keys().collect();
        let other_keys: HashSet<&SsaVariable> = other.map.keys().collect();
        if self_keys != other_keys {
            return false;
        }

        // Then check that corresponding values are close enough
        const EPSILON: f64 = 1e-10;
        for (var, self_cost) in &self.map {
            let other_cost = other.map.get(var).unwrap();
            if (self_cost - other_cost).abs() > EPSILON {
                return false;
            }
        }
        true
    }
}

impl SsaRegBasicBlock {
    // Calculates IN and OUT for this basic block.
    // IN: spill costs if we insert a spill for the corresponding variable right before this block.
    // OUT: spill costs if we insert a spill for the corresponding variable right after this block.
    fn updated_spill_costs(&self, succ_ins: Vec<SpillCostMap>) -> (SpillCostMap, SpillCostMap) {
        let spill_out = SpillCostMap::merge(succ_ins);
        let mut spill_in = spill_out.clone();
        if let Some((var, _)) = self.conditional.clone() {
            spill_in.increment_all();
            spill_in.zero_vars(HashSet::from_iter([var.ssa_var].iter().cloned()));
        }
        for inst in self.instructions.iter().rev() {
            // What about an instruction that uses and defines the same variable? Like a = a + 1
            // This gets serialized into use a, def a
            // So when we go backwards, we need to process the def, then the use.

            // If this instruction defined a variable, we remove it from our map.
            if let Some(var) = inst.get_def() {
                spill_in.remove_var(var);
            }
            let used_vars = inst.get_uses();
            // println!("Used variables: {:#?}", used_vars);
            // Increment all variables
            spill_in.increment_all();
            // But update the used vars to be 0
            spill_in.zero_vars(used_vars);
        }

        (spill_in, spill_out)
    }
}

impl SsaRegProgram {
    pub fn compute_spill_costs(&self) -> HashMap<SsaVariable, f64> {
        let mut spill_costs = HashMap::new();
        // Iterate over all blocks in the program
        for block_idx in self.graph.node_indices() {
            let block = self.graph.node_weight(block_idx).unwrap();
            
            // Process each instruction in the block
            for inst in &block.instructions {
                // For each variable used in the instruction, increment its spill cost
                for var in inst.get_uses() {
                    let cost = spill_costs.entry(var).or_insert(0.0);
                    *cost += 10.0_f64.powi(self.graph[block_idx].loop_depth as i32);
                }
                
                // If the instruction defines a variable, also increment its spill cost
                if let Some(var) = inst.get_def() {
                    let cost = spill_costs.entry(var).or_insert(0.0);
                    *cost += 10.0_f64.powi(self.graph[block_idx].loop_depth as i32);
                }
            }
            
            // Also consider variables used in conditionals
            if let Some((var, _)) = &block.conditional {
                let cost = spill_costs.entry(var.ssa_var.clone()).or_insert(0.0);
                *cost += 10.0_f64.powi(self.graph[block_idx].loop_depth as i32);
            }
        }
        
        spill_costs
    }

    // Calculates the spill costs at the beginning and end of blocks.
    // So if we put a spill instruction right before or right after an entire block, what is the cost?
    fn analyze_spill_costs(&self) -> HashMap<usize, (SpillCostMap, SpillCostMap)> {
        // Iterate over all basic blocks. We need to do the instruction-level liveness analysis again.
        // This is another lattice iteration algorithm.
        // We merge from successors.

        // Maps block index to the cost map.
        // The cost map maps variables to their spill cost.
        let mut costs_in = HashMap::new();
        let mut costs_out = HashMap::new();

        let mut worklist = VecDeque::new();
        for block_idx in self.graph.node_indices() {
            // println!("initializing for block {:#?}", block_idx);
            let idx = block_idx.index();
            // Iinitialize our information to empty spill maps.
            costs_in.insert(idx, SpillCostMap::new());
            costs_out.insert(idx, SpillCostMap::new());
            // All blocks are initially in the worklist.
            worklist.push_back(idx)
        }

        let mut result = HashMap::new();

        while let Some(block_idx) = worklist.pop_front() {
            let node_idx = NodeIndex::new(block_idx);
            let block = self.graph.node_weight(node_idx).unwrap();
            // Get successors, and their spill cost maps.
            let successors: Vec<usize> = self
                .graph
                .neighbors_directed(node_idx, Direction::Outgoing)
                .map(|n| n.index())
                .collect();
            let succ_ins = successors
                .iter()
                .map(|succ| costs_in.get(succ).unwrap().clone())
                .collect();
            // println!("Calculating updated spill costs for block {}", block_idx);
            let (new_in, new_out) = block.updated_spill_costs(succ_ins);
            // println!("Got {:#?} and {:#?}", new_in, new_out);

            let old_in = costs_in.get(&block_idx).unwrap().clone();
            let old_out = costs_out.get(&block_idx).unwrap().clone();
            // If either one changed: update, and add successors back to worklist.
            if new_in != old_in || new_out != old_out {
                costs_in.insert(block_idx, new_in.clone());
                costs_out.insert(block_idx, new_out.clone());
                result.insert(block_idx, (new_in, new_out));
            }
        }

        result
    }
    // okay -- we can get the spill costs at the beginning and end of each block.
    // what now? how do we find the single longest def-use chain?

    // This variable is spillable at the location if:
    // for all of the places where the variable is next used,
    // this location dominates it.
    // If it is possible to spill at this location, returns all the places where reloads should go, wrapped by Some.
    // If not possible, returns None.
    fn reloads_from_spill(
        &self,
        var: SsaVariable,
        insert_loc: InstInsertLocation,
    ) -> Option<Vec<InstInsertLocation>> {
        // Get the method name from the block containing the spill location
        let spill_block = self
            .graph
            .node_weight(NodeIndex::new(insert_loc.block_idx))
            .unwrap();
        let method_name = spill_block.method_name.clone().unwrap();
        let method_entry_block_idx = NodeIndex::new(self.method_entries[&method_name]);

        // Calculate dominance relations starting from the entrypoint of this method
        let dom_relations = dominators::simple_fast(&self.graph, method_entry_block_idx);
        // Set up BFS
        let mut queue = VecDeque::new();
        let mut visited = HashSet::new();
        let mut insert_locations = Vec::new();

        // Start from the block containing the spill location
        queue.push_back(NodeIndex::new(insert_loc.block_idx));
        // visited.insert(loc.block_idx);
        // We should be able to revisit this block a *single* time.

        while let Some(curr_block_node_idx) = queue.pop_front() {
            let block = self.graph.node_weight(curr_block_node_idx).unwrap();
            let curr_block_idx = curr_block_node_idx.index();
            // Look at this block.
            // If our variable *is* used in this block, we want to terminate graph traversal.
            // Otherwise, we keep going.
            let mut use_found = false;
            // Check if variable is used in this block
            for (inst_idx, inst) in block.instructions.iter().enumerate() {
                // If we're in the original block, we:
                // only check instructions after the spill point if this is our first time visiting.
                // only check instructions *before* the spill point if this is our second time visiting.
                if curr_block_idx == insert_loc.block_idx {
                    // First time visiting means visited does not contain curr_block_idx
                    if !visited.contains(&curr_block_idx) {
                        // So if it's the first time, we only process instructions at or after insert_loc.inst_idx
                        if inst_idx < insert_loc.inst_idx {
                            continue;
                        }
                    } else {
                        // But if we got here a second time, we'll end up inserting a reload before a spill.
                        return None;
                    }
                }
                if inst.get_uses().contains(&var) {
                    // If we use the variable here, we don't want to go past this block anyways.

                    // If we found a use that is *not* dominated by our spill, we should return None.
                    // If this block's dominators doesn't contain loc.block_idx, the original spill location will never work.
                    let curr_block_dominators: HashSet<NodeIndex<u32>> = dom_relations
                        .dominators(curr_block_node_idx)
                        .unwrap()
                        .collect();
                    if !curr_block_dominators.contains(&NodeIndex::new(insert_loc.block_idx)) {
                        return None;
                    }
                    use_found = true;
                    insert_locations.push(InstInsertLocation {
                        block_idx: curr_block_node_idx.index(),
                        inst_idx,
                    });
                    break;
                }
            }

            if !use_found {
                // Add unvisited successors to queue
                for succ in self
                    .graph
                    .neighbors_directed(curr_block_node_idx, Direction::Outgoing)
                {
                    let succ_idx = succ.index();
                    if !visited.contains(&succ_idx) {
                        visited.insert(succ_idx);
                        queue.push_back(succ);
                    }
                }
            }
        }

        Some(insert_locations)
    }

    // returns variable to spill, and the location to spill it. the returned location is the instruction number that we insert the spill right before, and the block number
    // We need to find the best spill location that occurs at a point where the number of live variables is > num registers available.
    pub fn find_best_spill_location(
        &self,
    ) -> Option<(SsaVariable, InstInsertLocation, Vec<InstInsertLocation>)> {
        let block_spill_costs = self.analyze_spill_costs();
        // println!("block spill costs: {:#?}", block_spill_costs);
        let mut best_cost = 0.0;
        // variable and location
        let mut best_info = None;
        // let mut best_var = None;
        // let mut best_location = None;

        // Process each block
        for node_idx in self.graph.node_indices() {
            let block_idx = node_idx.index();
            let block = self.graph.node_weight(node_idx).unwrap();
            // println!("getting {} from block_spill_costs", block_idx);
            // Not all the blocks have block spill costs, because they're weird and never got past empty sets. If that's the case, we just ignore them.
            let spill_info = block_spill_costs.get(&block_idx);
            if spill_info.is_none() {
                continue;
            }
            let (_, spill_out) = spill_info.unwrap();
            let mut spill_costs = spill_out.clone();
            if let Some((var, _)) = block.conditional.clone() {
                // counts as a use
                spill_costs.increment_all();
                spill_costs.zero_vars(HashSet::from_iter([var.ssa_var].iter().cloned()));
            }
            for (inst_idx, inst) in block.instructions.iter().enumerate().rev() {
                // Update spill costs based on this instruction.
                if let Some(var) = inst.get_def() {
                    spill_costs.remove_var(var);
                }
                let used_vars = inst.get_uses();
                spill_costs.increment_all();
                spill_costs.zero_vars(used_vars);
                // Now look at the spill cost.
                // We only care about the spill costs if the number of live variables > num registers available.
                if spill_costs.num_live_vars() <= REGALLOC_REGS.len() {
                    continue;
                }
                // Now, we look at all the live variables.
                // Which one can we spill?
                // We need to choose a variable such that this block dominates all the next uses.
                for (var, cost) in spill_costs.get_variables_decreasing_cost() {
                    let insert_loc = InstInsertLocation {
                        block_idx,
                        inst_idx,
                    };
                    // If this is better than what we currently have and is also a valid spill location, save it!
                    if cost > best_cost {
                        if let Some(reload_locs) =
                            self.reloads_from_spill(var.clone(), insert_loc.clone())
                        {
                            best_cost = cost;
                            best_info = Some((var, insert_loc, reload_locs))
                        }
                    }
                }
            }
        }

        best_info
    }

    pub fn insert_spills_reloads(
        &self,
        var: SsaVariable,
        spill_loc: InstInsertLocation,
        reload_locs: Vec<InstInsertLocation>,
    ) -> Self {
        let mut result = self.clone();

        // Create new instructions for each block by iterating over all blocks
        for node_idx in result.graph.node_indices() {
            let block = result.graph.node_weight_mut(node_idx).unwrap();
            let mut new_instructions = Vec::new();

            // Iterate through instructions, inserting spills/reloads at correct positions
            for (inst_idx, inst) in block.instructions.iter().enumerate() {
                if node_idx.index() == spill_loc.block_idx && inst_idx == spill_loc.inst_idx {
                    new_instructions.push(SsaRegInstruction::Spill(var.to_reg_form()));
                }
                for reload_loc in &reload_locs {
                    if node_idx.index() == reload_loc.block_idx && inst_idx == reload_loc.inst_idx {
                        new_instructions.push(SsaRegInstruction::Reload(var.to_reg_form()));
                    }

                    // If both the reload_loc and spill_loc are in the *same block*, the reload must come after the spill.
                    if reload_loc.block_idx == spill_loc.block_idx {
                        assert!(reload_loc.inst_idx > spill_loc.inst_idx);
                    }
                }
                new_instructions.push(inst.clone());
            }

            // Should never need to insert at the end.
            if node_idx.index() == spill_loc.block_idx
                && spill_loc.inst_idx == block.instructions.len()
            {
                panic!("Tried to insert spill instruction at the end of a block");
            }
            for reload_loc in &reload_locs {
                if node_idx.index() == reload_loc.block_idx
                    && reload_loc.inst_idx == block.instructions.len()
                {
                    panic!("Tried to insert reload instruction at the end of a block");
                }
            }

            block.instructions = new_instructions;
        }

        result
    }
}
