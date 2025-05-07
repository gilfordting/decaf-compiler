use std::collections::HashMap;

use petgraph::graph::DiGraph;

use crate::cfg::types::CfgVarOrigin;
use crate::ir::types::*;

use super::types::CfgBasicBlock;
use super::types::CfgEdgeType;
use super::types::CfgInstruction;
use super::types::CfgRange;
use super::types::CfgValue;
use super::types::CfgVarType;
use super::types::CfgVariable;

// Converting IrProgram to CFG

pub struct CfgBuilder2 {
    // pub blocks: BTreeMap<usize, CfgBlock>,
    // pub processed_blocks: BTreeMap<usize, CfgBlockProcessed>,
    // pub methods: HashMap<String, (usize, CfgIrMethodInformation)>, // name -> index of block for beginning of method in program
    // pub method_allocations: HashMap<String, Vec<CfgIrInstruction>>, // name -> variables allocated in method
    // pub method_ordered_list: Vec<(String, usize)>, // name -> index of block for beginning of method in program
    // current_block: usize,
    // break_to: usize,
    // continue_to: usize,
    // break_stack: Vec<usize>,
    // continue_stack: Vec<usize>,
    // next_temp_id: usize,
    graph: DiGraph<CfgBasicBlock, CfgEdgeType>,
    temp_counter: usize,
    // temp_version_map: HashMap<CfgVariable, usize>,
    canon_version_map: HashMap<String, usize>,
    format_strings: Vec<String>,
}

impl CfgBuilder2 {
    // TODO: update as needed
    // pub fn new() -> Self {
    //     CfgBuilder2 {
    //         temp_counter: 0,
    //         canon_version_map: HashMap::new(),
    //     }
    // }

    fn next_temp_id(&mut self) -> usize {
        self.temp_counter += 1;
        return self.temp_counter;
    }

    fn next_canon_id(&mut self, var_name: String) -> usize {
        let new_ver_num = self.canon_version_map.get(&var_name).unwrap_or(&0) + 1;
        self.canon_version_map.insert(var_name, new_ver_num);
        new_ver_num
    }

    fn new_temp(&mut self, var_type: CfgVarType) -> CfgVariable {
        CfgVariable::new_temp(var_type, self.next_temp_id())
    }

    // Saves the format string and returns its unique sequence number/index in the list.
    fn save_format_str(&mut self, format_str: String) -> usize {
        self.format_strings.push(format_str);
        self.format_strings.len() - 1
    }

    // If the provided value is already a variable, returns it unwrapped. Otherwise, makes a new temp variable for constants and function returns and moves it in there.
    fn val_to_var(&mut self, val: CfgValue) -> (CfgVariable, Vec<CfgInstruction>) {
        match val.clone() {
            CfgValue::Variable(var) => (var, vec![]),
            CfgValue::Literal(lit) => {
                let dest = self.new_temp(lit.lit_type());
                let move_inst = CfgInstruction::Assign {
                    dest: dest.clone(),
                    source: val,
                };
                (dest, vec![move_inst])
            }
            CfgValue::CallResult(result_type) => {
                let dest = self.new_temp(result_type);
                let use_inst = CfgInstruction::Assign {
                    dest: dest.clone(),
                    source: val,
                };
                (dest, vec![use_inst])
            }
        }
    }

