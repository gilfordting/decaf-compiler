use crate::{ir::types::*, ssa::types::*};
use std::collections::{HashMap, HashSet};

pub struct DataflowOptimizer {
    ssa_program: SsaProgram,
}

impl DataflowOptimizer {
    pub fn new(ssa_program: SsaProgram) -> Self {
        Self { ssa_program }
    }

    pub fn optimize(&mut self) -> SsaProgram {
        for _ in 0..15 {
            // println!("running global copy propagation");
            self.run_global_copy_propagation();
            // println!("running common subexpression elimination");
            self.run_common_subexpression_elimination();
            // println!("running dead code elimination");
            self.run_dead_code_elimination();
            // println!("running global constant folding");
            self.run_global_constant_folding();
        }
        self.ssa_program.clone()
    }

    pub fn run_global_constant_folding(&mut self) {
        // println!("inside global constant folding");
        // also does unreachable code elimination lol
        // Initialize a worklist with all blocks in the program
        let mut worklist: Vec<usize> = (0..self.ssa_program.graph.node_count()).collect();
        let mut constant_table: HashMap<String, SsaValue> = HashMap::new();
        let mut changed = true;

        for _ in 0..10 {
            changed = false;
            // println!("worklist: {:?}", worklist);

            let mut i = 0;
            while i < worklist.len() {
                let block_idx = worklist[i];
                let node_idx = petgraph::graph::NodeIndex::new(block_idx);
                let block = &mut self.ssa_program.graph[node_idx];

                for (i, instruction) in &mut block.instructions.iter_mut().enumerate() {
                    match instruction {
                        SsaInstruction::Assign { dest, source } => {
                            if dest.is_global {
                                continue;
                            }
                            let dest_str = dest.to_string();
                            match source {
                                SsaValue::Literal(literal) => {
                                    constant_table
                                        .insert(dest_str, SsaValue::Literal(literal.clone()));
                                }
                                SsaValue::Variable(variable) => {
                                    let var_str = variable.to_string();
                                    if let Some(literal) = constant_table.get(&var_str).cloned() {
                                        constant_table.insert(dest_str, literal.clone());
                                        *instruction = SsaInstruction::Assign {
                                            dest: dest.clone(),
                                            source: literal,
                                        };
                                    }
                                }
                            }
                        }
                        SsaInstruction::BinaryOp {
                            dest,
                            left,
                            right,
                            op,
                        } => {
                            if dest.is_global {
                                continue;
                            }
                            let dest_str = dest.to_string();
                            // Get literal values for left and right if they exist
                            let left_literal = match left {
                                SsaValue::Literal(lit) => Some(lit.clone()),
                                SsaValue::Variable(var) => {
                                    let var_str = var.to_string();
                                    if let Some(SsaValue::Literal(lit)) =
                                        constant_table.get(&var_str)
                                    {
                                        Some(lit.clone())
                                    } else {
                                        None
                                    }
                                }
                            };

                            let right_literal = match right {
                                SsaValue::Literal(lit) => Some(lit.clone()),
                                SsaValue::Variable(var) => {
                                    let var_str = var.to_string();
                                    if let Some(SsaValue::Literal(lit)) =
                                        constant_table.get(&var_str)
                                    {
                                        Some(lit.clone())
                                    } else {
                                        None
                                    }
                                }
                            };

                            // If both operands are literals, evaluate the expression
                            if let (Some(left_lit), Some(right_lit)) = (left_literal, right_literal)
                            {
                                // Evaluate binary operations at compile time when both operands are constants
                                if let Some(result) =
                                    Self::evaluate_binary_op(op, &left_lit, &right_lit)
                                {
                                    constant_table
                                        .insert(dest_str, SsaValue::Literal(result.clone()));
                                    *instruction = SsaInstruction::Assign {
                                        dest: dest.clone(),
                                        source: SsaValue::Literal(result),
                                    };
                                    changed = true;
                                }
                            }
                        }
                        _ => {}
                    }
                }
                /*
                if let Some(jump_variable) = &block.conditional {
                    let jump_variable_str = jump_variable.to_string();
                    if let Some(SsaValue::Literal(literal)) = constant_table.get(&jump_variable_str) {
                        if let CfgLiteral::Bool(b) = literal {
                            // remove the branch condition
                            block.conditional = None;
                            let mut edges_to_remove = Vec::new();
                            let mut edges_to_add = Vec::new();

                            // Collect the outgoing edges
                            let outgoing_edges: Vec<_> = self.ssa_program.graph.edges_directed(node_idx, petgraph::Direction::Outgoing).collect();

                            // Determine which edges to remove and which to add
                            for edge in &outgoing_edges {
                                if let CfgEdgeType::False = edge.weight() {
                                    if *b {
                                        // Mark the edge for removal
                                        edges_to_remove.push(edge.id());
                                    } else {
                                        // Mark the edge for removal and add unconditional
                                        edges_to_remove.push(edge.id());
                                        edges_to_add.push((node_idx, edge.target(), CfgEdgeType::Unconditional));
                                    }
                                } else {
                                    if *b {
                                        // Mark the edge for removal and add unconditional
                                        edges_to_remove.push(edge.id());
                                        edges_to_add.push((node_idx, edge.target(), CfgEdgeType::Unconditional));
                                    } else {
                                        // Mark the edge for removal
                                        edges_to_remove.push(edge.id());
                                    }
                                }
                            }

                            // Apply all the edge removals
                            for edge_id in edges_to_remove {
                                self.ssa_program.graph.remove_edge(edge_id);
                            }

                            // Apply all the edge additions
                            for (source, target, edge_type) in edges_to_add {
                                self.ssa_program.graph.add_edge(source, target, edge_type);
                            }
                        }
                    }
                }
                */
                i += 1;
            }
        }
    }

