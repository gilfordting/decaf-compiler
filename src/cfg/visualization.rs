use std::fs::File;
use std::io::Write;
use std::path::Path;

use super::builder::CfgBuilder;
use super::types::*;
use crate::ir::types::*;

impl CfgBuilder {
    /// Generate a GraphViz DOT file representing the CFG
    pub fn to_graphviz(&self, output_path: &str) -> Result<(), String> {
        let mut dot_content = String::from("digraph CFG {\n");
        dot_content.push_str("  node [shape=box];\n\n");

        // Add legend for loop visualization
        dot_content.push_str("  // Legend for loop visualization\n");
        dot_content.push_str("  subgraph cluster_legend {\n");
        dot_content.push_str("    label=\"Legend\";\n");
        dot_content.push_str("    style=filled;\n");
        dot_content.push_str("    color=lightgrey;\n");
        dot_content.push_str("    \"legend_loop_depth1\" [style=filled, fillcolor=lightpink, label=\"Loop Depth 1\"];\n");
        dot_content.push_str("    \"legend_loop_depth2\" [style=filled, fillcolor=lightsalmon, label=\"Loop Depth 2\"];\n");
        dot_content.push_str("    \"legend_loop_depth3\" [style=filled, fillcolor=orange, label=\"Loop Depth 3+\"];\n");
        dot_content.push_str("    \"legend_loop_header\" [style=filled, fillcolor=lightpink, penwidth=3, label=\"Loop Header\"];\n");
        dot_content.push_str("    \"legend_back_edge_src\" [label=\"Back Edge Source\"];\n");
        dot_content.push_str("    \"legend_back_edge_dst\" [label=\"Back Edge Target\"];\n");
        dot_content.push_str("    \"legend_back_edge_src\" -> \"legend_back_edge_dst\" [color=red, style=dashed, penwidth=2, label=\"back edge\"];\n");
        dot_content.push_str("    \"legend_continue_src\" [label=\"Continue Flow\"];\n");
        dot_content.push_str("    \"legend_continue_dst\" [label=\"Loop Header\"];\n");
        dot_content.push_str("    \"legend_continue_src\" -> \"legend_continue_dst\" [color=blue, penwidth=2, label=\"continue\"];\n");
        dot_content.push_str("  }\n\n");

        // Add method entry points
        dot_content.push_str("  // Method entry points\n");
        for (name, (block_idx, _method_info)) in &self.methods {
            dot_content.push_str(&format!("  \"method_{}\" [shape=ellipse, style=filled, fillcolor=lightblue, label=\"{}\"];\n", block_idx, name));
            dot_content.push_str(&format!("  \"method_{}\" -> {};\n", block_idx, block_idx));
        }
        dot_content.push('\n');

        // Create node for each block
        dot_content.push_str("  // Blocks\n");
        for (idx, block) in &self.processed_blocks {
            // idx is the key in the BTreeMap<usize, CfgBlock>
            // Create label with block content
            let mut label = format!("Block {}", idx);

            // Add loop information
            if block.loop_depth > 0 {
                label.push_str(&format!(
                    " (Loop depth: {}, Loop header: {})",
                    block.loop_depth, block.loop_header
                ));
            }

            label.push_str("\\n");

            let mut all_insts = Vec::new();
            let mut is_first_block = false;
            for (name, block_idx) in self.method_ordered_list.clone() {
                if name == block.method_name && block_idx == *idx {
                    is_first_block = true
                }
            }
            if *idx != 0 && *idx != 1 && is_first_block {
                all_insts = self
                    .method_allocations
                    .get(&block.method_name.clone())
                    .unwrap()
                    .clone();
                all_insts.extend(block.instructions.clone());
            } else {
                all_insts = block.instructions.clone();
            }
            // Add instructions
            for instruction in all_insts {
                label.push_str(&format_instruction(&instruction).replace("\"", "\\\""));
                label.push_str("\\n");
            }

            // Color blocks based on loop information
            let node_style = if block.loop_depth > 0 {
                // Use different colors based on the loop depth
                let color = match block.loop_depth {
                    1 => "lightpink",
                    2 => "lightsalmon",
                    3 => "orange",
                    _ => "red",
                };

                // Highlight loop headers with a different style
                if *idx == block.loop_header {
                    format!(", style=filled, fillcolor={}, penwidth=3", color)
                } else {
                    format!(", style=filled, fillcolor={}", color)
                }
            } else {
                "".to_string()
            };

            dot_content.push_str(&format!(
                "  {} [label=\"{}\"{} ];\n",
                idx, label, node_style
            ));
        }
        dot_content.push('\n');

        // Create edges
        dot_content.push_str("  // Edges\n");
        for (idx, block) in &self.blocks {
            // True edge
            let is_back_edge = block.next_true_block_index < *idx && block.loop_depth > 0;
            let edge_style = if is_back_edge {
                "[label=\"true\", color=red, style=dashed, penwidth=2]"
            } else if block.loop_depth > 0 && block.next_true_block_index == block.loop_header {
                "[label=\"true\", color=blue, penwidth=2]"
            } else {
                "[label=\"true\"]"
            };

            dot_content.push_str(&format!(
                "  {} -> {} {};\n",
                idx, block.next_true_block_index, edge_style
            ));

            // False edge if exists
            if let Some(false_idx) = block.next_false_block_index {
                let is_false_back_edge = false_idx < *idx && block.loop_depth > 0;
                let false_edge_style = if is_false_back_edge {
                    "[label=\"false\", color=red, style=dashed, penwidth=2]"
                } else if block.loop_depth > 0 && false_idx == block.loop_header {
                    "[label=\"false\", color=blue, penwidth=2]"
                } else {
                    "[label=\"false\"]"
                };

                dot_content.push_str(&format!(
                    "  {} -> {} {};\n",
                    idx, false_idx, false_edge_style
                ));
            }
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
fn format_instruction(instruction: &CfgIrInstruction) -> String {
    match instruction {
        CfgIrInstruction::Jump(jump) => {
            format!("Jump to {}", jump.target)
        }
        CfgIrInstruction::JumpConditional(cond_jump) => {
            format!(
                "If {} then goto {} else goto {}",
                cond_jump.variable, cond_jump.true_target, cond_jump.false_target
            )
        }
        CfgIrInstruction::Call(method_call) => {
            let dest_str = match &method_call.dest {
                Some(var) => format!("{} = ", var),
                None => String::new(),
            };

            let args_str = method_call
                .args
                .iter()
                .map(format_arg_value)
                .collect::<Vec<_>>()
                .join(", ");

            format!("{}call {}({})", dest_str, method_call.name, args_str)
        }
        CfgIrInstruction::BinaryOp(binary_op) => {
            format!(
                "{} = {} {} {}",
                binary_op.dest,
                format_arg_value(&binary_op.left),
                format_binary_op(&binary_op.op),
                format_arg_value(&binary_op.right)
            )
        }
        CfgIrInstruction::Assign(assign) => {
            format!("{} = {}", assign.dest, format_arg_value(&assign.source))
        }
        CfgIrInstruction::ArrayRead(array_read) => {
            format!(
                "{} = {}[{}]",
                array_read.dest,
                array_read.array,
                format_arg_value(&array_read.index)
            )
        }
        CfgIrInstruction::ArrayWrite(array_write) => {
            format!(
                "{}[{}] = {}",
                array_write.array,
                format_arg_value(&array_write.index),
                format_arg_value(&array_write.value)
            )
        }
        CfgIrInstruction::AllocVariable(alloc_var) => {
            format!(
                "alloc {} : {}",
                alloc_var.variable,
                format_type(&alloc_var.var_type)
            )
        }
        CfgIrInstruction::AllocArray(alloc_array) => {
            format!(
                "alloc {}[{}] : {}",
                alloc_array.array,
                alloc_array.size,
                format_type(&alloc_array.var_type)
            )
        }
        CfgIrInstruction::Return(ret) => match &ret.value {
            Some(val) => format!("return {}", format_arg_value(val)),
            None => "return void".to_string(),
        },
        CfgIrInstruction::Cast(cast) => {
            format!(
                "{} = ({}) {}",
                cast.dest,
                format_type(&cast.target_type),
                format_arg_value(&cast.source)
            )
        }
        CfgIrInstruction::Exit => "Exit program".to_string(),
        CfgIrInstruction::StringAssign(string_assign) => {
            format!("{} = \"{}\"", string_assign.dest, string_assign.value)
        }
        CfgIrInstruction::Import(import) => {
            format!("import {}", import.name)
        }
        CfgIrInstruction::ControlDroppedError(error) => {
            format!(
                "ERROR: Control flow dropped in method {}",
                error.method_name
            )
        }
        CfgIrInstruction::AllocateArgument(alloc_arg) => {
            format!(
                "alloc arg {} : {} (index {})",
                alloc_arg.dest,
                format_type(&alloc_arg.result_type),
                alloc_arg.arg_index
            )
        }
    }
}

/// Format a CfgIrValue for display
fn format_arg_value(value: &CfgIrValue) -> String {
    match value {
        CfgIrValue::Variable(var) => var.to_string(),
        CfgIrValue::Literal(lit) => format!("{:?}", lit.value),
    }
}

/// Format a type for display
fn format_type(var_type: &IrVarType) -> String {
    match var_type {
        IrVarType::Int => "int".to_string(),
        IrVarType::Long => "long".to_string(),
        IrVarType::Bool => "bool".to_string(),
        IrVarType::None => "void".to_string(),
    }
}

/// Format a binary operator for display
fn format_binary_op(op: &IrBinaryOperator) -> String {
    match op {
        IrBinaryOperator::Arithmetic(arith_op) => match arith_op {
            IrArithmeticOp::Add => "+".to_string(),
            IrArithmeticOp::Subtract => "-".to_string(),
            IrArithmeticOp::Multiply => "*".to_string(),
            IrArithmeticOp::Divide => "/".to_string(),
            IrArithmeticOp::Modulo => "%".to_string(),
        },
        IrBinaryOperator::Comparison(comp_op) => match comp_op {
            IrComparisonOp::LessThan => "<".to_string(),
            IrComparisonOp::LessThanEqual => "<=".to_string(),
            IrComparisonOp::GreaterThan => ">".to_string(),
            IrComparisonOp::GreaterThanEqual => ">=".to_string(),
            IrComparisonOp::Equal => "==".to_string(),
            IrComparisonOp::NotEqual => "!=".to_string(),
        },
        IrBinaryOperator::Logical(log_op) => match log_op {
            IrLogicalOp::And => "&&".to_string(),
            IrLogicalOp::Or => "||".to_string(),
        },
    }
}
