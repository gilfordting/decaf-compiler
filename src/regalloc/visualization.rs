use std::{fmt::Display, fs::File, io::Write, path::Path};

use petgraph::visit::{EdgeRef, IntoNodeReferences};

use crate::ir::types::IrComparisonOp;

use super::types::{SsaRegInstruction, SsaRegProgram, SsaRegValue, SsaRegVariable};

impl Display for SsaRegVariable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self.dest_reg {
            Some(reg) => write!(f, "{}<{:?}>", self.ssa_var, reg),
            None => write!(f, "{}", self.ssa_var),
        }
    }
}

impl Display for SsaRegValue {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SsaRegValue::Variable(var) => write!(f, "{}", var),
            SsaRegValue::Literal(lit) => write!(f, "{}", lit),
        }
    }
}

impl Display for SsaRegInstruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SsaRegInstruction::Spill(var) => write!(f, "spill {}", var),
            SsaRegInstruction::Reload(var) => write!(f, "reload {}", var),
            SsaRegInstruction::Assign { dest, source } => write!(f, "{} = {}", dest, source),
            SsaRegInstruction::ArrayRead { dest, arr, index } => {
                write!(f, "{} = {}[{}]", dest, arr, index)
            }
            SsaRegInstruction::ArrayWrite { arr, index, value } => {
                write!(f, "{}[{}] = {}", arr, index, value)
            }
            SsaRegInstruction::StringAssign { dest, value } => write!(f, "{} = {}", dest, value),
            SsaRegInstruction::VariableDef(var) => {
                write!(f, "def {}: {}", var, var.ssa_var.var_type)
            }
            SsaRegInstruction::ArrayDef { arr, size } => {
                write!(f, "def {}: {}[{}]", arr, arr.var_type, size)
            }
            SsaRegInstruction::ArgumentDef { var, arg_index } => {
                write!(f, "def arg{} {}: {}", arg_index, var, var.ssa_var.var_type)
            }
            SsaRegInstruction::BinaryOp {
                dest,
                op,
                left,
                right,
            } => {
                write!(f, "{} = {} {} {}", dest, left, op, right)
            }
            SsaRegInstruction::Cast { dest, source } => {
                write!(f, "{} = {}({})", dest, dest.ssa_var.var_type, source)
            }
            SsaRegInstruction::MethodCall {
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

                write!(f, "{}call {}({})", dest_str, method_name, args_str)
            }
            SsaRegInstruction::Return(ssa_reg_val) => {
                if let Some(val) = ssa_reg_val {
                    write!(f, "return {}", val)
                } else {
                    write!(f, "return void")
                }
            }
            SsaRegInstruction::ControlDroppedError(method_name) => {
                write!(f, "control dropped error in {}", method_name)
            }
        }
    }
}

impl SsaRegProgram {
    pub fn to_graphviz(&self, output_path: &str) -> Result<(), String> {
        let mut dot_content = String::from("digraph CFG {\n");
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
            // idx is the key in the BTreeMap<usize, CfgBlock>
            // Create label with block content
            let mut label = format!(
                "Block {}: {}",
                idx.index(),
                block.method_name.clone().unwrap_or("global".to_string())
            );
            label.push_str("\\n");
            // Add argument definitions
            for instruction in block.instructions.clone() {
                if let SsaRegInstruction::ArgumentDef { .. } = instruction {
                    label.push_str(&instruction.to_string().replace("\"", "\\\""));
                    label.push_str("\\n");
                }
            }

            // Add variable definitions
            for instruction in block.instructions.clone() {
                if let SsaRegInstruction::VariableDef(_) = instruction {
                    label.push_str(&instruction.to_string().replace("\"", "\\\""));
                    label.push_str("\\n");
                }
            }

            // Add array definitions
            for instruction in block.instructions.clone() {
                if let SsaRegInstruction::ArrayDef { .. } = instruction {
                    label.push_str(&instruction.to_string().replace("\"", "\\\""));
                    label.push_str("\\n");
                }
            }

            // Add remaining instructions
            for instruction in block.instructions.clone() {
                match instruction {
                    SsaRegInstruction::ArgumentDef { .. }
                    | SsaRegInstruction::VariableDef(_)
                    | SsaRegInstruction::ArrayDef { .. } => continue,
                    _ => {
                        label.push_str(&instruction.to_string().replace("\"", "\\\""));
                        label.push_str("\\n");
                        if matches!(instruction, SsaRegInstruction::Return(_)) {
                            break;
                        }
                    }
                }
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

impl std::fmt::Display for IrComparisonOp {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            IrComparisonOp::LessThan => write!(f, "<"),
            IrComparisonOp::LessThanEqual => write!(f, "<="),
            IrComparisonOp::GreaterThan => write!(f, ">"),
            IrComparisonOp::GreaterThanEqual => write!(f, ">="),
            IrComparisonOp::Equal => write!(f, "=="),
            IrComparisonOp::NotEqual => write!(f, "!="),
        }
    }
}