    pub fn evaluate_binary_op(
        op: &IrBinaryOperator,
        left: &CfgLiteral,
        right: &CfgLiteral,
    ) -> Option<CfgLiteral> {
        match op {
            IrBinaryOperator::Arithmetic(arith_op) => match arith_op {
                IrArithmeticOp::Add => match (left, right) {
                    (CfgLiteral::Int(l), CfgLiteral::Int(r)) => Some(CfgLiteral::Int(l + r)),
                    (CfgLiteral::Long(l), CfgLiteral::Long(r)) => Some(CfgLiteral::Long(l + r)),
                    _ => None,
                },
                IrArithmeticOp::Subtract => match (left, right) {
                    (CfgLiteral::Int(l), CfgLiteral::Int(r)) => Some(CfgLiteral::Int(l - r)),
                    (CfgLiteral::Long(l), CfgLiteral::Long(r)) => Some(CfgLiteral::Long(l - r)),
                    _ => None,
                },
                IrArithmeticOp::Multiply => match (left, right) {
                    (CfgLiteral::Int(l), CfgLiteral::Int(r)) => Some(CfgLiteral::Int(l * r)),
                    (CfgLiteral::Long(l), CfgLiteral::Long(r)) => Some(CfgLiteral::Long(l * r)),
                    _ => None,
                },
                IrArithmeticOp::Divide => match (left, right) {
                    (CfgLiteral::Int(l), CfgLiteral::Int(r)) => {
                        if *r == 0 {
                            None
                        } else {
                            Some(CfgLiteral::Int(l / r))
                        }
                    }
                    (CfgLiteral::Long(l), CfgLiteral::Long(r)) => {
                        if *r == 0 {
                            None
                        } else {
                            Some(CfgLiteral::Long(l / r))
                        }
                    }
                    _ => None,
                },
                IrArithmeticOp::Modulo => match (left, right) {
                    (CfgLiteral::Int(l), CfgLiteral::Int(r)) => {
                        if *r == 0 {
                            None
                        } else {
                            Some(CfgLiteral::Int(l % r))
                        }
                    }
                    (CfgLiteral::Long(l), CfgLiteral::Long(r)) => {
                        if *r == 0 {
                            None
                        } else {
                            Some(CfgLiteral::Long(l % r))
                        }
                    }
                    _ => None,
                },
            },
            IrBinaryOperator::Comparison(comp_op) => match comp_op {
                IrComparisonOp::LessThan => match (left, right) {
                    (CfgLiteral::Int(l), CfgLiteral::Int(r)) => Some(CfgLiteral::Bool(l < r)),
                    (CfgLiteral::Long(l), CfgLiteral::Long(r)) => Some(CfgLiteral::Bool(l < r)),
                    _ => None,
                },
                IrComparisonOp::LessThanEqual => match (left, right) {
                    (CfgLiteral::Int(l), CfgLiteral::Int(r)) => Some(CfgLiteral::Bool(l <= r)),
                    (CfgLiteral::Long(l), CfgLiteral::Long(r)) => Some(CfgLiteral::Bool(l <= r)),
                    _ => None,
                },
                IrComparisonOp::GreaterThan => match (left, right) {
                    (CfgLiteral::Int(l), CfgLiteral::Int(r)) => Some(CfgLiteral::Bool(l > r)),
                    (CfgLiteral::Long(l), CfgLiteral::Long(r)) => Some(CfgLiteral::Bool(l > r)),
                    _ => None,
                },
                IrComparisonOp::GreaterThanEqual => match (left, right) {
                    (CfgLiteral::Int(l), CfgLiteral::Int(r)) => Some(CfgLiteral::Bool(l >= r)),
                    (CfgLiteral::Long(l), CfgLiteral::Long(r)) => Some(CfgLiteral::Bool(l >= r)),
                    _ => None,
                },
                IrComparisonOp::Equal => match (left, right) {
                    (CfgLiteral::Int(l), CfgLiteral::Int(r)) => Some(CfgLiteral::Bool(l == r)),
                    (CfgLiteral::Long(l), CfgLiteral::Long(r)) => Some(CfgLiteral::Bool(l == r)),
                    (CfgLiteral::Bool(l), CfgLiteral::Bool(r)) => Some(CfgLiteral::Bool(l == r)),
                    _ => None,
                },
                IrComparisonOp::NotEqual => match (left, right) {
                    (CfgLiteral::Int(l), CfgLiteral::Int(r)) => Some(CfgLiteral::Bool(l != r)),
                    (CfgLiteral::Long(l), CfgLiteral::Long(r)) => Some(CfgLiteral::Bool(l != r)),
                    (CfgLiteral::Bool(l), CfgLiteral::Bool(r)) => Some(CfgLiteral::Bool(l != r)),
                    _ => None,
                },
            },
            IrBinaryOperator::Logical(logic_op) => match logic_op {
                IrLogicalOp::And => match (left, right) {
                    (CfgLiteral::Bool(l), CfgLiteral::Bool(r)) => Some(CfgLiteral::Bool(*l && *r)),
                    _ => None,
                },
                IrLogicalOp::Or => match (left, right) {
                    (CfgLiteral::Bool(l), CfgLiteral::Bool(r)) => Some(CfgLiteral::Bool(*l || *r)),
                    _ => None,
                },
            },
        }
    }

