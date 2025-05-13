use petgraph::algo::dominators::simple_fast;
use petgraph::graph::{DiGraph, NodeIndex};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

use crate::cfg::builder::CfgBuilder;
use crate::cfg::types::*;
use crate::cfg_v2::types::*;
use crate::ssa::types::*;

/// Tracks the version stack for a variable during SSA conversion
#[derive(Clone, Debug)]
struct VersionStack {
    /// The current version number
    current_version: usize,
    /// Stack of versions for this variable
    versions: Vec<usize>,
    /// Set of versions that need definitions, along with their method names
    versions_needing_defs: HashSet<(String, usize)>,
    /// Whether this variable is global
    is_global: bool,
}

impl VersionStack {
    fn new(is_global: bool) -> Self {
        Self {
            current_version: 0,
            versions: Vec::new(),
            versions_needing_defs: HashSet::new(),
            is_global,
        }
    }

    /// Push the current version onto the stack and increment it
    fn push(&mut self, method_name: String) {
        // Don't version global variables
        if self.is_global {
            return;
        }
        if self.current_version > 0 {
            self.versions.push(self.current_version);
            self.versions_needing_defs
                .insert((method_name, self.current_version));
        }
        //println!("Pushed version {:?}", self.current_version);
        self.current_version += 1;
        //  println!("Full stack: {:?}", self.versions);
    }

    /// Pop the most recent version from the stack
    fn pop(&mut self) -> Option<usize> {
        self.versions.pop()
    }

    /// Get the current version
    fn current(&self) -> usize {
        self.current_version
    }

    /// Get the top version from the stack (for inputs)
    fn top(&self) -> Option<usize> {
        // println!("Top version: {:?}", self.versions.last().copied());
        // println!("Full stack: {:?}", self.versions);
        self.versions.last().copied()
    }

    /// Get all versions that need definitions
    fn get_versions_needing_defs(&self) -> Vec<(String, usize)> {
        self.versions_needing_defs.iter().cloned().collect()
    }
}

pub struct SsaConstructor {
    cfg: ControlFlowGraph,
    // Track variable versions during conversion
    var_versions: HashMap<CfgVariable, VersionStack>, // Maps variable to its version stack
    // Track which variables are defined in which blocks
    def_blocks: HashMap<usize, HashSet<CfgVariable>>, // Maps block index to set of variables defined in it
}

impl SsaConstructor {
    pub fn new(cfg: ControlFlowGraph) -> Self {
        Self {
            cfg,
            var_versions: HashMap::new(),
            def_blocks: HashMap::new(),
        }
    }

    pub fn to_ssa(&mut self) -> SsaProgram {
        // Step 1: Analyze variable definitions to build def_blocks
        self.analyze_variable_definitions();

        // Step 2: Create initial SSA program structure
        let mut ssa_program = self.create_initial_program();

        // Step 3: Compute dominance information for each method
        let dominators = self.compute_dominance_tree(&ssa_program);

        // Step 4: Place phi nodes
        self.place_phi_nodes(&mut ssa_program, &dominators);

        // Step 5: Rename variables
        self.rename_variables(&mut ssa_program, &dominators);

        // Step 6: Add variable definitions to entry blocks
        self.add_variable_definitions(&mut ssa_program);

        ssa_program
    }

    fn analyze_variable_definitions(&mut self) {
        // First analyze the globals entry block
        let globals_block = &self.cfg.graph[NodeIndex::new(self.cfg.globals_entry)];
        let mut globals_defs = HashSet::new();

        // Analyze each instruction in globals block to find variable definitions
        for inst in &globals_block.instructions {
            let def_var = match inst {
                // Direct variable definitions
                CfgInstruction::VariableDef(var) => Some(var.clone()),
                CfgInstruction::ArrayDef { arr, .. } => Some(arr.clone()),
                CfgInstruction::ArgumentDef { var, .. } => Some(var.clone()),

                // Operations that define variables
                CfgInstruction::Assign { dest, .. } => Some(dest.clone()),
                CfgInstruction::ArrayRead { dest, .. } => Some(dest.clone()),
                CfgInstruction::BinaryOp { dest, .. } => Some(dest.clone()),
                CfgInstruction::Cast { dest, .. } => Some(dest.clone()),
                CfgInstruction::MethodCall { dest, .. } => dest.clone(),
                CfgInstruction::StringAssign { dest, .. } => Some(dest.clone()),

                // Instructions that don't define variables
                CfgInstruction::ArrayWrite { .. }
                | CfgInstruction::Return(_)
                | CfgInstruction::ControlDroppedError(_) => None,
            };

            if let Some(var) = def_var {
                globals_defs.insert(var.clone());
                // Initialize version stack if not already set, marking it as global
                self.var_versions
                    .entry(var)
                    .or_insert(VersionStack::new(true));
            }
        }

        if !globals_defs.is_empty() {
            self.def_blocks.insert(self.cfg.globals_entry, globals_defs);
        }

        // For each block in the CFG
        for (block_idx, block) in self
            .cfg
            .graph
            .node_indices()
            .map(|idx| (idx.index(), &self.cfg.graph[idx]))
        {
            // Skip globals entry block as we've already processed it
            if block_idx == self.cfg.globals_entry {
                continue;
            }

            let mut block_defs = HashSet::new();

            // Analyze each instruction to find variable definitions
            for inst in &block.instructions {
                let def_var = match inst {
                    // Direct variable definitions
                    CfgInstruction::VariableDef(var) => Some(var.clone()),
                    CfgInstruction::ArrayDef { arr, .. } => Some(arr.clone()),
                    CfgInstruction::ArgumentDef { var, .. } => Some(var.clone()),

                    // Operations that define variables
                    CfgInstruction::Assign { dest, .. } => Some(dest.clone()),
                    CfgInstruction::ArrayRead { dest, .. } => Some(dest.clone()),
                    CfgInstruction::BinaryOp { dest, .. } => Some(dest.clone()),
                    CfgInstruction::Cast { dest, .. } => Some(dest.clone()),
                    CfgInstruction::MethodCall { dest, .. } => dest.clone(),
                    CfgInstruction::StringAssign { dest, .. } => Some(dest.clone()),

                    // Instructions that don't define variables
                    CfgInstruction::ArrayWrite { .. }
                    | CfgInstruction::Return(_)
                    | CfgInstruction::ControlDroppedError(_) => None,
                };

                if let Some(var) = def_var {
                    block_defs.insert(var.clone());
                    // Initialize version stack if not already set
                    self.var_versions
                        .entry(var)
                        .or_insert(VersionStack::new(false));
                }
            }

            if !block_defs.is_empty() {
                self.def_blocks.insert(block_idx, block_defs);
            }
        }
    }

