use std::fs::File;
use std::io::Write;
use std::path::Path;

use petgraph::visit::{EdgeRef, IntoNodeReferences};

use crate::ir::types::*;

use super::types::{
    CfgEdgeType, CfgInstruction, CfgLiteral, CfgValue, CfgVarOrigin, CfgVarType, CfgVariable,
    ControlFlowGraph,
};

impl ControlFlowGraph {
    /// Generate a GraphViz DOT file representing the CFG
    pub fn to_graphviz(&self, output_path: &str) -> Result<(), String> {
        // println!("starting");
        let mut dot_content = String::from("digraph CFG {\n");
        dot_content.push_str("  node [shape=box];\n\n");

        // Add method entry points
        dot_content.push_str("  // Method entry points\n");
        for (method_name, node_index) in self.method_entries.clone() {
            dot_content.push_str(&format!("  \"method_{}\" [shape=ellipse, style=filled, fillcolor=lightblue, label=\"{}\"];\n", node_index, method_name));
            dot_content.push_str(&format!("  \"method_{}\" -> {};\n", node_index, node_index));
        }

        dot_content.push('\n');
        // println!("node for each block");
        // Create node for each block
        dot_content.push_str("  // Blocks\n");
        for (idx, block) in self.graph.node_references() {
            // println!("block {}", idx.index());
            // println!("{}", block.method_name);
            // idx is the key in the BTreeMap<usize, CfgBlock>
            // Create label with block content
            let mut label = format!("Block {}", idx.index());
            label.push_str("\\n");
            // println!("{}", block.method_name);
            // Don't need to hoist allocations into first block; should already be done
            // let mut all_insts = Vec::new();
            // let mut is_first_block = false;
            // for (name, block_idx) in self.method_ordered_list.clone() {
            //     if name == block.method_name && block_idx == *idx {
            //         is_first_block = true
            //     }
            // }
            // if *idx != 0 && *idx != 1 && is_first_block {
            //     all_insts = self
            //         .method_allocations
            //         .get(&block.method_name.clone())
            //         .unwrap()
            //         .clone();
            //     all_insts.extend(block.instructions.clone());
            // } else {
            //     all_insts = block.instructions.clone();
            // }
            // Add instructions
            for instruction in block.instructions.clone() {
                // match instruction {
                //     CfgIrInstruction::AllocVariable(_) => {
                //         println!("AllocVariable called here what in block {}", idx);
                //     }
                //     CfgIrInstruction::AllocArray(_) => {
                //         // println!("AllocArray called here what in block {}", idx);
                //     }
                //     CfgIrInstruction::AllocateArgument(_) => {
                //         // println!("AllocateArgument called here what in block {}", idx);
                //     }
                //     _ => {}
                // }

                label.push_str(&format_instruction(instruction).replace("\"", "\\\""));
                label.push_str("\\n");
            }

            // Add jump condition if it exists
            if let Some(condition_var) = block.conditional.clone() {
                label.push_str(&format!("Branch on {}", condition_var));
                label.push_str("\\n");
            }

            dot_content.push_str(&format!("  {} [label=\"{}\"];\n", idx.index(), label));
        }
        dot_content.push('\n');

        // Create edges
        dot_content.push_str("  // Edges\n");
        for edge_ref in self.graph.edge_references() {
            // True edge
            dot_content.push_str(&format!(
                "  {} -> {} [label=\"{}\"];\n",
                edge_ref.source().index(),
                edge_ref.target().index(),
                edge_ref.weight(),
            ));

            // // False edge if exists
            // if let Some(false_idx) = block.next_false_block_index {
            //     dot_content.push_str(&format!("  {} -> {} [label=\"false\"];\n", idx, false_idx));
            // }
        }

        dot_content.push_str("}\n");

        // Write to file
        let path = Path::new(output_path);
        let mut file = File::create(path).map_err(|e| format!("Failed to create file: {}", e))?;
        file.write_all(dot_content.as_bytes())
            .map_err(|e| format!("Failed to write to file: {}", e))?;

        Ok(())
    }
}