    // NEED TO FIX FOR GLOBALS
    pub fn run_global_copy_propagation(&mut self) {
        // println!("inside global copy propagation");
        // slightly suspicious about the order it will process stuff in...
        // Initialize a worklist with all blocks in the program
        let mut worklist: Vec<usize> = (0..self.ssa_program.graph.node_count()).collect();
        let mut variable_origin: HashMap<String, SsaVariable> = HashMap::new();
        let mut changed = true;

        // Continue processing until no more changes are made
        while changed {
            changed = false;
            // println!("worklist: {:?}", worklist);
            // println!("variable_origin: {:?}", variable_origin);

            // Process each block in the worklist
            let mut i = 0;
            while i < worklist.len() {
                let block_idx = worklist[i];
                let node_idx = petgraph::graph::NodeIndex::new(block_idx);
                let block = &mut self.ssa_program.graph[node_idx];
                let mut block_changed = false;

                // Process each instruction in the block
                for instruction in &mut block.instructions {
                    match instruction {
                        SsaInstruction::Assign { dest, source } => {
                            if dest.is_global {
                                continue;
                            }
                            // Handle direct variable-to-variable copy
                            if let SsaValue::Variable(src_var) = source {
                                if src_var.is_global {
                                    continue;
                                }
                                let src_var_str = src_var.to_string();
                                let dest_str = dest.to_string();

                                // If the source variable has a known origin, use that
                                if let Some(origin) = variable_origin.get(&src_var_str) {
                                    if variable_origin.get(&dest_str) != Some(origin) {
                                        variable_origin.insert(dest_str, origin.clone());
                                        block_changed = true;
                                    }
                                } else {
                                    // Otherwise, the source becomes the origin
                                    if variable_origin.get(&dest_str) != Some(src_var) {
                                        variable_origin.insert(dest_str, src_var.clone());
                                        block_changed = true;
                                    }
                                }
                            }
                        }
                        SsaInstruction::Phi { dest, sources } => {
                            // Handle phi nodes
                            // Check if all source variables have the same origin
                            let mut common_origin: Option<SsaVariable> = None;
                            let mut all_same_origin = true;

                            for (_, var) in sources {
                                let var_str = var.to_string();
                                if let Some(origin) = variable_origin.get(&var_str) {
                                    if let Some(ref current_common_origin) = common_origin {
                                        if origin != current_common_origin {
                                            all_same_origin = false;
                                            break;
                                        }
                                    } else {
                                        common_origin = Some(origin.clone());
                                    }
                                } else {
                                    // If any source doesn't have an origin, we can't determine a common origin
                                    all_same_origin = false;
                                    break;
                                }
                            }

                            let dest_str = dest.to_string();
                            // If all sources have the same origin, propagate that origin to the destination
                            if all_same_origin && common_origin.is_some() {
                                let origin = common_origin.unwrap();
                                if origin.is_global {
                                    continue;
                                }
                                if variable_origin.get(&dest_str) != Some(&origin) {
                                    variable_origin.insert(dest_str, origin);
                                    block_changed = true;
                                }
                            }
                        }
                        // Add more instruction handling as needed
                        _ => {}
                    }
                }

                // If this block changed, add its successors to the worklist
                if block_changed {
                    changed = true;

                    // Add successors to the worklist if they're not already there
                    for successor in self.ssa_program.graph.neighbors(node_idx) {
                        let succ_idx = successor.index();
                        if !worklist.contains(&succ_idx) {
                            worklist.push(succ_idx);
                        }
                    }
                }

                // Move to the next block in the worklist
                i += 1;
            }
        }

        // println!("variable_origin: {:?}", variable_origin);

        // Apply variable origin substitutions to all instructions
        for block in self.ssa_program.graph.node_weights_mut() {
            let mut new_instructions = Vec::new();
            for instruction in &mut block.instructions {
                match instruction {
                    SsaInstruction::Assign { dest, source } => {
                        let dest_str = dest.to_string();
                        if let Some(origin) = variable_origin.get(&dest_str) {
                            if origin.to_string() != dest_str {
                                // remove this instruction
                                continue;
                            }
                        }
                        new_instructions.push(instruction.clone());
                    }
                    SsaInstruction::ArrayRead { dest, arr, index } => {
                        if let SsaValue::Variable(var) = index {
                            let var_str = var.to_string();
                            if let Some(origin) = variable_origin.get(&var_str) {
                                new_instructions.push(SsaInstruction::ArrayRead {
                                    dest: dest.clone(),
                                    arr: arr.clone(),
                                    index: SsaValue::Variable(origin.clone()),
                                });
                            } else {
                                new_instructions.push(instruction.clone());
                            }
                        } else {
                            new_instructions.push(instruction.clone());
                        }
                    }
                    SsaInstruction::ArrayWrite { arr, index, value } => {
                        let new_index = if let SsaValue::Variable(var) = index {
                            let var_str = var.to_string();
                            if let Some(origin) = variable_origin.get(&var_str) {
                                SsaValue::Variable(origin.clone())
                            } else {
                                index.clone()
                            }
                        } else {
                            index.clone()
                        };
                        let new_value = if let SsaValue::Variable(var) = value {
                            let var_str = var.to_string();
                            if let Some(origin) = variable_origin.get(&var_str) {
                                SsaValue::Variable(origin.clone())
                            } else {
                                value.clone()
                            }
                        } else {
                            value.clone()
                        };

                        new_instructions.push(SsaInstruction::ArrayWrite {
                            arr: arr.clone(),
                            index: new_index,
                            value: new_value,
                        });
                    }
                    SsaInstruction::StringAssign { dest, value } => {
                        new_instructions.push(instruction.clone());
                    }
                    SsaInstruction::VariableDef(def_var) => {
                        // SUS CODE?
                        if let Some(origin) = variable_origin.get(&def_var.to_string()) {
                            if origin.to_string() != def_var.to_string() {
                                // remove this instruction
                                continue;
                            }
                        }
                        new_instructions.push(instruction.clone());
                    }
                    SsaInstruction::ArrayDef { arr, size } => {
                        new_instructions.push(instruction.clone());
                    }
                    SsaInstruction::ArgumentDef { var, arg_index } => {
                        new_instructions.push(instruction.clone());
                    }
                    SsaInstruction::BinaryOp {
                        op,
                        dest,
                        left,
                        right,
                    } => {
                        // Replace left if it has an origin
                        let new_left = if let SsaValue::Variable(var1) = left {
                            let var1_str = var1.to_string();
                            if let Some(origin) = variable_origin.get(&var1_str) {
                                SsaValue::Variable(origin.clone())
                            } else {
                                left.clone()
                            }
                        } else {
                            left.clone()
                        };

                        // Replace right if it has an origin
                        let new_right = if let SsaValue::Variable(var2) = right {
                            let var2_str = var2.to_string();
                            if let Some(origin) = variable_origin.get(&var2_str) {
                                SsaValue::Variable(origin.clone())
                            } else {
                                right.clone()
                            }
                        } else {
                            right.clone()
                        };

                        new_instructions.push(SsaInstruction::BinaryOp {
                            op: op.clone(),
                            dest: dest.clone(),
                            left: new_left,
                            right: new_right,
                        });
                    }
                    SsaInstruction::Cast { dest, source } => {
                        if let SsaValue::Variable(var) = source {
                            let var_str = var.to_string();
                            if let Some(origin) = variable_origin.get(&var_str) {
                                new_instructions.push(SsaInstruction::Cast {
                                    dest: dest.clone(),
                                    source: SsaValue::Variable(origin.clone()),
                                });
                                continue;
                            }
                        }
                        new_instructions.push(instruction.clone());
                    }
                    SsaInstruction::MethodCall {
                        dest,
                        method_name,
                        args,
                    } => {
                        let new_args = args
                            .iter()
                            .map(|arg| {
                                if let SsaValue::Variable(var) = arg {
                                    let var_str = var.to_string();
                                    if let Some(origin) = variable_origin.get(&var_str) {
                                        SsaValue::Variable(origin.clone())
                                    } else {
                                        arg.clone()
                                    }
                                } else {
                                    arg.clone()
                                }
                            })
                            .collect();

                        new_instructions.push(SsaInstruction::MethodCall {
                            dest: dest.clone(),
                            method_name: method_name.clone(),
                            args: new_args,
                        });
                    }
                    SsaInstruction::Return(val) => {
                        if let Some(ret_value) = val {
                            if let SsaValue::Variable(var) = ret_value {
                                let var_str = var.to_string();
                                if let Some(origin) = variable_origin.get(&var_str) {
                                    new_instructions.push(SsaInstruction::Return(Some(
                                        SsaValue::Variable(origin.clone()),
                                    )));
                                    continue;
                                }
                            }
                        }
                        new_instructions.push(instruction.clone());
                    }
                    SsaInstruction::Phi { dest, sources } => {
                        let new_sources = sources
                            .iter()
                            .map(|(index, var)| {
                                let var_str = var.to_string();
                                if let Some(origin) = variable_origin.get(&var_str) {
                                    (index.clone(), origin.clone())
                                } else {
                                    (index.clone(), var.clone())
                                }
                            })
                            .collect();
                        new_instructions.push(SsaInstruction::Phi {
                            dest: dest.clone(),
                            sources: new_sources,
                        });
                    }
                    SsaInstruction::ControlDroppedError(_) => {
                        new_instructions.push(instruction.clone());
                    }
                }
            }
            block.instructions = new_instructions;
            if let Some((conditional, op)) = block.conditional.as_ref() {
                let conditional_str = conditional.to_string();
                if let Some(origin) = variable_origin.get(&conditional_str) {
                    block.conditional = Some((origin.clone(), op.clone()));
                }
            }
        }
    }
    