    fn create_initial_program(&self) -> SsaProgram {
        // Create a new SSA program with the same structure as the CFG
        let mut ssa_program = SsaProgram {
            graph: DiGraph::new(),
            main_entry: self.cfg.main_entry,
            globals_entry: self.cfg.globals_entry,
            method_entries: self.cfg.method_entries.clone(),
        };

        // First, create all the blocks in the SSA program
        let mut block_mapping = HashMap::new(); // Maps CFG block indices to SSA block indices
        for (cfg_idx, cfg_block) in self
            .cfg
            .graph
            .node_indices()
            .map(|idx| (idx.index(), &self.cfg.graph[idx]))
        {
            // Convert CFG block to SSA block
            let ssa_block = SsaBasicBlock {
                method_name: cfg_block.method_name.clone(),
                is_method_entry_block: cfg_block.is_method_entry_block,
                instructions: Vec::new(), // Will be populated with converted instructions
                conditional: cfg_block.conditional.clone().map(|(var, op)| {
                    (
                        SsaVariable {
                            origin: var.origin,
                            id: var.id,
                            sequence_number: 0, // Initial version, will be updated during renaming
                            var_type: var.var_type,
                            is_global: var.is_global,
                        },
                        op,
                    )
                }),
                loop_depth: cfg_block.loop_depth,
                loop_header: cfg_block.loop_header,
            };

            // Add block to SSA program and store the mapping
            let ssa_idx = ssa_program.graph.add_node(ssa_block);
            block_mapping.insert(cfg_idx, ssa_idx.index());
        }

        // Then, convert all instructions in each block
        for (cfg_idx, cfg_block) in self
            .cfg
            .graph
            .node_indices()
            .map(|idx| (idx.index(), &self.cfg.graph[idx]))
        {
            let ssa_idx = NodeIndex::new(block_mapping[&cfg_idx]);
            let ssa_block = &mut ssa_program.graph[ssa_idx];

            // Convert each instruction to its SSA form
            for inst in &cfg_block.instructions {
                let ssa_inst = match inst {
                    CfgInstruction::Assign { dest, source } => SsaInstruction::Assign {
                        dest: SsaVariable {
                            origin: dest.origin.clone(),
                            id: dest.id,
                            sequence_number: 0, // Initial version
                            var_type: dest.var_type.clone(),
                            is_global: dest.is_global,
                        },
                        source: match source {
                            CfgValue::Variable(var) => SsaValue::Variable(SsaVariable {
                                origin: var.origin.clone(),
                                id: var.id,
                                sequence_number: 0, // Initial version
                                var_type: var.var_type.clone(),
                                is_global: var.is_global,
                            }),
                            CfgValue::Literal(lit) => SsaValue::Literal(lit.clone()),
                        },
                    },
                    CfgInstruction::ArrayRead { dest, arr, index } => SsaInstruction::ArrayRead {
                        dest: SsaVariable {
                            origin: dest.origin.clone(),
                            id: dest.id,
                            sequence_number: 0,
                            var_type: dest.var_type.clone(),
                            is_global: dest.is_global,
                        },
                        arr: SsaVariable {
                            origin: arr.origin.clone(),
                            id: arr.id,
                            sequence_number: 0,
                            var_type: arr.var_type.clone(),
                            is_global: arr.is_global,
                        },
                        index: match index {
                            CfgValue::Variable(var) => SsaValue::Variable(SsaVariable {
                                origin: var.origin.clone(),
                                id: var.id,
                                sequence_number: 0,
                                var_type: var.var_type.clone(),
                                is_global: var.is_global,
                            }),
                            CfgValue::Literal(lit) => SsaValue::Literal(lit.clone()),
                        },
                    },
                    CfgInstruction::ArrayWrite { arr, index, value } => {
                        SsaInstruction::ArrayWrite {
                            arr: SsaVariable {
                                origin: arr.origin.clone(),
                                id: arr.id,
                                sequence_number: 0,
                                var_type: arr.var_type.clone(),
                                is_global: arr.is_global,
                            },
                            index: match index {
                                CfgValue::Variable(var) => SsaValue::Variable(SsaVariable {
                                    origin: var.origin.clone(),
                                    id: var.id,
                                    sequence_number: 0,
                                    var_type: var.var_type.clone(),
                                    is_global: var.is_global,
                                }),
                                CfgValue::Literal(lit) => SsaValue::Literal(lit.clone()),
                            },
                            value: match value {
                                CfgValue::Variable(var) => SsaValue::Variable(SsaVariable {
                                    origin: var.origin.clone(),
                                    id: var.id,
                                    sequence_number: 0,
                                    var_type: var.var_type.clone(),
                                    is_global: var.is_global,
                                }),
                                CfgValue::Literal(lit) => SsaValue::Literal(lit.clone()),
                            },
                        }
                    }
                    CfgInstruction::StringAssign { dest, value } => SsaInstruction::StringAssign {
                        dest: SsaVariable {
                            origin: dest.origin.clone(),
                            id: dest.id,
                            sequence_number: 0,
                            var_type: dest.var_type.clone(),
                            is_global: dest.is_global,
                        },
                        value: value.clone(),
                    },
                    CfgInstruction::VariableDef(var) => SsaInstruction::VariableDef(SsaVariable {
                        origin: var.origin.clone(),
                        id: var.id,
                        sequence_number: 0,
                        var_type: var.var_type.clone(),
                        is_global: var.is_global,
                    }),
                    CfgInstruction::ArrayDef { arr, size } => SsaInstruction::ArrayDef {
                        arr: SsaVariable {
                            origin: arr.origin.clone(),
                            id: arr.id,
                            sequence_number: 0,
                            var_type: arr.var_type.clone(),
                            is_global: arr.is_global,
                        },
                        size: *size,
                    },
                    CfgInstruction::ArgumentDef { var, arg_index } => SsaInstruction::ArgumentDef {
                        var: SsaVariable {
                            origin: var.origin.clone(),
                            id: var.id,
                            sequence_number: 0,
                            var_type: var.var_type.clone(),
                            is_global: var.is_global,
                        },
                        arg_index: *arg_index,
                    },
                    CfgInstruction::BinaryOp {
                        dest,
                        op,
                        left,
                        right,
                    } => SsaInstruction::BinaryOp {
                        dest: SsaVariable {
                            origin: dest.origin.clone(),
                            id: dest.id,
                            sequence_number: 0,
                            var_type: dest.var_type.clone(),
                            is_global: dest.is_global,
                        },
                        op: op.clone(),
                        left: match left {
                            CfgValue::Variable(var) => SsaValue::Variable(SsaVariable {
                                origin: var.origin.clone(),
                                id: var.id,
                                sequence_number: 0,
                                var_type: var.var_type.clone(),
                                is_global: var.is_global,
                            }),
                            CfgValue::Literal(lit) => SsaValue::Literal(lit.clone()),
                        },
                        right: match right {
                            CfgValue::Variable(var) => SsaValue::Variable(SsaVariable {
                                origin: var.origin.clone(),
                                id: var.id,
                                sequence_number: 0,
                                var_type: var.var_type.clone(),
                                is_global: var.is_global,
                            }),
                            CfgValue::Literal(lit) => SsaValue::Literal(lit.clone()),
                        },
                    },
                    CfgInstruction::Cast { dest, source } => SsaInstruction::Cast {
                        dest: SsaVariable {
                            origin: dest.origin.clone(),
                            id: dest.id,
                            sequence_number: 0,
                            var_type: dest.var_type.clone(),
                            is_global: dest.is_global,
                        },
                        source: match source {
                            CfgValue::Variable(var) => SsaValue::Variable(SsaVariable {
                                origin: var.origin.clone(),
                                id: var.id,
                                sequence_number: 0,
                                var_type: var.var_type.clone(),
                                is_global: var.is_global,
                            }),
                            CfgValue::Literal(lit) => SsaValue::Literal(lit.clone()),
                        },
                    },
                    CfgInstruction::MethodCall {
                        dest,
                        method_name,
                        args,
                    } => SsaInstruction::MethodCall {
                        dest: dest.clone().map(|var| SsaVariable {
                            origin: var.origin,
                            id: var.id,
                            sequence_number: 0,
                            var_type: var.var_type,
                            is_global: var.is_global,
                        }),
                        method_name: method_name.clone(),
                        args: args
                            .iter()
                            .map(|arg| match arg {
                                CfgValue::Variable(var) => SsaValue::Variable(SsaVariable {
                                    origin: var.origin.clone(),
                                    id: var.id,
                                    sequence_number: 0,
                                    var_type: var.var_type.clone(),
                                    is_global: var.is_global,
                                }),
                                CfgValue::Literal(lit) => SsaValue::Literal(lit.clone()),
                            })
                            .collect(),
                    },
                    CfgInstruction::Return(value) => {
                        SsaInstruction::Return(value.clone().map(|v| match v {
                            CfgValue::Variable(var) => SsaValue::Variable(SsaVariable {
                                origin: var.origin,
                                id: var.id,
                                sequence_number: 0,
                                var_type: var.var_type,
                                is_global: var.is_global,
                            }),
                            CfgValue::Literal(lit) => SsaValue::Literal(lit),
                        }))
                    }
                    CfgInstruction::ControlDroppedError(method_name) => {
                        SsaInstruction::ControlDroppedError(method_name.clone())
                    }
                };
                ssa_block.instructions.push(ssa_inst);
            }
        }

        // Finally, copy all edges from the CFG to the SSA program
        for edge in self.cfg.graph.edge_indices() {
            let (source, target) = self.cfg.graph.edge_endpoints(edge).unwrap();
            let edge_weight = self.cfg.graph[edge].clone();
            ssa_program.graph.add_edge(
                NodeIndex::new(block_mapping[&source.index()]),
                NodeIndex::new(block_mapping[&target.index()]),
                edge_weight,
            );
        }

        ssa_program
    }

