use std::collections::{HashMap, HashSet, VecDeque};

use petgraph::graph::{DiGraph, NodeIndex};

use crate::{
    cfg::{
        builder::CfgBuilder,
        types::{
            CfgIrAllocArray, CfgIrAllocVariable, CfgIrAllocateArgument, CfgIrArrayRead,
            CfgIrArrayWrite, CfgIrAssign, CfgIrBinaryOp, CfgIrCast, CfgIrControlDroppedError,
            CfgIrInstruction, CfgIrLiteral, CfgIrMethodCall, CfgIrReturn, CfgIrStringAssign,
            CfgIrValue, CfgIrVarOrigin, CfgIrVariable,
        },
    },
    ir::types::{IrBinaryOperator, IrComparisonOp, IrValue, IrVarType},
};

use super::types::{
    CfgBasicBlock, CfgEdgeType, CfgInstruction, CfgLiteral, CfgValue, CfgVarOrigin, CfgVarType,
    CfgVariable, ControlFlowGraph,
};

impl IrVarType {
    fn to_cfg_type(&self) -> CfgVarType {
        match self {
            IrVarType::Int => CfgVarType::Int,
            IrVarType::Long => CfgVarType::Long,
            IrVarType::Bool => CfgVarType::Bool,
            IrVarType::None => panic!("Cannot convert None IR type to a valid CFG type"),
        }
    }
}

impl CfgIrVarOrigin {
    fn convert(&self) -> CfgVarOrigin {
        match self {
            CfgIrVarOrigin::Canonical(string) => CfgVarOrigin::Canonical(string.clone()),
            CfgIrVarOrigin::Temp => CfgVarOrigin::Temp,
            CfgIrVarOrigin::String => CfgVarOrigin::String,
        }
    }
}

// TODO: need to adjust how CfgIr is constructed in order to propagate information forward
impl CfgIrVariable {
    fn convert(&self) -> CfgVariable {
        CfgVariable {
            origin: self.origin.convert(),
            id: self.id,
            var_type: if matches!(self.var_type, IrVarType::None) {
                CfgVarType::String
            } else {
                self.var_type.to_cfg_type()
            },
            is_global: self.is_global,
        }
    }
}

impl CfgIrLiteral {
    fn convert(&self) -> CfgLiteral {
        match self.value.clone() {
            IrValue::Int(val) => CfgLiteral::Int(val),
            IrValue::Long(val) => CfgLiteral::Long(val),
            IrValue::Bool(val) => CfgLiteral::Bool(val),
            IrValue::String(val) => CfgLiteral::String(val),
        }
    }
}

impl CfgIrValue {
    fn convert(&self) -> CfgValue {
        match self {
            CfgIrValue::Variable(cfg_ir_variable) => CfgValue::Variable(cfg_ir_variable.convert()),
            CfgIrValue::Literal(cfg_ir_literal) => CfgValue::Literal(cfg_ir_literal.convert()),
        }
    }
}

impl CfgIrAssign {
    fn convert(&self) -> CfgInstruction {
        CfgInstruction::Assign {
            dest: self.dest.convert(),
            source: self.source.convert(),
        }
    }
}

impl CfgIrArrayRead {
    fn convert(&self) -> CfgInstruction {
        CfgInstruction::ArrayRead {
            dest: self.dest.convert(),
            // TODO: somehow convert array name to more info??
            arr: self.array.convert(),
            index: self.index.convert(),
        }
    }
}

impl CfgIrArrayWrite {
    fn convert(&self) -> CfgInstruction {
        CfgInstruction::ArrayWrite {
            arr: self.array.convert(),
            index: self.index.convert(),
            value: self.value.convert(),
        }
    }
}

impl CfgIrStringAssign {
    fn convert(&self) -> CfgInstruction {
        CfgInstruction::StringAssign {
            dest: self.dest.convert(),
            value: self.value.clone(),
        }
    }
}

impl CfgIrAllocVariable {
    fn convert(&self) -> CfgInstruction {
        CfgInstruction::VariableDef(self.variable.convert())
    }
}

