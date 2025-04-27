use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use petgraph::graph::{DiGraph, NodeIndex};
use petgraph::algo::dominators::simple_fast;

use crate::cfg::builder::CfgBuilder;
use crate::cfg::types::{CfgBlock, CfgIrInstruction, CfgIrVariable, CfgIrValue};
use crate::ssa::types::{SsaBlock, SsaProgram, SsaVariable, SsaIrInstruction, SsaPhiInstruction, DominatorInfo};

pub struct SsaConstructor {
    cfg_blocks: BTreeMap<usize, CfgBlock>,
    entry_block: usize,
    method_name: String,
    defs: HashMap<usize, HashSet<String>>,
    variables: HashMap<String, IrVarType>,
}

impl SsaConstructor {
    pub fn new(cfg_blocks: BTreeMap<usize, CfgBlock>, entry_block: usize, method_name: String) -> Self {
        let mut constructor = Self {
            cfg_blocks,
            entry_block,
            method_name,
            defs: HashMap::new(),
            variables: HashMap::new(),
        };
        
        constructor.analyze_variable_definitions();
        
        constructor
    }

    fn analyze_variable_definitions(&mut self) {
        for (block_idx, block) in &self.cfg_blocks {
            let mut block_defs = HashSet::new();
            
            for instruction in &block.instructions {
                match instruction {
                    CfgIrInstruction::Assign(assign) => {
                        block_defs.insert(assign.dest.name.clone());
                        self.variables.insert(assign.dest.name.clone(), assign.dest.var_type.clone());
                    }
                    CfgIrInstruction::AllocVariable(alloc) => {
                        block_defs.insert(alloc.variable.name.clone());
                        self.variables.insert(alloc.variable.name.clone(), alloc.variable.var_type.clone());
                    }
                    CfgIrInstruction::AllocateArgument(alloc) => {
                        block_defs.insert(alloc.dest.name.clone());
                        self.variables.insert(alloc.dest.name.clone(), alloc.dest.var_type.clone());
                    }
                    CfgIrInstruction::ArrayRead(read) => {
                        block_defs.insert(read.dest.name.clone());
                        self.variables.insert(read.dest.name.clone(), read.dest.var_type.clone());
                    }
                    CfgIrInstruction::Call(call) => {
                        if let Some(dest) = &call.dest {
                            block_defs.insert(dest.name.clone());
                            self.variables.insert(dest.name.clone(), dest.var_type.clone());
                        }
                    }
                    _ => {} // other instructions don't define variables?
                }
            }
            
            if !block_defs.is_empty() {
                self.defs.insert(*block_idx, block_defs);
            }
        }
    }