    fn linearize_assignment(&mut self, assignment: IrAssignment) -> Vec<CfgInstruction> {
        match assignment {
            // regular assignment to regular variable
            IrAssignment::EqualAssignment(IrEqualAssignment {
                target:
                    IrLocation::Variable {
                        name,
                        id,
                        descriptor,
                    },
                value,
                resolved_type,
            }) => {
                let dest = CfgVariable {
                    id,
                    var_type: descriptor.var_type.to_cfg_type(),
                    origin: CfgVarOrigin::Canonical(name),
                };
                let (rhs_val, rhs_insts) = self.linearize_expression(*value.clone(), Some(dest));
                return rhs_insts;
            }
            // regular assignment to array position
            IrAssignment::EqualAssignment(IrEqualAssignment {
                target:
                    IrLocation::Array {
                        name,
                        id,
                        index,
                        descriptor,
                    },
                value,
                resolved_type,
            }) => {
                // Evaluate LHS first; store calculated index in temp var
                let (index_val, index_val_insts) = self.linearize_expression(*index.clone(), None);
                let (index_var, index_var_insts) = self.val_to_var(index_val);
                // Next, evaluate the RHS; also store in temp variable
                let (rhs_val, rhs_val_insts) = self.linearize_expression(*value.clone(), None);
                let (rhs_var, rhs_var_insts) = self.val_to_var(rhs_val);
                // Join the two instruction sequences, and have a final ArrayWrite
                let mut instructions = Vec::new();
                instructions.extend(index_val_insts);
                instructions.extend(index_var_insts);
                instructions.extend(rhs_val_insts);
                instructions.extend(rhs_var_insts);
                instructions.push(CfgInstruction::ArrayWrite {
                    arr: CfgVariable {
                        id,
                        var_type: descriptor.var_type.to_cfg_type(),
                        origin: CfgVarOrigin::Canonical(name),
                    },
                    index: index_var,
                    value: rhs_var,
                });
                return instructions;
            }
            IrAssignment::CompoundAssignment(IrCompoundAssignment {
                target:
                    IrLocation::Variable {
                        name,
                        id,
                        descriptor,
                    },
                value,
                operation,
                resolved_type,
            }) => {
                // TODO: DRY CfgVariable construction

                // Make a variable for both assignment and reading
                let var = CfgVariable {
                    id,
                    var_type: descriptor.var_type.to_cfg_type(),
                    origin: CfgVarOrigin::Canonical(name),
                };
                let mut instructions = Vec::new();
                let (rhs_val, rhs_insts) = self.linearize_expression(*value.clone(), None);
                instructions.extend(rhs_insts);
                instructions.push(CfgInstruction::BinaryOp {
                    dest: var.clone(),
                    op: operation,
                    left: var.to_value(),
                    right: rhs_val,
                });
                return instructions;
            }
            IrAssignment::CompoundAssignment(IrCompoundAssignment {
                target:
                    IrLocation::Array {
                        name,
                        id,
                        index,
                        descriptor,
                    },
                value,
                operation,
                resolved_type,
            }) => {
                let mut instructions = Vec::new();

                let result_type = descriptor.var_type.to_cfg_type();
                // Evaluate LHS first; store calculated index in temp var
                let (index_val, index_val_insts) = self.linearize_expression(*index.clone(), None);
                let (index_var, index_var_insts) = self.val_to_var(index_val);
                instructions.extend(index_val_insts);
                instructions.extend(index_var_insts);
                // RHS read gets stored in a temp var
                let rhs_read_var = self.new_temp(result_type.clone());
                instructions.push(CfgInstruction::ArrayRead {
                    dest: rhs_read_var.clone(),
                    arr: CfgVariable {
                        id,
                        var_type: result_type.clone(),
                        origin: CfgVarOrigin::Canonical(name.clone()),
                    },
                    index: index_var.clone(),
                });

                // Next, evaluate the RHS; also store in temp variable
                let (rhs_val, rhs_val_insts) = self.linearize_expression(*value.clone(), None);
                instructions.extend(rhs_val_insts);
                // Make another temp variable and store the binop result in it
                let binop_result_var = self.new_temp(result_type.clone());
                instructions.push(CfgInstruction::BinaryOp {
                    dest: binop_result_var.clone(),
                    op: operation,
                    left: rhs_read_var.to_value(),
                    right: rhs_val,
                });

                // Finally, move binop result from temp var to array, with ArrayWrite

                instructions.push(CfgInstruction::ArrayWrite {
                    arr: CfgVariable {
                        id,
                        var_type: result_type,
                        origin: CfgVarOrigin::Canonical(name),
                    },
                    index: index_var,
                    value: binop_result_var,
                });
                return instructions;
            }
        }
    }