impl CfgIrAllocArray {
    fn convert(&self) -> CfgInstruction {
        CfgInstruction::ArrayDef {
            arr: self.array.convert(),
            size: self.size,
        }
    }
}

impl CfgIrBinaryOp {
    fn convert(&self) -> CfgInstruction {
        CfgInstruction::BinaryOp {
            dest: self.dest.convert(),
            op: self.op.clone(),
            left: self.left.convert(),
            right: self.right.convert(),
        }
    }
}

impl CfgIrCast {
    fn convert(&self) -> CfgInstruction {
        CfgInstruction::Cast {
            dest: self.dest.convert(),
            source: self.source.convert(),
        }
    }
}

// CfgIrImport should not be converted to anything, those instructions are dropped

impl CfgIrMethodCall {
    fn convert(&self) -> CfgInstruction {
        CfgInstruction::MethodCall {
            dest: self.dest.clone().map(|dest| dest.convert()),
            method_name: self.name.clone(),
            args: self.args.iter().map(|val| val.convert()).collect(),
        }
    }
}

impl CfgIrReturn {
    fn convert(&self) -> CfgInstruction {
        CfgInstruction::Return(self.value.clone().map(|val| val.convert()))
    }
}

// handle these separately, at the block level
// impl CfgIrJump {

// }
// CfgIrJumpConditional

impl CfgIrAllocateArgument {
    fn convert(&self) -> CfgInstruction {
        CfgInstruction::ArgumentDef {
            var: self.dest.convert(),
            arg_index: self.arg_index,
        }
    }
}

impl CfgIrControlDroppedError {
    fn convert(&self) -> CfgInstruction {
        CfgInstruction::ControlDroppedError(self.method_name.clone())
    }
}

// TODO: delete this please
// impl CfgVariable {
//     fn dummy() -> Self {
//         CfgVariable {
//             var_type: CfgVarType::Int,
//             id: 0,
//             origin: CfgVarOrigin::String,
//         }
//     }
// }

// Don't need explicit exit instruction