    pub fn from_cfg_builder(cfg_builder: &CfgBuilder) -> Result<HashMap<String, SsaProgram>, String> {
        let mut ssa_programs = HashMap::new();
        
        // Group blocks by method
        let mut method_blocks: HashMap<String, BTreeMap<usize, CfgBlock>> = HashMap::new();
        for (index, block) in &cfg_builder.processed_blocks {
            let method_name = block.method_name.clone();
            method_blocks.entry(method_name.clone())
                .or_insert_with(BTreeMap::new)
                .insert(*index, block.clone());
        }

        // Process each method
        for (method_name, blocks) in method_blocks {
            // Find entry block for this method
            let entry_block = blocks.iter()
                .find(|(_, block)| block.method_name == method_name)
                .map(|(index, _)| *index)
                .ok_or_else(|| format!("no entry block in method {}", method_name))?;

            // Create SSA constructor for this method
            let constructor = SsaConstructor::new(blocks, entry_block, method_name.clone());
            
            // Create SSA program
            let mut ssa_program = SsaProgram::new(entry_block, method_name.clone());
            
            // Step 1: Compute dominator tree
            let (graph, dominators) = constructor.compute_dominance_tree(cfg_builder);
            
            // Populate SSA blocks with control flow and dominance information
            for (block_idx, cfg_block) in &constructor.cfg_blocks {
                let mut ssa_block = SsaBlock::new(*block_idx);
                
                // Copy instructions from CFG block
                for instr in &cfg_block.instructions {
                    ssa_block.instructions.push(SsaIrInstruction::CfgInstruction(instr.clone()));
                }
                
                // Set successors from CFG block
                ssa_block.successors.push(cfg_block.next_true_block_index);
                if let Some(false_idx) = cfg_block.next_false_block_index {
                    ssa_block.successors.push(false_idx);
                }
                
                // Set predecessors by finding blocks that have this block as a successor
                for (pred_idx, pred_block) in &constructor.cfg_blocks {
                    if pred_block.next_true_block_index == *block_idx || 
                       pred_block.next_false_block_index == Some(*block_idx) {
                        ssa_block.predecessors.push(*pred_idx);
                    }
                }
                
                // Set immediate dominator
                if *block_idx != entry_block {
                    let node_idx = graph.node_indices()
                        .find(|&i| graph[i] == *block_idx)
                        .ok_or_else(|| format!("Node not found for block {}", block_idx))?;
                    
                    if let Some(idom) = dominators.immediate_dominator(node_idx) {
                        ssa_block.idom = Some(graph[idom]);
                    }
                }
                
                // Set dominance frontier
                let node_idx = graph.node_indices()
                    .find(|&i| graph[i] == *block_idx)
                    .ok_or_else(|| format!("Node not found for block {}", block_idx))?;
                
                let df = constructor.compute_iterated_dominance_frontier(&dominators, &graph, node_idx);
                ssa_block.dom_frontier = df.iter().map(|&n| graph[n]).collect();
                
                // Add block to SSA program
                ssa_program.blocks.insert(*block_idx, ssa_block);
            }
            
            // Set dominator children after all blocks are created
            for (block_idx, block) in &ssa_program.blocks {
                if let Some(idom) = block.idom {
                    if let Some(idom_block) = ssa_program.blocks.get_mut(&idom) {
                        idom_block.dom_children.push(*block_idx);
                    }
                }
            }
            
            // Step 2: Place phi nodes
            constructor.place_phi_nodes(&mut ssa_program, &graph, &dominators)?;
            
            // Step 3: Rename variables
            constructor.rename_variables(&mut ssa_program)?;
            
            ssa_programs.insert(method_name, ssa_program);
        }

        Ok(ssa_programs)
    }

    fn place_phi_nodes(
        &self,
        ssa_program: &mut SsaProgram,
        graph: &DiGraph<usize, ()>,
        dominators: &petgraph::algo::dominators::Dominators<NodeIndex>,
    ) -> Result<(), String> {
        for var in self.variables.keys() {
            let def_blocks: Vec<usize> = self.defs.iter()
                .filter(|(_, vars)| vars.contains(var))
                .map(|(block, _)| *block)
                .collect();

            let mut phi_blocks = HashSet::new();
            for &def_block in &def_blocks {
                let node_idx = graph.node_indices()
                    .find(|&i| graph[i] == def_block)
                    .ok_or_else(|| format!("Node not found for block {}", def_block))?;
                
                let idf = self.compute_iterated_dominance_frontier(dominators, graph, node_idx);
                
                for block_idx in idf {
                    phi_blocks.insert(block_idx);
                }
            }

            for &block_idx in &phi_blocks {
                let var_type = self.variables.get(var)
                    .ok_or_else(|| format!("Type not found for variable {}", var))?;
                
                let phi = SsaPhiInstruction {
                    dest: CfgIrVariable {
                        name: var.clone(),
                        var_type: var_type.clone(),
                    },
                    sources: HashMap::new(),
                };
                
                if let Some(block) = ssa_program.blocks.get_mut(&block_idx) {
                    block.instructions.insert(0, SsaIrInstruction::Phi(phi));
                }
            }
        }

        Ok(())
    }

