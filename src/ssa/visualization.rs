use std::fs::File;
use std::io::Write;
use std::path::Path;

use petgraph::visit::{EdgeRef, IntoNodeReferences};

use super::types::*;
use crate::cfg_v2::types::*;

impl SsaProgram {
    /// Generate a GraphViz DOT file representing the SSA program
    pub fn to_graphviz(&self, output_path: &str) -> Result<(), String> {
        let mut dot_content = String::from("digraph SSA {\n");
        dot_content.push_str("  node [shape=box];\n\n");

        // Add method entry points
        dot_content.push_str("  // Method entry points\n");
        for (method_name, node_index) in self.method_entries.clone() {
            dot_content.push_str(&format!("  \"method_{}\" [shape=ellipse, style=filled, fillcolor=lightblue, label=\"{}\"];\n", node_index, method_name));
            dot_content.push_str(&format!("  \"method_{}\" -> {};\n", node_index, node_index));
        }

        dot_content.push('\n');
        // Create node for each block
        dot_content.push_str("  // Blocks\n");
        for (idx, block) in self.graph.node_references() {
            // Create label with block content
            let mut label = format!(
                "Block {}: {}",
                idx.index(),
                block.method_name.clone().unwrap_or("global".to_string())
            );
            label.push_str("\\n");

            // Add instructions
            for instruction in block.instructions.clone() {
                label.push_str(&format_instruction(instruction).replace("\"", "\\\""));
                label.push_str("\\n");
            }

            // Add jump condition if it exists
            if let Some((condition_var, op)) = block.conditional.clone() {
                let source = if let Some(op) = op {
                    op.to_string()
                } else {
                    "literal".to_string()
                };
                label.push_str(&format!("Branch on {}; from {}", condition_var, source));
                label.push_str("\\n");
            }

            dot_content.push_str(&format!("  {} [label=\"{}\"];\n", idx.index(), label));
        }
        dot_content.push('\n');

        // Create edges
        dot_content.push_str("  // Edges\n");
        for edge_ref in self.graph.edge_references() {
            dot_content.push_str(&format!(
                "  {} -> {} [label=\"{}\"];\n",
                edge_ref.source().index(),
                edge_ref.target().index(),
                edge_ref.weight(),
            ));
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

/// Format an SSA instruction for display in the graph
fn format_instruction(instruction: SsaInstruction) -> String {
    match instruction {
        SsaInstruction::Assign { dest, source } => format!("{} = {}", dest, source),
        SsaInstruction::ArrayRead { dest, arr, index } => format!("{} = {}[{}]", dest, arr, index),
        SsaInstruction::ArrayWrite { arr, index, value } => {
            format!("{}[{}] = {}", arr, index, value)
        }
        SsaInstruction::StringAssign { dest, value } => format!("{} = {}", dest, value),
        SsaInstruction::VariableDef(ssa_variable) => {
            format!("def {}: {}", ssa_variable, ssa_variable.var_type)
        }
        SsaInstruction::ArrayDef { arr, size } => {
            format!("def {}: {}[{}]", arr, arr.var_type, size)
        }
        SsaInstruction::ArgumentDef { var, arg_index } => {
            format!("def arg{} {}: {}", arg_index, var, var.var_type)
        }
        SsaInstruction::BinaryOp {
            dest,
            op,
            left,
            right,
        } => {
            format!("{} = {} {} {}", dest, left, op, right)
        }
        SsaInstruction::Cast { dest, source } => {
            format!("{} = {}({})", dest, dest.var_type, source)
        }
        SsaInstruction::MethodCall {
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
        SsaInstruction::Return(value) => {
            if let Some(val) = value {
                return format!("return {}", val);
            }
            "return void".to_string()
        }
        SsaInstruction::Phi { dest, sources } => {
            let sources_str = sources
                .iter()
                .map(|(block_idx, var)| format!("{}: {}", block_idx, var))
                .collect::<Vec<_>>()
                .join(", ");
            format!("{} = φ({})", dest, sources_str)
        }
        SsaInstruction::ControlDroppedError(method_name) => {
            format!("control dropped error: {}", method_name)
        }
    }
}

impl std::fmt::Display for SsaVariable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.origin {
            CfgVarOrigin::Canonical(name) => {
                if self.sequence_number == usize::MAX {
                    write!(f, "{}_{}_temp", name, self.id)
                } else {
                    write!(f, "{}_{}.{}", name, self.id, self.sequence_number)
                }
            }
            CfgVarOrigin::Temp => {
                if self.sequence_number == usize::MAX {
                    write!(f, "temp{}_temp", self.id)
                } else {
                    write!(f, "temp{}.{}", self.id, self.sequence_number)
                }
            }
            CfgVarOrigin::String => {
                assert_eq!(self.sequence_number, 0);
                write!(f, "format_str_{}", self.id)
            }
            CfgVarOrigin::FalloffErrorMessage(msg_id) => write!(f, "{}", msg_id),
        }
    }
}

impl std::fmt::Display for SsaValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SsaValue::Variable(var) => write!(f, "{}", var),
            SsaValue::Literal(lit) => match lit {
                CfgLiteral::Int(i) => write!(f, "Int({})", i),
                CfgLiteral::Long(l) => write!(f, "Long({})", l),
                CfgLiteral::Bool(b) => write!(f, "Bool({})", b),
                CfgLiteral::String(s) => write!(f, "\"{}\"", s),
            },
        }
    }
}

// Reuse existing implementations for CfgVarType, IrBinaryOperator, and CfgEdgeType
// since they're the same for both CFG and SSA