impl CfgBuilder {
    pub fn to_petgraph(&self) -> ControlFlowGraph {
        let mut graph = DiGraph::<CfgBasicBlock, CfgEdgeType>::new();
        // Maps block index in CfgBuilder to node index in DiGraph object
        let mut node_index_mapping = HashMap::new();

        let mut method_entries = HashMap::new();
        let mut main_entry = 0;
        let mut globals_entry = 0;
        // map from starting block index to ending block index and the edge type required
        let mut pending_edges = HashMap::<(usize, usize), CfgEdgeType>::new();

        // Iterate over all the blocks first, and create them.
        // *then* we create all the edges.

        // Block 0 is the exit block, and block 1 is the global entry point.
        for (idx, block) in self.processed_blocks.iter().clone() {
            // Make a CfgBasicBlock using this block!
            let mut instructions = Vec::new();

            // If Block 0, exit block: simply a target for other stuff
            if *idx == 0 {
                // Check that it contains no instructions except for a single Exit instruction
                assert_eq!(block.args.len(), 0);
                assert_eq!(block.variable_allocations.len(), 0);
                assert_eq!(block.instructions.len(), 1);
                assert!(matches!(block.instructions[0], CfgIrInstruction::Exit));
                let cfg_block = CfgBasicBlock {
                    method_name: Some(block.method_name.clone()),
                    is_method_entry_block: false,
                    instructions,
                    conditional: None,
                    loop_depth: block.loop_depth,
                    loop_header: block.loop_header,
                };
                let node_index = graph.add_node(cfg_block);
                node_index_mapping.insert(block.block_index, node_index);
                continue;
            }

            // If Block 1, global entry point: must have only allocations in it
            if *idx == 1 {
                assert_eq!(block.args.len(), 0);
                // Global block should only have allocations, string assignments, and a single jump instruction
                let mut num_jump = 0;
                let mut last_jump = false;
                for inst in block.instructions.clone() {
                    assert!(matches!(
                        inst,
                        CfgIrInstruction::AllocArray(_)
                            | CfgIrInstruction::AllocVariable(_)
                            | CfgIrInstruction::StringAssign(_)
                            | CfgIrInstruction::Jump(_)
                    ));
                    if matches!(inst, CfgIrInstruction::Jump(_)) {
                        num_jump += 1;
                        last_jump = true;
                    } else {
                        last_jump = false;
                    }
                }
                assert!(num_jump == 1);
                assert!(last_jump);
                // Get all variable definitions first
                for inst in block.instructions.clone() {
                    instructions.push(match inst {
                        CfgIrInstruction::AllocVariable(alloc_var) => alloc_var.convert(),
                        CfgIrInstruction::AllocArray(alloc_arr) => alloc_arr.convert(),
                        _ => continue,
                    });
                }
                // Then all string assignments
                for inst in block.instructions.clone() {
                    instructions.push(match inst {
                        CfgIrInstruction::StringAssign(str_assign) => str_assign.convert(),
                        _ => continue,
                    })
                }
                let cfg_block = CfgBasicBlock {
                    method_name: None,
                    is_method_entry_block: false,
                    instructions,
                    conditional: None,
                    loop_depth: block.loop_depth,
                    loop_header: block.loop_header,
                };
                let node_index = graph.add_node(cfg_block);
                node_index_mapping.insert(block.block_index, node_index);
                globals_entry = node_index.index();
                continue;
            }

            // other blocks we process normally!

            // For some reason, we end up with these empty blocks originating from the globals block?
            // So if method name is empty string, and this is not the entry point, we ignore it.
            if block.method_name.is_empty() {
                continue;
            }
            let method_name = Some(block.method_name.clone());
            let (method_start_index, _) = self.methods.get(&block.method_name).unwrap();
            let is_method_entry_block = idx == method_start_index;

            let mut conditional: Option<(CfgVariable, Option<IrComparisonOp>)> = None;

            // allocate/define arguments
            for inst in block.args.clone() {
                instructions.push(match inst {
                    CfgIrInstruction::AllocateArgument(alloc_arg) => alloc_arg.convert(),
                    _ => {
                        panic!("Found non-argument allocation in `args` field of CfgBlockProcessed")
                    }
                });
            }

            // allocate/define variables
            for inst in block.variable_allocations.clone() {
                instructions.push(match inst {
                    CfgIrInstruction::AllocVariable(alloc_var) => alloc_var.convert(),
                    CfgIrInstruction::AllocArray(alloc_arr) => alloc_arr.convert(),
                    _ => panic!("found non-allocation instruction in `variable_allocations` field of CfgBlockProcessed"),
                });
            }

            let mut conditional_map = HashMap::new();

            // process instructions
            for inst in block.instructions.clone() {
                match inst {
                    CfgIrInstruction::Assign(cfg_ir_assign) => {
                        instructions.push(cfg_ir_assign.convert())
                    }
                    CfgIrInstruction::ArrayRead(cfg_ir_array_read) => {
                        instructions.push(cfg_ir_array_read.convert())
                    }
                    CfgIrInstruction::ArrayWrite(cfg_ir_array_write) => {
                        instructions.push(cfg_ir_array_write.convert())
                    }
                    CfgIrInstruction::StringAssign(_) => {
                        panic!("string assignments should only appear in global block")
                    }
                    CfgIrInstruction::AllocVariable(cfg_ir_alloc_variable) => {
                        instructions.push(cfg_ir_alloc_variable.convert())
                    }
                    CfgIrInstruction::AllocArray(cfg_ir_alloc_array) => {
                        instructions.push(cfg_ir_alloc_array.convert())
                    }
                    CfgIrInstruction::AllocateArgument(cfg_ir_allocate_argument) => {
                        instructions.push(cfg_ir_allocate_argument.convert())
                    }
                    CfgIrInstruction::BinaryOp(binop) => {
                        // Extract anything that could be used as the conditional branch variable
                        if let IrBinaryOperator::Comparison(op) = binop.clone().op {
                            conditional_map.insert(binop.dest.convert(), op.clone());
                        }
                        instructions.push(binop.clone().convert())
                    }
                    CfgIrInstruction::Cast(cfg_ir_cast) => instructions.push(cfg_ir_cast.convert()),
                    CfgIrInstruction::Import(_) => continue,
                    CfgIrInstruction::Call(cfg_ir_method_call) => {
                        instructions.push(cfg_ir_method_call.convert())
                    }
                    CfgIrInstruction::Return(cfg_ir_return) => {
                        instructions.push(cfg_ir_return.convert())
                    }
                    CfgIrInstruction::Jump(cfg_ir_jump) => {
                        pending_edges.insert(
                            (block.block_index, cfg_ir_jump.target),
                            CfgEdgeType::Unconditional,
                        );
                    }
                    CfgIrInstruction::JumpConditional(cfg_ir_jump_conditional) => {
                        pending_edges.insert(
                            (block.block_index, cfg_ir_jump_conditional.true_target),
                            CfgEdgeType::True,
                        );
                        pending_edges.insert(
                            (block.block_index, cfg_ir_jump_conditional.false_target),
                            CfgEdgeType::False,
                        );
                        let cond_var = cfg_ir_jump_conditional.variable.convert();
                        // If this variable was set by a logical operator, mark it as such.
                        if let Some(op) = conditional_map.get(&cond_var) {
                            conditional = Some((cond_var, Some(op.clone())));
                        } else {
                            // Otherwise, we just mark it.
                            conditional = Some((cond_var, None));
                        }
                    }

                    CfgIrInstruction::ControlDroppedError(cfg_ir_control_dropped_error) => {
                        instructions.push(cfg_ir_control_dropped_error.convert())
                    }
                    CfgIrInstruction::Exit => continue,
                }
            }

            // Take the instructions and make a block from them
            let cfg_block = CfgBasicBlock {
                method_name,
                is_method_entry_block,
                instructions,
                conditional,
                loop_depth: block.loop_depth,
                loop_header: block.loop_header,
            };
            let node_index = graph.add_node(cfg_block);
            node_index_mapping.insert(block.block_index, node_index);
            continue;
        }

        // Now that all the blocks have been created, we need to draw edges between them.
        for ((start_block_index, end_block_index), edge_type) in pending_edges {
            let start_node_index = *node_index_mapping.get(&start_block_index).unwrap();
            let end_node_index = *node_index_mapping.get(&end_block_index).unwrap();
            graph.add_edge(start_node_index, end_node_index, edge_type);
        }

        for (method_name, (block_index, _)) in self.methods.clone() {
            let node_index = node_index_mapping.get(&block_index).unwrap().index();
            if method_name == "main" {
                main_entry = node_index;
                continue;
            }
            method_entries.insert(method_name, node_index);
        }

        // Connect global entrypoint to main entrypoint
        graph.add_edge(
            NodeIndex::new(globals_entry),
            NodeIndex::new(main_entry),
            CfgEdgeType::Unconditional,
        );

        ControlFlowGraph {
            graph,
            main_entry,
            globals_entry,
            method_entries,
        }
    }
}