    fn rename_variables(&self, ssa_program: &mut SsaProgram) -> Result<(), String> {
        // TODO: Implement variable renaming (done, needs to be tested)
        // 1. Traverse dominator tree in DFS order
        // 2. Maintain stack for variable versions
        // 3. Rename variables in each block
        // 4. Populate phi node sources
        
        // Track current version of each variable
        let mut var_versions: HashMap<String, usize> = HashMap::new();
        // Stack of variable versions for each variable
        let mut var_stacks: HashMap<String, Vec<usize>> = HashMap::new();
        // Track versions at block entry and exit
        let mut block_entry_versions: HashMap<usize, HashMap<String, usize>> = HashMap::new();
        let mut block_exit_versions: HashMap<usize, HashMap<String, usize>> = HashMap::new();
        
        // Initialize stacks and versions only for variables that are actually defined
        let mut defined_vars = HashSet::new();
        for (_, vars) in &self.defs {
            defined_vars.extend(vars);
        }
        
        for var in defined_vars {
            var_stacks.insert(var.clone(), Vec::new());
            // Initialize version to 0 for variables defined in entry block
            if let Some(entry_defs) = self.defs.get(&self.entry_block) {
                if entry_defs.contains(&var) {
                    var_versions.insert(var.clone(), 0);
                }
            }
        }
        
        // Helper function to get next version number for a variable
        let mut get_next_version = |var: &str| -> usize {
            if !defined_vars.contains(var) {
                return 0; // Return 0 for undefined variables
            }
            let version = var_versions.entry(var.to_string())
                .and_modify(|v| *v += 1)
                .or_insert(0);
            *version
        };
        
        // Helper function to rename a variable
        let rename_var = |var: &str, version: usize| -> String {
            format!("{}_{}", var, version)
        };
        
        // Helper function to rename a value (variable or literal)
        let rename_value = |value: &CfgIrValue, var_versions: &HashMap<String, usize>| -> CfgIrValue {
            match value {
                CfgIrValue::Variable(var) => {
                    let version = var_versions.get(&var.name)
                        .copied()
                        .unwrap_or(0);
                    CfgIrValue::Variable(CfgIrVariable {
                        name: rename_var(&var.name, version),
                        var_type: var.var_type.clone(),
                    })
                }
                CfgIrValue::Literal(lit) => CfgIrValue::Literal(lit.clone()),
            }
        };
        
        // Helper function to process a block
        let mut process_block = |block_idx: usize, block: &mut SsaBlock| -> Result<(), String> {
            // Store current versions at block entry
            let mut entry_versions = HashMap::new();
            for (var, version) in &var_versions {
                entry_versions.insert(var.clone(), *version);
            }
            block_entry_versions.insert(block_idx, entry_versions);
            
            // Process phi nodes first
            for instruction in &mut block.instructions {
                if let SsaIrInstruction::Phi(phi) = instruction {
                    // Get next version for the destination
                    let version = get_next_version(&phi.dest.name);
                    let new_name = rename_var(&phi.dest.name, version);
                    
                    // Push version onto stack
                    var_stacks.get_mut(&phi.dest.name)
                        .ok_or_else(|| format!("No stack found for variable {}", phi.dest.name))?
                        .push(version);
                    
                    // Update phi destination
                    phi.dest.name = new_name;
                }
            }
            
            // Process regular instructions
            for instruction in &mut block.instructions {
                match instruction {
                    SsaIrInstruction::CfgInstruction(cfg_inst) => {
                        match cfg_inst {
                            CfgIrInstruction::Assign(assign) => {
                                // Rename source
                                assign.source = rename_value(&assign.source, &var_versions);
                                
                                // Get next version for destination
                                let version = get_next_version(&assign.dest.name);
                                let new_name = rename_var(&assign.dest.name, version);
                                
                                // Push version onto stack
                                var_stacks.get_mut(&assign.dest.name)
                                    .ok_or_else(|| format!("No stack found for variable {}", assign.dest.name))?
                                    .push(version);
                                
                                // Update destination
                                assign.dest.name = new_name;
                            }
                            CfgIrInstruction::ArrayRead(read) => {
                                // Rename index
                                read.index = rename_value(&read.index, &var_versions);
                                
                                // Get next version for destination
                                let version = get_next_version(&read.dest.name);
                                let new_name = rename_var(&read.dest.name, version);
                                
                                // Push version onto stack
                                var_stacks.get_mut(&read.dest.name)
                                    .ok_or_else(|| format!("No stack found for variable {}", read.dest.name))?
                                    .push(version);
                                
                                // Update destination
                                read.dest.name = new_name;
                            }
                            CfgIrInstruction::ArrayWrite(write) => {
                                // Rename index and value
                                write.index = rename_value(&write.index, &var_versions);
                                write.value = rename_value(&write.value, &var_versions);
                            }
                            CfgIrInstruction::BinaryOp(bin_op) => {
                                // Rename operands
                                bin_op.left = rename_value(&bin_op.left, &var_versions);
                                bin_op.right = rename_value(&bin_op.right, &var_versions);
                                
                                // Get next version for destination
                                let version = get_next_version(&bin_op.dest.name);
                                let new_name = rename_var(&bin_op.dest.name, version);
                                
                                // Push version onto stack
                                var_stacks.get_mut(&bin_op.dest.name)
                                    .ok_or_else(|| format!("No stack found for variable {}", bin_op.dest.name))?
                                    .push(version);
                                
                                // Update destination
                                bin_op.dest.name = new_name;
                            }
                            CfgIrInstruction::Call(call) => {
                                // Rename arguments
                                for arg in &mut call.args {
                                    *arg = rename_value(arg, &var_versions);
                                }
                                
                                // Rename destination if it exists
                                if let Some(dest) = &mut call.dest {
                                    let version = get_next_version(&dest.name);
                                    let new_name = rename_var(&dest.name, version);
                                    
                                    // Push version onto stack
                                    var_stacks.get_mut(&dest.name)
                                        .ok_or_else(|| format!("No stack found for variable {}", dest.name))?
                                        .push(version);
                                    
                                    // Update destination
                                    dest.name = new_name;
                                }
                            }
                            _ => {} // Other instructions don't need renaming
                        }
                    }
                    SsaIrInstruction::Phi(phi) => {
                        // Phi nodes were already processed above
                    }
                }
            }
            
            // Store current versions at block exit
            let mut exit_versions = HashMap::new();
            for (var, version) in &var_versions {
                exit_versions.insert(var.clone(), *version);
            }
            block_exit_versions.insert(block_idx, exit_versions);
            
            Ok(())
        };
        
        // Helper function to restore versions when leaving a block
        let restore_versions = |block_idx: usize, var_stacks: &mut HashMap<String, Vec<usize>>, var_versions: &mut HashMap<String, usize>| -> Result<(), String> {
            if let Some(block_versions) = block_entry_versions.get(&block_idx) {
                for (var, version) in block_versions {
                    // Pop all versions newer than the block entry version
                    while let Some(stack_version) = var_stacks.get_mut(var).and_then(|stack| stack.last().copied()) {
                        if stack_version > *version {
                            var_stacks.get_mut(var).unwrap().pop();
                        } else {
                            break;
                        }
                    }
                    // Restore the version
                    var_versions.insert(var.clone(), *version);
                }
            }
            Ok(())
        };
        
        // Process blocks in DFS order of dominator tree
        let mut visited = HashSet::new();
        let mut stack = Vec::new();
        stack.push((self.entry_block, false)); // (block_idx, processed)
        
        while let Some((block_idx, processed)) = stack.pop() {
            if processed {
                // We're leaving this block, but only restore versions if we're backtracking
                // in the dominator tree (i.e., moving to a block that doesn't dominate this one)
                if let Some(block) = ssa_program.blocks.get(&block_idx) {
                    if let Some(idom) = block.idom {
                        // Only restore if we're not moving to our immediate dominator
                        if stack.last().map(|(next, _)| *next != idom).unwrap_or(true) {
                            restore_versions(block_idx, &mut var_stacks, &mut var_versions)?;
                        }
                    } else {
                        // No dominator, so we're at the root - restore versions
                        restore_versions(block_idx, &mut var_stacks, &mut var_versions)?;
                    }
                }
                continue;
            }
            
            if visited.contains(&block_idx) {
                continue;
            }
            visited.insert(block_idx);
            
            // Mark as processed and push back onto stack
            stack.push((block_idx, true));
            
            // Process the block
            if let Some(block) = ssa_program.blocks.get_mut(&block_idx) {
                process_block(block_idx, block)?;
                
                // Add successors to stack in reverse order to maintain DFS
                for &succ in block.successors.iter().rev() {
                    stack.push((succ, false));
                }
            }
        }
        
        // Fill in phi node sources
        for (block_idx, block) in &mut ssa_program.blocks {
            for instruction in &mut block.instructions {
                if let SsaIrInstruction::Phi(phi) = instruction {
                    // Clear existing sources
                    phi.sources.clear();
                    
                    // Get base variable name (without version number)
                    let base_var_name = phi.dest.name.split('_').next()
                        .ok_or_else(|| format!("Invalid variable name format: {}", phi.dest.name))?;
                    
                    // Collect all predecessors (control flow and dominance)
                    let mut all_predecessors = HashSet::new();
                    all_predecessors.extend(&block.predecessors);
                    all_predecessors.extend(&block.true_parent_blocks);
                    all_predecessors.extend(&block.false_parent_blocks);
                    
                    // For each predecessor, add the version of the variable at the end of that block
                    for &pred_idx in &all_predecessors {
                        if let Some(pred_versions) = block_exit_versions.get(&pred_idx) {
                            // Look up version using base variable name
                            if let Some(version) = pred_versions.get(base_var_name) {
                                let source_var = CfgIrVariable {
                                    name: rename_var(base_var_name, *version),
                                    var_type: phi.dest.var_type.clone(),
                                };
                                phi.sources.insert(pred_idx, source_var);
                            }
                        }
                    }
                }
            }
        }
        
        Ok(())
    }