    pub fn run_dead_code_elimination(&mut self) {
        let mut live_set: HashSet<(usize, usize)> = HashSet::new(); // (block_idx, instruction_idx)
        let mut worklist: Vec<SsaValue> = Vec::new();

        // Phase 1: Mark - Seed the worklist with instructions that must execute
        for (block_idx, block) in self.ssa_program.graph.node_weights().enumerate() {
            for (inst_idx, inst) in block.instructions.iter().enumerate() {
                if self.has_side_effect(inst) || self.is_control_output(inst) {
                    self.mark_live((block_idx, inst_idx), &mut live_set, &mut worklist);
                }
            }
            // Add block conditionals to the worklist
            if let Some((conditional, op)) = &block.conditional {
                worklist.push(SsaValue::Variable(conditional.clone()));
            }
        }

        // Propagate liveness backward over data-flow
        let mut used_variables: HashSet<SsaVariable> = HashSet::new();
        while !worklist.is_empty() {
            let val = worklist.pop().unwrap(); // an SSA value
            if let SsaValue::Variable(var) = val {
                used_variables.insert(var.clone());
                // Find the defining instruction for this variable
                let def_location = self.find_definition(&var);
                // Print the variable and its definition location for debugging
                // println!("Variable: {}, Definition location: {:?}", var, def_location);

                if let Some((def_block_idx, def_inst_idx)) = def_location {
                    // println!("def_block_idx: {}, def_inst_idx: {}", def_block_idx, def_inst_idx);
                    if !live_set.contains(&(def_block_idx, def_inst_idx)) {
                        // Mark the definition location as live
                        // println!("Marking definition at block {}, instruction {} as live", def_block_idx, def_inst_idx);
                        // First time we reach it
                        self.mark_live((def_block_idx, def_inst_idx), &mut live_set, &mut worklist);
                    }
                }
            }
        }

        // Phase 2: Sweep - Remove dead instructions
        let mut new_program = self.ssa_program.clone();

        for (block_idx, block) in new_program.graph.node_weights_mut().enumerate() {
            let mut live_instructions = Vec::new();

            for (inst_idx, inst) in block.instructions.iter().enumerate() {
                if live_set.contains(&(block_idx, inst_idx)) || !self.is_removable(inst, &used_variables) {
                    live_instructions.push(inst.clone());
                }
            }

            block.instructions = live_instructions;
        }

        self.ssa_program = new_program;
    }