impl CfgBasicBlock {
    // Filters the list of instructions in the basic block into 1. argument defs, 2. variable defs, 3. array defs, and 4. the rest of the instructions
    pub fn separate_allocations(
        &self,
    ) -> (
        Vec<CfgInstruction>,
        Vec<CfgInstruction>,
        Vec<CfgInstruction>,
        Vec<CfgInstruction>,
    ) {
        let mut arg_defs = Vec::new();
        let mut var_defs = Vec::new();
        let mut array_defs = Vec::new();
        let mut rest = Vec::new();

        for inst in &self.instructions {
            match inst {
                CfgInstruction::ArgumentDef { .. } => {
                    arg_defs.push(inst.clone());
                }
                CfgInstruction::VariableDef(_) => {
                    var_defs.push(inst.clone());
                }
                CfgInstruction::ArrayDef { .. } => {
                    array_defs.push(inst.clone());
                }
                _ => {
                    rest.push(inst.clone());
                }
            }
        }

        (arg_defs, var_defs, array_defs, rest)
    }
}

impl ControlFlowGraph {
    pub fn split_critical_edges(&mut self) {
        // Find all critical edges in the graph
        // Get a list of edges to split
        let edges_to_split: Vec<_> = self
            .graph
            .edge_indices()
            .filter(|&edge_idx| {
                let (source, target) = self.graph.edge_endpoints(edge_idx).unwrap();

                // Check if source has multiple successors
                let source_successors = self.graph.neighbors(source).count();
                // Check if target has multiple predecessors
                let target_predecessors = self
                    .graph
                    .neighbors_directed(target, petgraph::Direction::Incoming)
                    .count();

                source_successors > 1 && target_predecessors > 1
            })
            .collect();
        // Edge must be of type True or False, which we want to preserve. But then the destination is a new, empty basic block with an unconditional edge coming out of it.
        for edge in edges_to_split {
            let (source, target) = self.graph.edge_endpoints(edge).unwrap();
            let edge_type = self.graph.remove_edge(edge).unwrap();

            // Create new empty basic block
            let new_block = CfgBasicBlock {
                method_name: self.graph[source].method_name.clone(), // Enclosing method name should be the same
                is_method_entry_block: false,
                instructions: Vec::new(),
                conditional: None,
                loop_depth: self.graph[source].loop_depth,
                loop_header: self.graph[source].loop_header,
            };

            // Add new block and connect edges
            let new_node = self.graph.add_node(new_block);
            self.graph.add_edge(source, new_node, edge_type);
            self.graph
                .add_edge(new_node, target, CfgEdgeType::Unconditional);
        }
    }