    fn compute_dominance_tree(
        &self,
        ssa_program: &SsaProgram,
    ) -> HashMap<String, petgraph::algo::dominators::Dominators<NodeIndex>> {
        let mut method_dominators = HashMap::new();

        // Compute dominators for main method
        let main_dominators =
            simple_fast(&ssa_program.graph, NodeIndex::new(ssa_program.main_entry));
        // println!("Main dominators:");
        // for node in ssa_program.graph.node_indices() {
        //     if let Some(doms) = main_dominators.dominators(node) {
        //         println!(
        //             "Node {} is dominated by: {:?}",
        //             node.index(),
        //             doms.collect::<Vec<_>>()
        //         );
        //     }
        // }
        method_dominators.insert("main".to_string(), main_dominators);

        // Compute dominators for each other method
        for (method_name, entry_block) in &ssa_program.method_entries {
            let dominators = simple_fast(&ssa_program.graph, NodeIndex::new(*entry_block));
            // println!("Method {} dominators:", method_name);
            // for node in ssa_program.graph.node_indices() {
            //     if let Some(doms) = dominators.dominators(node) {
            //         println!(
            //             "Node {} is dominated by: {:?}",
            //             node.index(),
            //             doms.collect::<Vec<_>>()
            //         );
            //     }
            // }
            method_dominators.insert(method_name.clone(), dominators);
        }

        method_dominators
    }