    pub fn run_common_subexpression_elimination(&mut self) {
        let mut visited: HashSet<usize> = HashSet::new();
        let mut worklist: Vec<usize> = Vec::new();

        // Compute dominators first
        // Compute dominators using petgraph's built-in functionality
        let dominators = {
            let graph = &self.ssa_program.graph;
            let start_nodes = vec![
                petgraph::graph::NodeIndex::new(self.ssa_program.globals_entry),
                petgraph::graph::NodeIndex::new(self.ssa_program.main_entry),
            ];

            // Use petgraph's dominators algorithm
            let dom = petgraph::algo::dominators::simple_fast(&*graph, start_nodes[1]);

            // Convert to our expected format: HashMap<usize, HashSet<usize>>
            let mut dom_map: HashMap<usize, HashSet<usize>> = HashMap::new();

            for node_idx in graph.node_indices() {
                let idx = node_idx.index();
                let mut dominators = HashSet::new();

                // Add all dominators for this node
                let mut current = Some(node_idx);
                while let Some(dom_node) = current {
                    dominators.insert(dom_node.index());
                    current = dom.immediate_dominator(dom_node);
                }

                dom_map.insert(idx, dominators);
            }

            dom_map
        };

        let mut expression_table: HashMap<String, (SsaVariable, usize)> = HashMap::new(); // stringified expression -> (variable, block_idx)
                                                                                          // Initialize worklist with the entry points
        worklist.push(self.ssa_program.globals_entry);
        worklist.push(self.ssa_program.main_entry);

        // Add all method entry points to the worklist
        for &entry_idx in self.ssa_program.method_entries.values() {
            worklist.push(entry_idx);
        }

        // Process blocks in dominator tree order
        while let Some(block_idx) = worklist.pop() {
            if visited.contains(&block_idx) {
                continue;
            }

            visited.insert(block_idx);

            let node_idx = petgraph::graph::NodeIndex::new(block_idx);
            let block = &mut self.ssa_program.graph[node_idx];
            let instructions = block.instructions.clone();

            let mut new_instructions = Vec::new();
            for (i, inst) in instructions.iter().enumerate() {
                if let SsaInstruction::BinaryOp {
                    dest,
                    op,
                    left,
                    right,
                    ..
                } = inst
                {
                    if dest.is_global {
                        new_instructions.push(inst.clone());
                        continue;
                    }
                    // Skip if left operand is a global variable
                    if let SsaValue::Variable(left_var) = left {
                        if left_var.is_global {
                            new_instructions.push(inst.clone());
                            continue;
                        }
                    }

                    // Skip if right operand is a global variable
                    if let SsaValue::Variable(right_var) = right {
                        if right_var.is_global {
                            new_instructions.push(inst.clone());
                            continue;
                        }
                    }
                    let expr_str = Self::binary_expression_to_string(&inst);
                    if let Some((existing_expr, def_block_idx)) = expression_table.get(&expr_str) {
                        // Only replace if the definition dominates the current use
                        if dominators[&block_idx].contains(def_block_idx) {
                            // can replace dest = expr with dest = existing_expr
                            new_instructions.push(SsaInstruction::Assign {
                                dest: dest.clone(),
                                source: SsaValue::Variable(existing_expr.clone()),
                            });
                            continue;
                        }
                    }
                    // Add this expression to the table
                    new_instructions.push(inst.clone());
                    expression_table.insert(expr_str, (dest.clone(), block_idx));
                } else {
                    new_instructions.push(inst.clone());
                }
            }

            block.instructions = new_instructions;
            // Add successors to the worklist
            for successor in self.ssa_program.graph.neighbors(node_idx) {
                let succ_idx = successor.index();
                if !visited.contains(&succ_idx) {
                    worklist.push(succ_idx);
                }
            }
        }

        // Get all nodes from the program graph
    }