    // Takes in a expression and generates a sequence of linearized instructions that is semantically equivalent to the original, with temporary variables inserted as needed.
    // The first output is the temp variable that will contain the result of this linear chain.
    // The second output is all the instructions that eventually calculate this final variable.
    // If a destination variable is specified, then the last instruction will move the result into the variable, and that same variable is returned for the first output.
    // If not, a new temporary variable will be created and returned in the first output.
    // This also extracts string literals in external method calls into the state of the CfgBuilder.
    fn linearize_expression(
        &mut self,
        expr: IrExpression,
        dest: Option<CfgVariable>,
    ) -> (CfgValue, Vec<CfgInstruction>) {
        if dest.is_some() {
            assert!(
                matches!(dest.clone().unwrap().origin, CfgVarOrigin::Canonical(_)),
                "destination for linearized expression must be a canonical variable, if specified"
            );
            // assert!(!for_method_call, "if destination specified, cannot be for method call -- those arguments get put in temp vars");
        }

        match &expr {
            // Binary expressions and casts contain subexpressions, so we have a recursive call in those cases
            IrExpression::BinaryOp {
                op,
                left,
                right,
                resolved_type,
            } => {
                // Linearize subexpressions for left and right; use the resulting temp vars in this binop level
                let (left_val, left_insts) = self.linearize_expression(*left.clone(), None);
                let (right_val, right_insts) = self.linearize_expression(*right.clone(), None);
                // Make a new temp variable for the result, if unspecified destination
                let result_var = dest.unwrap_or(self.new_temp(resolved_type.to_cfg_type()));
                // Collect all the instructions
                let mut instructions: Vec<CfgInstruction> = left_insts
                    .iter()
                    .chain(right_insts.iter())
                    .cloned()
                    .collect();
                instructions.push(CfgInstruction::BinaryOp {
                    dest: result_var.clone(),
                    op: op.clone(),
                    left: left_val,
                    right: right_val,
                });

                return (result_var.to_value(), instructions);
            }
            IrExpression::Cast {
                expr,
                from_type,
                to_type,
            } => {
                // TODO: if the from type matches the to type, just don't do anything
                let (expr_val, expr_insts) = self.linearize_expression(*expr.clone(), None);
                let target_type = to_type.to_cfg_type();
                let result_var = dest.unwrap_or(self.new_temp(target_type.clone()));
                let mut instructions = expr_insts.clone();
                instructions.push(CfgInstruction::Cast {
                    dest: result_var.clone(),
                    source: expr_val,
                    target_type,
                });
                return (result_var.to_value(), instructions);
            }
            // takes literal, returns it directly
            // string literals get turned into their .data section label -- identified by format_str_{seq_num}
            IrExpression::Literal(literal) => {
                let literal_value = match literal.value.clone() {
                    IrValue::Int(val) => CfgValue::from_int(val),
                    IrValue::Long(val) => CfgValue::from_long(val),
                    IrValue::Bool(val) => CfgValue::from_bool(val),
                    IrValue::String(val) => {
                        // String literals can only be in method calls, not assigned to a canonical variable
                        assert!(dest.is_none());
                        let seq_num = self.save_format_str(val);
                        CfgValue::from_format_str_seq_num(seq_num)
                    }
                };

                if dest.is_none() {
                    return (literal_value, vec![]);
                }
                let result_var = dest.unwrap();
                let inst = CfgInstruction::Assign {
                    dest: result_var.clone(),
                    source: literal_value,
                };
                (result_var.to_value(), vec![inst])
            }
            IrExpression::Location(location) => {
                match location {
                    IrLocation::Variable {
                        name,
                        id,
                        descriptor,
                    } => {
                        let var = CfgVariable {
                            id: id.clone(),
                            var_type: descriptor.var_type.to_cfg_type(),
                            origin: CfgVarOrigin::Canonical(name.clone()),
                        }
                        .to_value();
                        let mut instructions = Vec::new();
                        // If dest is specified, move the variable into the location. Otherwise, just return the variable by itself.
                        if dest.is_none() {
                            return (var, instructions);
                        }
                        let dest = dest.unwrap();
                        instructions.push(CfgInstruction::Assign {
                            dest: dest.clone(),
                            source: var,
                        });
                        return (dest.to_value(), instructions);
                    }
                    IrLocation::Array {
                        name,
                        id: seq_num,
                        index,
                        descriptor,
                    } => {
                        let mut instructions = Vec::new();
                        // Evaluate index expression, move into temp var
                        let (index_val, index_val_insts) =
                            self.linearize_expression(*index.clone(), None);
                        let (index_var, index_var_insts) = self.val_to_var(index_val);
                        instructions.extend(index_val_insts);
                        instructions.extend(index_var_insts);
                        // Prepare variable for result of read
                        let var_type = descriptor.var_type.to_cfg_type();
                        let result_var = dest.unwrap_or(self.new_temp(var_type));

                        // Add an array read instruction
                        instructions.push(CfgInstruction::ArrayRead {
                            dest: result_var.clone(),
                            arr: CfgVariable {
                                id: seq_num.clone(),
                                var_type: descriptor.var_type.to_cfg_type(),
                                origin: CfgVarOrigin::Canonical(name.clone()),
                            },
                            index: index_var,
                        });
                        return (result_var.to_value(), instructions);
                    }
                }
            }
            IrExpression::MethodCall(method_call) => {
                // Method calls can be both statements and expressions.
                let mut instructions = self.linearize_method_call(method_call.clone());
                let return_type = method_call.descriptor.return_type.to_cfg_type();
                let result_var = dest.unwrap_or(self.new_temp(return_type.clone()));
                // For *expressions*, we need to use the result somehow! Do this with a UseCallResult instruction, which ends up as using %rax in codegen.
                instructions.push(CfgInstruction::Assign {
                    dest: result_var.clone(),
                    source: CfgValue::CallResult(return_type),
                });
                (result_var.to_value(), instructions)
            }
            IrExpression::Length {
                array_name,
                descriptor,
            } => {
                // Turn length expressions into int constants, at compile-time
                let size = descriptor.array_size.unwrap();
                let size_val = CfgValue::from_int(size as i32);
                if dest.is_none() {
                    return (size_val, vec![]);
                }
                let dest = dest.unwrap();
                let mut instructions = Vec::new();
                instructions.push(CfgInstruction::Assign {
                    dest: dest.clone(),
                    source: size_val,
                });
                return (dest.to_value(), instructions);
            }
        }
    }