    fn place_phi_nodes(
        &mut self,
        ssa_program: &mut SsaProgram,
        dominators: &HashMap<String, petgraph::algo::dominators::Dominators<NodeIndex>>,
    ) {
        // For each block that defines variables
        for (def_block_idx, vars) in &self.def_blocks {
            // Get the method name for this block
            let method_name = self.cfg.graph[NodeIndex::new(*def_block_idx)]
                .method_name
                .clone()
                .unwrap_or_else(|| "main".to_string());

            if let Some(method_dominators) = dominators.get(&method_name) {
                // Compute frontier for this block
                let frontier = self.compute_iterated_dominance_frontier(
                    method_dominators,
                    &ssa_program.graph,
                    NodeIndex::new(*def_block_idx),
                );

                // println!("\nDominance frontier for block {}:", def_block_idx);
                // println!("Variables defined in this block: {:?}", vars);
                // println!(
                //     "Frontier blocks: {:?}",
                //     frontier.iter().map(|n| n.index()).collect::<Vec<_>>()
                // );

                // For each block in the frontier
                for frontier_block in frontier {
                    let frontier_idx = frontier_block.index();

                    // Skip the seed block
                    if frontier_idx == *def_block_idx {
                        // println!("Skipping seed block {} in its own frontier", frontier_idx);
                        continue;
                    }

                    // Get the frontier block
                    if let Some(block) = ssa_program.graph.node_weight_mut(frontier_block) {
                        // For each variable defined in the current block
                        for var in vars {
                            // Check if a phi node for this variable already exists
                            let phi_exists = block.instructions.iter().any(|inst| {
                                if let SsaInstruction::Phi { dest, .. } = inst {
                                    // Compare all relevant fields to ensure proper value comparison
                                    dest.origin == var.origin
                                        && dest.id == var.id
                                        && dest.var_type == var.var_type
                                } else {
                                    false
                                }
                            });

                            if !phi_exists {
                                // println!("Adding phi node for variable {:?} in block {}", var, frontier_idx);
                                // Create SSA variable with initial sequence number 0
                                let ssa_var = SsaVariable {
                                    origin: var.origin.clone(),
                                    id: var.id,
                                    sequence_number: 0, // Will be updated during renaming
                                    var_type: var.var_type.clone(),
                                    is_global: var.is_global,
                                };

                                // Create phi instruction with empty sources map
                                let phi = SsaInstruction::Phi {
                                    dest: ssa_var,
                                    sources: Vec::new(), // Will be populated during renaming
                                };

                                // Add phi node at the start of the block
                                block.instructions.insert(0, phi);
                            }
                        }
                    }
                }
            }
        }
    }