    pub fn binary_expression_to_string(inst: &SsaInstruction) -> String {
        match inst {
            SsaInstruction::BinaryOp {
                op, left, right, ..
            } => {
                // Check if the operation is commutative (addition and multiplication are commutative)
                let is_commutative = match op {
                    IrBinaryOperator::Arithmetic(IrArithmeticOp::Add)
                    | IrBinaryOperator::Arithmetic(IrArithmeticOp::Multiply)
                    | IrBinaryOperator::Comparison(IrComparisonOp::Equal)
                    | IrBinaryOperator::Comparison(IrComparisonOp::NotEqual)
                    | IrBinaryOperator::Logical(IrLogicalOp::And)
                    | IrBinaryOperator::Logical(IrLogicalOp::Or) => true,
                    IrBinaryOperator::Arithmetic(IrArithmeticOp::Subtract)
                    | IrBinaryOperator::Arithmetic(IrArithmeticOp::Divide)
                    | IrBinaryOperator::Arithmetic(IrArithmeticOp::Modulo)
                    | IrBinaryOperator::Comparison(IrComparisonOp::LessThan)
                    | IrBinaryOperator::Comparison(IrComparisonOp::GreaterThan)
                    | IrBinaryOperator::Comparison(IrComparisonOp::LessThanEqual)
                    | IrBinaryOperator::Comparison(IrComparisonOp::GreaterThanEqual) => false,
                };
                if is_commutative {
                    // weak order cannonicalization
                    if left.to_string() < right.to_string() {
                        format!("({} {} {})", left.to_string(), op, right.to_string())
                    } else {
                        format!("({} {} {})", right.to_string(), op, left.to_string())
                    }
                } else {
                    format!("({} {} {})", left.to_string(), op, right.to_string())
                }
            }
            _ => panic!("binary_expression_to_string called with non-BinaryOp instruction"),
        }
    }

