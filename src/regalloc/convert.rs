use std::collections::HashMap;

use petgraph::{
    graph::{DiGraph, NodeIndex},
    visit::EdgeRef,
};

use crate::{
    cfg_v2::types::CfgVarOrigin,
    ssa::types::{SsaBasicBlock, SsaInstruction, SsaProgram, SsaValue, SsaVariable},
};

use super::types::{
    SsaRegBasicBlock, SsaRegInstruction, SsaRegProgram, SsaRegValue, SsaRegVariable,
};

// We need to convert from the de-SSA'd CFG to a pre-codegen CFG with register allocation.
// How this works is: we first convert the de-SSA'd CFG to these types. All registers get set to None initially.
// We run register allocation on these new types, which may or may not work.
// If it doesn't work, we insert loads and spills, and try again.
// Once we have the reg_map, then we operate on the same types and produce new ones, now tagged with register IDs. This is in `tag.rs`.

// The logic for "does this variable get tagged with a register" should operate on the new types, NOT here. Here we just initialize the tags as None.

impl SsaVariable {
    // Initializes register tag as None.
    pub fn to_reg_form(&self) -> SsaRegVariable {
        // Do the initial conversion, initializing register tag as None.
        SsaRegVariable {
            ssa_var: self.clone(),
            dest_reg: None,
        }
    }

    // // Convenience function. Should only be used in one place, where we need to wrap and unwrap for the helper function.
    // pub fn to_reg_value(&self) -> SsaRegValue {
    //     SsaRegValue::Variable(self.to_reg_form())
    // }

    // not global, not string.
    // array checked elsewhere.
    pub fn can_go_in_register(&self) -> bool {
        !self.is_global
            && !matches!(
                self.origin,
                CfgVarOrigin::String | CfgVarOrigin::FalloffErrorMessage(_)
            )
    }
}

impl SsaValue {
    pub fn to_reg_form(&self) -> SsaRegValue {
        match self {
            SsaValue::Variable(ssa_variable) => SsaRegValue::Variable(ssa_variable.to_reg_form()),
            SsaValue::Literal(cfg_literal) => SsaRegValue::Literal(cfg_literal.clone()),
        }
    }
}

impl SsaInstruction {
    pub fn to_reg_form(&self) -> SsaRegInstruction {
        match self {
            SsaInstruction::Assign { dest, source } => SsaRegInstruction::Assign {
                dest: dest.to_reg_form(),
                source: source.to_reg_form(),
            },
            SsaInstruction::ArrayRead { dest, arr, index } => SsaRegInstruction::ArrayRead {
                dest: dest.to_reg_form(),
                arr: arr.clone(),
                index: index.to_reg_form(),
            },
            SsaInstruction::ArrayWrite { arr, index, value } => SsaRegInstruction::ArrayWrite {
                arr: arr.clone(),
                index: index.to_reg_form(),
                value: value.to_reg_form(),
            },
            SsaInstruction::StringAssign { dest, value } => SsaRegInstruction::StringAssign {
                dest: dest.clone(),
                value: value.clone(),
            },
            SsaInstruction::VariableDef(ssa_variable) => {
                SsaRegInstruction::VariableDef(ssa_variable.to_reg_form())
            }
            SsaInstruction::ArrayDef { arr, size } => SsaRegInstruction::ArrayDef {
                arr: arr.clone(),
                size: *size,
            },
            SsaInstruction::ArgumentDef { var, arg_index } => SsaRegInstruction::ArgumentDef {
                var: var.to_reg_form(),
                arg_index: *arg_index,
            },
            SsaInstruction::BinaryOp {
                dest,
                op,
                left,
                right,
            } => SsaRegInstruction::BinaryOp {
                dest: dest.to_reg_form(),
                op: op.clone(),
                left: left.to_reg_form(),
                right: right.to_reg_form(),
            },
            SsaInstruction::Cast { dest, source } => SsaRegInstruction::Cast {
                dest: dest.to_reg_form(),
                source: source.to_reg_form(),
            },
            SsaInstruction::MethodCall {
                dest,
                method_name,
                args,
            } => SsaRegInstruction::MethodCall {
                dest: dest.clone().map(|var| var.to_reg_form()),
                method_name: method_name.clone(),
                args: args.iter().map(|val| val.to_reg_form()).collect(),
            },
            SsaInstruction::Return(ssa_value) => SsaRegInstruction::Return(ssa_value.clone().map(|var| var.to_reg_form())),
            SsaInstruction::Phi { ..} => panic!("Tried to convert de-SSA'd CFG into regalloc format, but encountered a phi instruction"),
            SsaInstruction::ControlDroppedError(method_name) => SsaRegInstruction::ControlDroppedError(method_name.clone()),
        }
    }
}

impl SsaBasicBlock {
    pub fn to_reg_form(&self) -> SsaRegBasicBlock {
        SsaRegBasicBlock {
            method_name: self.method_name.clone(),
            is_method_entry_block: self.is_method_entry_block,
            instructions: self
                .instructions
                .iter()
                .map(|inst| inst.to_reg_form())
                .collect(),
            conditional: self
                .conditional
                .clone()
                .map(|(var, op)| (var.to_reg_form(), op)),
        }
    }
}

impl SsaRegVariable {
    pub fn to_no_reg_form(&self) -> SsaVariable {
        self.ssa_var.clone()
    }
}

impl SsaRegValue {
    pub fn to_no_reg_form(&self) -> SsaValue {
        match self {
            SsaRegValue::Variable(ssa_reg_variable) => {
                SsaValue::Variable(ssa_reg_variable.ssa_var.clone())
            }
            SsaRegValue::Literal(cfg_literal) => SsaValue::Literal(cfg_literal.clone()),
        }
    }
}

impl SsaProgram {
    pub fn to_reg_form(&self) -> SsaRegProgram {
        let mut graph = DiGraph::new();
        let mut node_map = HashMap::new();

        // Convert each node
        for node_idx in self.graph.node_indices() {
            let block = self.graph.node_weight(node_idx).unwrap();
            let reg_block = block.to_reg_form();
            let new_idx = graph.add_node(reg_block);
            node_map.insert(node_idx.index(), new_idx.index());
        }

        // Add edges
        for edge in self.graph.edge_references() {
            let source = node_map[&edge.source().index()];
            let target = node_map[&edge.target().index()];
            graph.add_edge(
                NodeIndex::new(source),
                NodeIndex::new(target),
                edge.weight().clone(),
            );
        }

        SsaRegProgram {
            graph,
            main_entry: self.main_entry,
            globals_entry: self.globals_entry,
            method_entries: self.method_entries.clone(),
        }
    }
}

// impl SsaRegProgram {
//     pub fn remove_unused_vars(&mut self) {
//         let all_vars = self.all_vars();
//         for node_idx in self.graph.node_indices() {
//             let block = self.graph.node_weight_mut(node_idx).unwrap();
//             block.instructions.retain(|inst| {
//                 match inst {
//                     SsaRegInstruction::VariableDef(var) => all_vars.contains(&var.to_no_reg_form()),
//                    //  SsaRegInstruction::ArrayDef { arr, .. } => all_vars.contains(arr),
//                     _ => true,
//                 }
//                 // Keep instruction if it either:
//                 // 1. Has no definition
//                 // 2. Has a definition that is used somewhere
//                 // inst.get_def().map_or(true, |def| all_vars.contains(&def))
//             });
//         }
//     }
// }