    fn compute_iterated_dominance_frontier(
        &self,
        dominators: &petgraph::algo::dominators::Dominators<NodeIndex>,
        graph: &DiGraph<usize, ()>,
        node: NodeIndex,
    ) -> HashSet<NodeIndex> {
        // Initialize DF^0(n) = {n}
        let mut current_df = HashSet::new();
        current_df.insert(node);
        
        // Keep track of all nodes in the iterated dominance frontier
        let mut idf = HashSet::new();
        idf.insert(node);
        
        // Continue until we reach a fixed point
        loop {
            // Compute DF({n} ∪ DF^i(n))
            let mut new_df = HashSet::new();
            
            // For each node in the current set
            for &n in &current_df {
                // Get all successors of n
                for succ in graph.neighbors_directed(n, petgraph::Direction::Outgoing) {
                    // Check if n dominates any predecessor of succ but not succ itself
                    let mut has_dominated_pred = false;
                    let mut dominates_succ = false;
                    
                    // Check all predecessors of succ
                    for pred in graph.neighbors_directed(succ, petgraph::Direction::Incoming) {
                        if dominators.is_dominated_by(pred, n) {
                            has_dominated_pred = true;
                        }
                    }
                    
                    // Check if n dominates succ
                    dominates_succ = dominators.is_dominated_by(succ, n);
                    
                    // If n dominates a predecessor but not succ itself, add to DF
                    if has_dominated_pred && !dominates_succ {
                        new_df.insert(succ);
                    }
                }
            }
            
            // If we've reached a fixed point (no new nodes added)
            if new_df.is_subset(&idf) {
                break;
            }
            
            // Update current_df and idf
            current_df = new_df.clone();
            idf.extend(new_df);
        }
        
        idf
    }

    fn compute_dominance_tree(
        &self, 
        cfg_builder: &CfgBuilder
    ) -> (DiGraph<usize, ()>, petgraph::algo::dominators::Dominators<NodeIndex>) {
        let mut graph = DiGraph::<usize, ()>::new();
        let mut node_indices: HashMap<usize, NodeIndex> = HashMap::new();
        
        // Add all blocks as nodes
        for &block_idx in self.cfg_blocks.keys() {
            let node_idx = graph.add_node(block_idx);
            node_indices.insert(block_idx, node_idx);
        }
        
        // Add edges based on control flow
        for (block_idx, block) in &self.cfg_blocks {
            let source_idx = node_indices[block_idx];
            
            // Add edge for true branch
            if let Some(target_idx) = node_indices.get(&block.next_true_block_index) {
                graph.add_edge(source_idx, *target_idx, ());
            }
            
            // Add edge for false branch if it exists
            if let Some(false_idx) = block.next_false_block_index {
                if let Some(target_idx) = node_indices.get(&false_idx) {
                    graph.add_edge(source_idx, *target_idx, ());
                }
            }
        }
        
        // Compute dominators starting from entry block
        let dominators = simple_fast(&graph, node_indices[&self.entry_block]);
        
        (graph, dominators)
    }
}