    fn has_side_effect(&self, inst: &SsaInstruction) -> bool {
        match inst {
            SsaInstruction::ArrayWrite { .. } => true,
            SsaInstruction::MethodCall { .. } => true,
            SsaInstruction::Return(_) => true,
            SsaInstruction::ControlDroppedError(_) => true,
            SsaInstruction::Assign { dest, .. } => {
                if dest.is_global {
                    true
                } else {
                    false
                }
            }
            SsaInstruction::StringAssign { dest, .. } => {
                if dest.is_global {
                    true
                } else {
                    false
                }
            }
            SsaInstruction::ArrayRead { dest, .. } => {
                if dest.is_global {
                    true
                } else {
                    false
                }
            }
            SsaInstruction::VariableDef(var) => {
                if var.is_global {
                    true
                } else {
                    false
                }
            }
            SsaInstruction::ArrayDef { arr, .. } => {
                if arr.is_global {
                    true
                } else {
                    false
                }
            }
            SsaInstruction::ArgumentDef { var, .. } => {
                if var.is_global {
                    true
                } else {
                    false
                }
            }
            SsaInstruction::Phi { dest, .. } => {
                if dest.is_global {
                    true
                } else {
                    false
                }
            }
            SsaInstruction::BinaryOp { dest, .. } => {
                if dest.is_global {
                    true
                } else {
                    false
                }
            }
            SsaInstruction::Cast { dest, .. } => {
                if dest.is_global {
                    true
                } else {
                    false
                }
            }
            _ => false,
        }
    }