    fn process_block(
        &mut self,
        block_idx: NodeIndex,
        ssa_program: &mut SsaProgram,
        dominators: &petgraph::algo::dominators::Dominators<NodeIndex>,
        processed_blocks: &mut HashSet<NodeIndex>,
    ) -> HashMap<CfgVariable, VersionStack>
     {
        // Skip if we've already processed this block
        if !processed_blocks.insert(block_idx) {
            return self.var_versions.clone();
        }
        
        // println!("\nProcessing block {}", block_idx.index());

        // Get the method name for this block
        let method_name = ssa_program.graph[block_idx]
            .method_name
            .clone()
            .unwrap_or_else(|| "main".to_string());

        // Track pushes per variable for this block
        let mut pushes_in_block: HashMap<CfgVariable, usize> = HashMap::new();

        let block = &mut ssa_program.graph[block_idx];
        let mut defined_vars = Vec::new();

        // Helper function to track pushes
        let mut track_push = |var: &CfgVariable| {
            *pushes_in_block.entry(var.clone()).or_insert(0) += 1;
            // println!("  Pushed version for variable {:?} (total pushes in block: {})", 
            //     var, pushes_in_block.get(var).unwrap());
        };

        // a. Process phi nodes first
        for inst in &mut block.instructions {
            if let SsaInstruction::Phi { dest, .. } = inst {
                // Get current version and push new one
                let version_stack = self
                    .var_versions
                    .get_mut(&CfgVariable {
                        origin: dest.origin.clone(),
                        id: dest.id,
                        var_type: dest.var_type.clone(),
                        is_global: dest.is_global,
                    })
                    .unwrap();
                let new_version = version_stack.current();
                version_stack.push(method_name.clone());

                // Update phi node destination with new version
                dest.sequence_number = new_version;
                let cfg_var = CfgVariable {
                    origin: dest.origin.clone(),
                    id: dest.id,
                    var_type: dest.var_type.clone(),
                    is_global: dest.is_global,
                };
                defined_vars.push(cfg_var.clone());
                track_push(&cfg_var);
            } else {
                break; // Stop after processing all phi nodes
            }
        }

        // b. Process all other instructions
        for inst in &mut block.instructions {
            match inst {
                SsaInstruction::Assign { dest, source } => {
                    // First get version for source if it's a variable
                    if let SsaValue::Variable(var) = source {
                        let version_stack = self
                            .var_versions
                            .get(&CfgVariable {
                                origin: var.origin.clone(),
                                id: var.id,
                                var_type: var.var_type.clone(),
                                is_global: var.is_global,
                            })
                            .unwrap();
                        var.sequence_number = version_stack.top().unwrap_or(0);
                    }

                    // Then handle destination
                    let version_stack = self
                        .var_versions
                        .get_mut(&CfgVariable {
                            origin: dest.origin.clone(),
                            id: dest.id,
                            var_type: dest.var_type.clone(),
                            is_global: dest.is_global,
                        })
                        .unwrap();
                    let new_version = version_stack.current();
                    version_stack.push(method_name.clone());
                    dest.sequence_number = new_version;
                    let cfg_var = CfgVariable {
                        origin: dest.origin.clone(),
                        id: dest.id,
                        var_type: dest.var_type.clone(),
                        is_global: dest.is_global,
                    };
                    defined_vars.push(cfg_var.clone());
                    track_push(&cfg_var);
                }
                SsaInstruction::ArrayRead { dest, arr, index } => {
                    // Get versions for inputs
                    let arr_version = self
                        .var_versions
                        .get(&CfgVariable {
                            origin: arr.origin.clone(),
                            id: arr.id,
                            var_type: arr.var_type.clone(),
                            is_global: arr.is_global,
                        })
                        .unwrap()
                        .top()
                        .unwrap_or(0);
                    arr.sequence_number = arr_version;

                    if let SsaValue::Variable(var) = index {
                        let index_version = self
                            .var_versions
                            .get(&CfgVariable {
                                origin: var.origin.clone(),
                                id: var.id,
                                var_type: var.var_type.clone(),
                                is_global: var.is_global,
                            })
                            .unwrap()
                            .top()
                            .unwrap_or(0);
                        var.sequence_number = index_version;
                    }

                    // Handle destination
                    let version_stack = self
                        .var_versions
                        .get_mut(&CfgVariable {
                            origin: dest.origin.clone(),
                            id: dest.id,
                            var_type: dest.var_type.clone(),
                            is_global: dest.is_global,
                        })
                        .unwrap();
                    let new_version = version_stack.current();
                    version_stack.push(method_name.clone());
                    dest.sequence_number = new_version;
                    let cfg_var = CfgVariable {
                        origin: dest.origin.clone(),
                        id: dest.id,
                        var_type: dest.var_type.clone(),
                        is_global: dest.is_global,
                    };
                    defined_vars.push(cfg_var.clone());
                    track_push(&cfg_var);
                }
                SsaInstruction::BinaryOp {
                    dest, left, right, ..
                } => {
                    // Get versions for inputs
                    if let SsaValue::Variable(var) = left {
                        let version = self
                            .var_versions
                            .get(&CfgVariable {
                                origin: var.origin.clone(),
                                id: var.id,
                                var_type: var.var_type.clone(),
                                is_global: var.is_global,
                            })
                            .unwrap()
                            .top()
                            .unwrap_or(0);
                        var.sequence_number = version;
                    }
                    if let SsaValue::Variable(var) = right {
                        let version = self
                            .var_versions
                            .get(&CfgVariable {
                                origin: var.origin.clone(),
                                id: var.id,
                                var_type: var.var_type.clone(),
                                is_global: var.is_global,
                            })
                            .unwrap()
                            .top()
                            .unwrap_or(0);
                        var.sequence_number = version;
                    }

                    // Handle destination
                    let version_stack = self
                        .var_versions
                        .get_mut(&CfgVariable {
                            origin: dest.origin.clone(),
                            id: dest.id,
                            var_type: dest.var_type.clone(),
                            is_global: dest.is_global,
                        })
                        .unwrap();
                    let new_version = version_stack.current();
                    version_stack.push(method_name.clone());
                    dest.sequence_number = new_version;
                    let cfg_var = CfgVariable {
                        origin: dest.origin.clone(),
                        id: dest.id,
                        var_type: dest.var_type.clone(),
                        is_global: dest.is_global,
                    };
                    defined_vars.push(cfg_var.clone());
                    track_push(&cfg_var);
                }
                SsaInstruction::VariableDef(dest) => {
                    let version_stack = self
                        .var_versions
                        .get_mut(&CfgVariable {
                            origin: dest.origin.clone(),
                            id: dest.id,
                            var_type: dest.var_type.clone(),
                            is_global: dest.is_global,
                        })
                        .unwrap();
                    let new_version = version_stack.current();
                    version_stack.push(method_name.clone());
                    dest.sequence_number = new_version;
                    let cfg_var = CfgVariable {
                        origin: dest.origin.clone(),
                        id: dest.id,
                        var_type: dest.var_type.clone(),
                        is_global: dest.is_global,
                    };
                    defined_vars.push(cfg_var.clone());
                    track_push(&cfg_var);
                }
                SsaInstruction::ArrayDef { arr: dest, .. } => {
                    let version_stack = self
                        .var_versions
                        .get_mut(&CfgVariable {
                            origin: dest.origin.clone(),
                            id: dest.id,
                            var_type: dest.var_type.clone(),
                            is_global: dest.is_global,
                        })
                        .unwrap();
                    let new_version = version_stack.current();
                    version_stack.push(method_name.clone());
                    dest.sequence_number = new_version;
                    let cfg_var = CfgVariable {
                        origin: dest.origin.clone(),
                        id: dest.id,
                        var_type: dest.var_type.clone(),
                        is_global: dest.is_global,
                    };
                    defined_vars.push(cfg_var.clone());
                    track_push(&cfg_var);
                }
                SsaInstruction::ArgumentDef { var: dest, .. } => {
                    let version_stack = self
                        .var_versions
                        .get_mut(&CfgVariable {
                            origin: dest.origin.clone(),
                            id: dest.id,
                            var_type: dest.var_type.clone(),
                            is_global: dest.is_global,
                        })
                        .unwrap();
                    let new_version = version_stack.current();
                    version_stack.push(method_name.clone());
                    dest.sequence_number = new_version;
                    let cfg_var = CfgVariable {
                        origin: dest.origin.clone(),
                        id: dest.id,
                        var_type: dest.var_type.clone(),
                        is_global: dest.is_global,
                    };
                    defined_vars.push(cfg_var.clone());
                    track_push(&cfg_var);
                }
                SsaInstruction::StringAssign { dest, value } => {
                    let version_stack = self
                        .var_versions
                        .get_mut(&CfgVariable {
                            origin: dest.origin.clone(),
                            id: dest.id,
                            var_type: dest.var_type.clone(),
                            is_global: dest.is_global,
                        })
                        .unwrap();
                    let new_version = version_stack.current();
                    version_stack.push(method_name.clone());
                    dest.sequence_number = new_version;
                    let cfg_var = CfgVariable {
                        origin: dest.origin.clone(),
                        id: dest.id,
                        var_type: dest.var_type.clone(),
                        is_global: dest.is_global,
                    };
                    defined_vars.push(cfg_var.clone());
                    track_push(&cfg_var);
                }
                SsaInstruction::ArrayWrite { arr, index, value } => {
                    // Array version stays unchanged - arrays don't get versioned
                    arr.sequence_number = 0;

                    // Update index version if it's a variable - this is a use
                    if let SsaValue::Variable(var) = index {
                        let version_stack = self
                            .var_versions
                            .get(&CfgVariable {
                                origin: var.origin.clone(),
                                id: var.id,
                                var_type: var.var_type.clone(),
                                is_global: var.is_global,
                            })
                            .unwrap();
                        var.sequence_number = version_stack.top().unwrap_or(0);
                    }

                    // Update value version if it's a variable - this is a use
                    if let SsaValue::Variable(var) = value {
                        let version_stack = self
                            .var_versions
                            .get(&CfgVariable {
                                origin: var.origin.clone(),
                                id: var.id,
                                var_type: var.var_type.clone(),
                                is_global: var.is_global,
                            })
                            .unwrap();
                        var.sequence_number = version_stack.top().unwrap_or(0);
                    }
                }
                SsaInstruction::Return(value) => {
                    if let Some(value) = value {
                        if let SsaValue::Variable(var) = value {
                            let version_stack = self
                                .var_versions
                                .get(&CfgVariable {
                                    origin: var.origin.clone(),
                                    id: var.id,
                                    var_type: var.var_type.clone(),
                                    is_global: var.is_global,
                                })
                                .unwrap();
                            var.sequence_number = version_stack.top().unwrap_or(0);
                        }
                    }
                }
                SsaInstruction::ControlDroppedError(_) => {
                    // No variables to handle for ControlDroppedError
                }
                SsaInstruction::MethodCall { dest, args, .. } => {
                    // Get versions for arguments
                    for arg in args {
                        if let SsaValue::Variable(var) = arg {
                            let version = self
                                .var_versions
                                .get(&CfgVariable {
                                    origin: var.origin.clone(),
                                    id: var.id,
                                    var_type: var.var_type.clone(),
                                    is_global: var.is_global,
                                })
                                .unwrap()
                                .top()
                                .unwrap_or(0);
                            var.sequence_number = version;
                        }
                    }

                    // Handle destination if present
                    if let Some(dest) = dest {
                        let version_stack = self
                            .var_versions
                            .get_mut(&CfgVariable {
                                origin: dest.origin.clone(),
                                id: dest.id,
                                var_type: dest.var_type.clone(),
                                is_global: dest.is_global,
                            })
                            .unwrap();
                        let new_version = version_stack.current();
                        version_stack.push(method_name.clone());
                        dest.sequence_number = new_version;
                        let cfg_var = CfgVariable {
                            origin: dest.origin.clone(),
                            id: dest.id,
                            var_type: dest.var_type.clone(),
                            is_global: dest.is_global,
                        };
                        defined_vars.push(cfg_var.clone());
                        track_push(&cfg_var);
                    }
                }
                SsaInstruction::Cast { dest, source } => {
                    // Get version for source if it's a variable
                    if let SsaValue::Variable(var) = source {
                        let version_stack = self
                            .var_versions
                            .get(&CfgVariable {
                                origin: var.origin.clone(),
                                id: var.id,
                                var_type: var.var_type.clone(),
                                is_global: var.is_global,
                            })
                            .unwrap();
                        var.sequence_number = version_stack.top().unwrap_or(0);
                    }

                    // Handle destination
                    let version_stack = self
                        .var_versions
                        .get_mut(&CfgVariable {
                            origin: dest.origin.clone(),
                            id: dest.id,
                            var_type: dest.var_type.clone(),
                            is_global: dest.is_global,
                        })
                        .unwrap();
                    let new_version = version_stack.current();
                    version_stack.push(method_name.clone());
                    dest.sequence_number = new_version;
                    let cfg_var = CfgVariable {
                        origin: dest.origin.clone(),
                        id: dest.id,
                        var_type: dest.var_type.clone(),
                        is_global: dest.is_global,
                    };
                    defined_vars.push(cfg_var.clone());
                    track_push(&cfg_var);
                }
                SsaInstruction::Phi { .. } => {
                    // Phi nodes are already handled in the first loop
                }
            }
        }

        // c. Update phi nodes in successor blocks
        let successors: Vec<NodeIndex> = ssa_program
            .graph
            .neighbors_directed(block_idx, petgraph::Direction::Outgoing)
            .collect();

        for succ in successors {
            let succ_block = &mut ssa_program.graph[succ];
            for inst in &mut succ_block.instructions {
                if let SsaInstruction::Phi { dest, sources } = inst {
                    // Add current version of the variable to phi node's sources
                    if let Some(version_stack) = self.var_versions.get(&CfgVariable {
                        origin: dest.origin.clone(),
                        id: dest.id,
                        var_type: dest.var_type.clone(),
                        is_global: dest.is_global,
                    }) {
                        let current_version = version_stack.top().unwrap_or(0);
                        let ssa_var = SsaVariable {
                            origin: dest.origin.clone(),
                            id: dest.id,
                            sequence_number: current_version,
                            var_type: dest.var_type.clone(),
                            is_global: dest.is_global,
                        };
                        sources.push((block_idx.index(), ssa_var));
                    }
                } else {
                    break; // Stop after processing all phi nodes
                }
            }
        }

        // d. Update conditional variable's sequence number if it exists
        if let Some((cond_var, var)) = &mut ssa_program.graph[block_idx].conditional {
            if let Some(version_stack) = self.var_versions.get(&CfgVariable {
                origin: cond_var.origin.clone(),
                id: cond_var.id,
                var_type: cond_var.var_type.clone(),
                is_global: cond_var.is_global,
            }) {
                cond_var.sequence_number = version_stack.top().unwrap_or(0);
            }
        }

        // e. Process children in dominator tree

        let mut version_stack_before = self.var_versions.clone();
        
        for child in dominators.immediately_dominated_by(block_idx) {
            self.var_versions = self.var_versions.clone();
            // println!("Processing child: {:?} of {:?}", child, block_idx);
            self.var_versions = self.process_block(child, ssa_program, dominators, processed_blocks);
            // println!("Checking version stack after processing child {:?}", child);
            for (var, version_stack) in &version_stack_before {
                if version_stack.top() != self.var_versions.get(var).unwrap().top() {
                    // println!("Version stack mismatch for variable {:?}", var);
                    // println!("Before processing child:");
                    // println!("  Full stack: {:?}", version_stack.versions);
                    // println!("  Top: {:?}", version_stack.top());
                    // println!("After processing child:");
                    // println!("  Full stack: {:?}", self.var_versions.get(var).unwrap().versions);
                    // println!("  Top: {:?}", self.var_versions.get(var).unwrap().top());
                    // panic!("Version stack mismatch");
                }
            }
        }

        

        // f. Backtrack: pop version stacks for variables defined in this block
        // println!("\nBacktracking in block {}:", block_idx.index());
        let mut updated_stacks = HashMap::new();
        for var in defined_vars {
            if let Some(version_stack) = self.var_versions.get(&var) {
                let mut stack = version_stack.clone();
                // Pop exactly as many times as we pushed in this block
                let pushes = pushes_in_block.get(&var).copied().unwrap_or(0);
                // println!("  Popping {} times for variable {:?}", pushes, var);
                // println!("    Before popping - Stack: {:?}", stack.versions);
                for _ in 0..pushes {
                    stack.pop();
                }
                // println!("    After popping - Stack: {:?}", stack.versions);
                updated_stacks.insert(var.clone(), stack);
            }
        }
        // Update the version stacks with the popped versions
        for (var, stack) in updated_stacks {
            self.var_versions.insert(var, stack);
        }
        // println!("Finished processing block {}\n", block_idx.index());
        // println!("Version stack after backtracking: {:?}", self.var_versions);
        return self.var_versions.clone();
    }