    fn linearize_method_call(&mut self, call_info: IrMethodCall) -> Vec<CfgInstruction> {
        let method_name = call_info.name;
        let args = call_info.args;
        let desc = call_info.descriptor;
        // Process all subexpressions
        assert_eq!(args.len(), desc.params.len(), "Expected IrMethodCall .args field and .params field of method descriptor to be same length");
        let mut instructions = Vec::new();
        let mut arg_vars = Vec::new();

        // Prepare all the arguments
        for (arg_expr, (_, arg_type)) in args.into_iter().zip(desc.params.iter()) {
            // Make a new temp variable to store the argument value in
            let dest = self.new_temp(arg_type.to_cfg_type());
            let (expr_val, expr_insts) = self.linearize_expression(arg_expr, Some(dest.clone()));
            // Add temp variable to list
            if let CfgValue::Variable(var) = expr_val {
                // Assert that the dest variable passed through correctly
                assert_eq!(var, dest);
                arg_vars.push(var);
            } else {
                panic!("destination variable did not pass through correctly")
            }
            // Add instruction to list
            instructions.extend(expr_insts);
        }

        // Call the method
        instructions.push(CfgInstruction::MethodCall {
            method_name,
            args: arg_vars,
        });

        return instructions;
    }

    fn build_block(&mut self, block: IrBlock) -> CfgRange {}

    fn build_for_loop(&mut self, for_loop: IrForLoop) -> CfgRange {}

    fn build_while_loop(&mut self, while_loop: IrWhileLoop) -> CfgRange {}

    fn build_if_else(&mut self, if_else: IrIfElse) -> CfgRange {}
}