    /*
    pub fn add_loop_info(&mut self) {
        // Add loop info to each block
        let mut loops: HashMap<NodeIndex, HashSet<NodeIndex>> = HashMap::new();
        let dominators = petgraph::algo::dominators::simple_fast(&self.graph, NodeIndex::new(self.main_entry));

        for edge in self.graph.edge_indices() {
            let (source, target) = self.graph.edge_endpoints(edge).unwrap();
            // Check if target dominates source (back edge)
            let dominated = dominators.dominators(source).map_or(false, |doms| {
                doms.collect::<Vec<_>>().contains(&target)
            });
            if dominated {
                // this is a loop header.
                let mut loop_nodes = HashSet::new();
                loop_nodes.insert(target);
                let mut queue = VecDeque::new();
                queue.push_back(source);
                while let Some(node) = queue.pop_front() {
                    if loop_nodes.contains(&node) {
                        continue;
                    }
                    loop_nodes.insert(node);
                    for parent in self.graph.neighbors_directed(node, petgraph::Direction::Incoming) {
                        queue.push_back(parent);
                    }
                }
                if loops.contains_key(&target) {
                    let existing_loop = loops.get_mut(&target).unwrap();
                    // coalesce the two loops
                    existing_loop.extend(loop_nodes);
                } else {
                    loops.insert(target, loop_nodes);
                }
            }
        }

        
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        
        // Start with the entry node
        queue.push_back((NodeIndex::new(self.main_entry), None, 0usize));
        visited.insert(NodeIndex::new(self.main_entry));
        
        while let Some((node, current_header, current_depth)) = queue.pop_front() {
            // If this is a loop header, update current header
            let mut cur_loop_depth = current_depth;
            let new_header = if loops.contains_key(&node) {
                self.graph[node].loop_header = node.index();
                cur_loop_depth += 1;
                Some(node)
            } else {
                current_header
            };
            
            self.graph[node].loop_depth = cur_loop_depth;
            self.graph[node].loop_header = new_header.map_or(0, |header| header.index());
            // Visit all successors
            for successor in self.graph.neighbors(node) {
                // Skip if we've already visited this node
                if visited.contains(&successor) {
                    continue;
                }
                
                // Propagate loop depth to successor
                if let Some(header) = new_header {

                }
                
                // Add successor to queue
                queue.push_back((successor, new_header));
                visited.insert(successor);
            }
        }

    }
    */
}