    fn rename_variables(
        &mut self,
        ssa_program: &mut SsaProgram,
        dominators: &HashMap<String, petgraph::algo::dominators::Dominators<NodeIndex>>,
    ) {
        let mut processed_blocks = HashSet::new();

        // Process globals entry block first
        let main_dominators = dominators.get("main").unwrap();
        self.process_block(
            NodeIndex::new(ssa_program.globals_entry),
            ssa_program,
            main_dominators,
            &mut processed_blocks,
        );

        // Process main method
        self.process_block(
            NodeIndex::new(ssa_program.main_entry),
            ssa_program,
            main_dominators,
            &mut processed_blocks,
        );

        // Collect method entries first to avoid double borrow
        let method_entries: Vec<(String, usize)> = ssa_program
            .method_entries
            .iter()
            .map(|(name, block)| (name.clone(), *block))
            .collect();

        // Process other methods
        for (method_name, entry_block) in method_entries {
            if let Some(method_dominators) = dominators.get(&method_name) {
                self.process_block(
                    NodeIndex::new(entry_block),
                    ssa_program,
                    method_dominators,
                    &mut processed_blocks,
                );
            }
        }
    }

    /// Computes the iterated dominance frontier for a node n.
    ///
    /// The dominance frontier DF(n) of a node n is the border of the CFG region dominated by n.
    /// (To be precise, this is the set of nodes m such that n dominates an immediate predecessor of m but not m.)
    ///
    /// The iterated dominance frontier DF^+(n) is the limit of the sequence:
    /// DF^0(n) = {n},
    /// DF^{i+1}(n) = DF({n} ∪ DF^i(n))
    fn compute_iterated_dominance_frontier(
        &self,
        dominators: &petgraph::algo::dominators::Dominators<NodeIndex>,
        graph: &DiGraph<SsaBasicBlock, CfgEdgeType>,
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
                // For each node in the graph
                for m in graph.node_indices() {
                    // Check if n dominates any predecessor of m but not m itself
                    let mut has_dominated_pred = false;

                    // Check all predecessors of m in the CFG
                    for pred in graph.neighbors_directed(m, petgraph::Direction::Incoming) {
                        // Check if n dominates pred by seeing if pred's dominators include n
                        if let Some(mut pred_doms) = dominators.dominators(pred) {
                            if pred_doms.any(|d| d == n) {
                                has_dominated_pred = true;
                                break;
                            }
                        }
                    }

                    // Check if n does not dominate m
                    let n_dominates_m = if let Some(mut m_doms) = dominators.dominators(m) {
                        m_doms.any(|d| d == n)
                    } else {
                        false
                    };

                    // If n dominates a predecessor but not m itself, add to DF
                    if has_dominated_pred && !n_dominates_m {
                        new_df.insert(m);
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

    fn add_variable_definitions(&mut self, ssa_program: &mut SsaProgram) {
        // Helper function to add definitions for a specific method
        let add_defs_for_method = |method_name: &str, entry_block: &mut SsaBasicBlock| {
            // For each variable and its version stack
            for (cfg_var, version_stack) in &self.var_versions {
                // For each version that needs a definition
                for (var_method, version) in version_stack.get_versions_needing_defs() {
                    // Only add definitions for variables that belong to this method
                    if var_method == method_name {
                        // Create SSA variable with this version
                        let ssa_var = SsaVariable {
                            origin: cfg_var.origin.clone(),
                            id: cfg_var.id,
                            sequence_number: version,
                            var_type: cfg_var.var_type.clone(),
                            is_global: cfg_var.is_global,
                        };

                        // Add variable definition at the start of the entry block
                        entry_block
                            .instructions
                            .insert(0, SsaInstruction::VariableDef(ssa_var));
                    }
                }
            }
        };

        // Handle main entry block
        if let Some(main_block) = ssa_program
            .graph
            .node_weight_mut(NodeIndex::new(ssa_program.main_entry))
        {
            add_defs_for_method("main", main_block);
        }

        // Handle other method entry blocks
        for (method_name, entry_block_idx) in &ssa_program.method_entries {
            if let Some(entry_block) = ssa_program
                .graph
                .node_weight_mut(NodeIndex::new(*entry_block_idx))
            {
                add_defs_for_method(method_name, entry_block);
            }
        }
    }
}