/// Format a CFG instruction for display in the graph
fn format_instruction(instruction: CfgInstruction) -> String {
    match instruction {
        CfgInstruction::Assign { dest, source } => format!("{} = {}", dest, source),
        CfgInstruction::ArrayRead { dest, arr, index } => format!("{} = {}[{}]", dest, arr, index),
        CfgInstruction::ArrayWrite { arr, index, value } => {
            format!("{}[{}] = {}", arr, index, value)
        }
        CfgInstruction::StringAssign { dest, value } => format!("{} = {}", dest, value),
        CfgInstruction::VariableDef(cfg_variable) => {
            format!("def {}: {}", cfg_variable, cfg_variable.var_type)
        }
        CfgInstruction::ArrayDef { arr, size } => {
            format!("def {}: {}[{}]", arr, arr.var_type, size)
        }
        CfgInstruction::ArgumentDef { var, arg_index } => {
            format!("def arg{} {}: {}", arg_index, var, var.var_type)
        }
        CfgInstruction::BinaryOp {
            dest,
            op,
            left,
            right,
        } => format!("{} = {} {} {}", dest, left, op, right),
        CfgInstruction::Cast { dest, source } => {
            format!("{} = {}({})", dest, dest.var_type, source)
        }
        CfgInstruction::MethodCall {
            dest,
            method_name,
            args,
        } => {
            let dest_str = match dest {
                Some(var) => format!("{} = ", var),
                None => String::new(),
            };

            let args_str = args
                .iter()
                .map(|arg| arg.to_string())
                .collect::<Vec<_>>()
                .join(", ");

            format!("{}call {}({})", dest_str, method_name, args_str)
        }
        CfgInstruction::Return(cfg_value) => {
            if let Some(val) = cfg_value {
                return format!("return {}", val);
            }
            "return void".to_string()
        }
        CfgInstruction::ControlDroppedError => "control dropped error".to_string(),
    }
}

impl std::fmt::Display for CfgVarType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CfgVarType::Int => write!(f, "int"),
            CfgVarType::Long => write!(f, "long"),
            CfgVarType::Bool => write!(f, "bool"),
            CfgVarType::String => write!(f, "string"),
        }
    }
}

impl std::fmt::Display for IrBinaryOperator {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IrBinaryOperator::Arithmetic(arith_op) => match arith_op {
                IrArithmeticOp::Add => write!(f, "+"),
                IrArithmeticOp::Subtract => write!(f, "-"),
                IrArithmeticOp::Multiply => write!(f, "*"),
                IrArithmeticOp::Divide => write!(f, "/"),
                IrArithmeticOp::Modulo => write!(f, "%"),
            },
            IrBinaryOperator::Comparison(comp_op) => match comp_op {
                IrComparisonOp::LessThan => write!(f, "<"),
                IrComparisonOp::LessThanEqual => write!(f, "<="),
                IrComparisonOp::GreaterThan => write!(f, ">"),
                IrComparisonOp::GreaterThanEqual => write!(f, ">="),
                IrComparisonOp::Equal => write!(f, "=="),
                IrComparisonOp::NotEqual => write!(f, "!="),
            },
            IrBinaryOperator::Logical(log_op) => match log_op {
                IrLogicalOp::And => write!(f, "&&"),
                IrLogicalOp::Or => write!(f, "||"),
            },
        }
    }
}

impl std::fmt::Display for CfgEdgeType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CfgEdgeType::Unconditional => write!(f, ""),
            CfgEdgeType::True => write!(f, "T"),
            CfgEdgeType::False => write!(f, "F"),
        }
    }
}

impl std::fmt::Display for CfgVariable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.origin {
            CfgVarOrigin::Canonical(name) => write!(f, "{}_{}", name, self.id),
            CfgVarOrigin::Temp => write!(f, "temp{}", self.id),
            CfgVarOrigin::String => write!(f, "format_str_{}", self.id),
        }
    }
}

impl std::fmt::Display for CfgValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CfgValue::Variable(var) => write!(f, "{}", var),
            CfgValue::Literal(lit) => match lit {
                CfgLiteral::Int(i) => write!(f, "Int({})", i),
                CfgLiteral::Long(l) => write!(f, "Long({})", l),
                CfgLiteral::Bool(b) => write!(f, "Bool({})", b),
                CfgLiteral::String(s) => write!(f, "\"{}\"", s),
            },
        }
    }
}