    fn is_control_output(&self, inst: &SsaInstruction) -> bool {
        match inst {
            SsaInstruction::Return(_) => true,
            SsaInstruction::ControlDroppedError(_) => true,
            _ => false,
        }
    }

    fn is_removable(&self, inst: &SsaInstruction, used_variables: &HashSet<SsaVariable>) -> bool {
        match inst {
            // These definitions should not be removed even if they're not used
            SsaInstruction::VariableDef(var) => !used_variables.contains(var),
            SsaInstruction::ArrayDef { .. } => false,
            SsaInstruction::ArgumentDef { .. } => false,
            // Everything else can be removed if not used
            _ => true,
        }
    }

    fn mark_live(
        &self,
        inst_loc: (usize, usize),
        live_set: &mut HashSet<(usize, usize)>,
        worklist: &mut Vec<SsaValue>,
    ) {
        live_set.insert(inst_loc);

        let (block_idx, inst_idx) = inst_loc;
        let node_idx = petgraph::graph::NodeIndex::new(block_idx);
        if let Some(block) = self.ssa_program.graph.node_weight(node_idx) {
            if let Some(inst) = block.instructions.get(inst_idx) {
                // Add all operands to the worklist
                // println!("mark_live: {:?}", inst);
                match inst {
                    SsaInstruction::Assign { source, .. } => {
                        worklist.push(source.clone());
                    }
                    SsaInstruction::ArrayRead { arr, index, .. } => {
                        worklist.push(SsaValue::Variable(arr.clone()));
                        worklist.push(index.clone());
                    }
                    SsaInstruction::ArrayWrite { arr, index, value } => {
                        worklist.push(SsaValue::Variable(arr.clone()));
                        worklist.push(index.clone());
                        worklist.push(value.clone());
                    }
                    SsaInstruction::BinaryOp { left, right, .. } => {
                        worklist.push(left.clone());
                        worklist.push(right.clone());
                    }
                    SsaInstruction::Cast { source, .. } => {
                        worklist.push(source.clone());
                    }
                    SsaInstruction::MethodCall { args, .. } => {
                        for arg in args {
                            worklist.push(arg.clone());
                        }
                    }
                    SsaInstruction::Return(Some(val)) => {
                        worklist.push(val.clone());
                    }
                    SsaInstruction::Phi { sources, .. } => {
                        for (_, var) in sources {
                            worklist.push(SsaValue::Variable(var.clone()));
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    fn find_definition(&self, var: &SsaVariable) -> Option<(usize, usize)> {
        for (block_idx, block) in self.ssa_program.graph.node_weights().enumerate() {
            for (inst_idx, inst) in block.instructions.iter().enumerate() {
                match inst {
                    SsaInstruction::Assign { dest, .. }
                    | SsaInstruction::ArrayRead { dest, .. }
                    | SsaInstruction::BinaryOp { dest, .. }
                    | SsaInstruction::Cast { dest, .. }
                    | SsaInstruction::Phi { dest, .. }
                    | SsaInstruction::StringAssign { dest, .. } => {
                        if dest.id == var.id
                            && dest.sequence_number == var.sequence_number
                            && dest.origin == var.origin
                        {
                            return Some((block_idx, inst_idx));
                        }
                    }
                    /*
                    SsaInstruction::VariableDef(def_var) |
                    SsaInstruction::ArgumentDef { var: def_var, .. } => {
                        if def_var.id == var.id &&
                           def_var.sequence_number == var.sequence_number &&
                           def_var.origin == var.origin {
                            return Some((block_idx, inst_idx));
                        }
                    },
                    SsaInstruction::ArrayDef { arr, .. } => {
                        if arr.id == var.id &&
                           arr.sequence_number == var.sequence_number &&
                           arr.origin == var.origin {
                            return Some((block_idx, inst_idx));
                        }
                    },
                    */
                    SsaInstruction::MethodCall {
                        dest: Some(dest), ..
                    } => {
                        if dest.id == var.id
                            && dest.sequence_number == var.sequence_number
                            && dest.origin == var.origin
                        {
                            return Some((block_idx, inst_idx));
                        }
                    }
                    _ => {}
                }
            }
        }
        None
    }
}
