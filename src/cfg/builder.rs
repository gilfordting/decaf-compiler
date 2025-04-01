use std::collections::{BTreeMap, HashMap};

use super::types::CfgBasicBlock;

pub struct CfgBuilder {
    blocks: BTreeMap<usize, CfgBlock>,
    methods: HashMap<String, usize>, // name -> index of block for beginning of method in program
    current_block: usize,
    break_to: usize,
    continue_to: usize,
    next_temp_id: usize,
}

impl CfgBuilder {
    pub fn new() -> Self {
        Self {
            blocks: BTreeMap::new(),
            methods: HashMap::new(),
            current_block: 0,
            break_to: 0,
            continue_to: 0,
            next_temp_id: 0,
        }
    }

    pub fn build_cfg(&mut self, ir: &IrProgram) -> Result<(), String> {
        // TODO: Implement
        Ok(())
    }

    pub fn program_to_cfg(&mut self, program: &IrProgram) -> Result<(), String> {
        // TODO: Implement
        // parse the program
        // parse the fields in the symbol table
        // add them as declarations?

        // parse the program
        Ok(())
    }

    fn build_cfg_block(&mut self, ir_block: &IrBlock, end_index: usize) -> Result<(), String> {
        let mut block = match self.blocks.get_mut(&self.current_block) {
            Some(block) => block,
            None => return Err(format!("Block with index {} not found", index)),
        };
        for statement in ir_block.statements {
            // make sure we're updating the correct block (current_block may have been changed by statements)
            block = match self.blocks.get_mut(&self.current_block) {
                Some(block) => block,
                None => return Err(format!("Block with index {} not found", index)),
            };
            match statement {
                IrStatement::Assignment(assignment) => {
                    // add assignment to block after linearizing
                    self.add_linearized_assignment(assignment, block);
                }
                IrStatement::MethodCall(method_call) => {
                    // emit method call primitive, making sure right reference is used
                    self.add_method_call(method_call, None);
                }
                IrStatement::IfElse(if_else) => {
                    self.build_if_else_cfg(if_else, block);
                }
                IrStatement::ForLoop(for_loop) => {
                    self.build_for_loop_cfg(for_loop, block);
                }
                IrStatement::WhileLoop(while_loop) => {
                    self.build_while_loop_cfg(while_loop, block);
                }
                IrStatement::Return(return_statement) => {
                    // TODO: Implement
                }
                IrStatement::Break => {
                    self.add_break(block);
                }
                IrStatement::Continue => {
                    self.add_continue(block);
                }   
            }
        }
        block.next_true_block_index = end_index;
        Ok(())
    }
    /*
    fn add_linearized_assignment(&mut self, assignment: &IrAssignment, current_block: &mut CfgBasicBlock) -> Result<(), String> {
        // TODO: Implement
        // need to add all the diff op instructions to types first


        Ok(())
    }

    fn compute_linearized_binary_expression(&self, expression: &IrExpression::BinaryOp, temp_variable: CfgIrLocation::Variable) -> Result<Vec<CfgIrInstruction>, String> {
        // check to see if the left is a location or primitive. if it is not, make a new temp variable storing its linearized result
        // Check if the left side of the expression is a binary operation
        let mut instructions = Vec::new();
        let left_value: CfgIrValue = match expression.left {
            IrExpression::BinaryOp { op, left, right, resolved_type } => {
                let next_temp_variable = CfgIrValue::Variable(format!("t{}", self.next_temp_id), method_call.resolved_type);
                self.next_temp_id += 1;
                let mut additional_instructions = self.compute_linearized_binary_expression(left, next_temp_variable)?;
                instructions.extend(additional_instructions);
                next_temp_variable
            }
            IrExpression::Literal(literal) => {
                CfgIrValue::Literal(literal, literal.resolved_type)
            }
            IrExpression::Location(location) => {
                CfgIrValue::Variable(location.name, location.var_type)
            }
            IrExpression::MethodCall(method_call) => {
                let next_temp_variable = CfgIrValue::Variable(format!("t{}", self.next_temp_id), method_call.resolved_type);
                self.next_temp_id += 1;
                self.add_method_call(&method_call, Some(next_temp_variable));
                next_temp_variable
            }
            IrExpression::Length { array_name, descriptor } => {
                CfgIrValue::Literal(descriptor.array_size, IrVarType::Int)
            }
            IrExpression::Cast { expr, from_type, to_type } => {
                // add a temp variable to store the result of the cast
                let next_temp_variable = CfgIrValue::Variable(format!("t{}", self.next_temp_id), to_type);
                self.next_temp_id += 1;
                instructions.extend(self.compute_instructions_for_expression(expr, next_temp_variable)?);
                next_temp_variable
            }
        };
        Ok(instructions)
    }

    fn compute_instructions_for_expression(&self, expression: &IrExpression, temp_variable: CfgIrValue) -> Result<Vec<CfgIrInstruction>, String> {
        let mut instructions = Vec::new();
        match expression {
            IrExpression::BinaryOp { op, left, right, resolved_type } => {
                instructions.extend(self.compute_linearized_binary_expression(expression, temp_variable)?);
            }
        }
        Ok(instructions)
    }
    */
    fn compute_linearized_binary_expression(
        &mut self,
        expression: &IrBinaryOp,
        result_var: CfgIrValue,
    ) -> Result<Vec<CfgIrInstruction>, String> {
        let mut instructions = Vec::new();
        
        // Linearize left side
        let left_value = self.linearize_subexpression(&expression.left, &mut instructions)?;
        
        // Linearize right side
        let right_value = self.linearize_subexpression(&expression.right, &mut instructions)?;
        
        // Add the binary operation instruction
        instructions.push(CfgIrInstruction::BinaryOp {
            op: expression.op.clone(),
            dest: result_var,
            left: left_value,
            right: right_value,
        });
        
        Ok(instructions)
    }

    fn linearize_subexpression(
        &mut self,
        expr: &IrExpression,
        instructions: &mut Vec<CfgIrInstruction>,
    ) -> Result<CfgIrValue, String> {
        match expr {
            IrExpression::BinaryOp(binary_op) => {
                // Create new temp variable for this subexpression
                let temp_var = CfgIrValue::Variable(
                    format!("t{}", self.next_temp_id),
                    binary_op.resolved_type.clone(),
                );
                self.next_temp_id += 1;
                
                // Recursively linearize the binary operation
                let mut sub_instructions = self.compute_linearized_binary_expression(
                    binary_op,
                    temp_var.clone(),
                )?;
                instructions.extend(sub_instructions);
                Ok(temp_var)
            }
            IrExpression::Literal(literal) => {
                Ok(CfgIrValue::Literal(
                    literal.value.clone(),
                    literal.resolved_type.clone(),
                ))
            }
            IrExpression::Location(location) => {
                Ok(CfgIrValue::Variable(
                    location.name.clone(),
                    location.var_type.clone(),
                ))
            }
            IrExpression::MethodCall(method_call) => {
                let temp_var = CfgIrValue::Variable(
                    format!("t{}", self.next_temp_id),
                    method_call.resolved_type.clone(),
                );
                self.next_temp_id += 1;
                
                // Add method call instruction
                self.add_method_call(method_call, Some(temp_var.clone()))?;
                Ok(temp_var)
            }
            IrExpression::Length { descriptor, .. } => {
                Ok(CfgIrValue::Literal(
                    descriptor.array_size,
                    IrVarType::Int,
                ))
            }
            IrExpression::Cast { expr, to_type, .. } => {
                // Create temp variable for cast result
                let temp_var = CfgIrValue::Variable(
                    format!("t{}", self.next_temp_id),
                    to_type.clone(),
                );
                self.next_temp_id += 1;
                
                // Linearize the expression being cast
                let expr_value = self.linearize_subexpression(expr, instructions)?;
                
                // Add cast instruction
                instructions.push(CfgIrInstruction::Cast {
                    dest: temp_var.clone(),
                    source: expr_value,
                    target_type: to_type.clone(),
                });
                
                Ok(temp_var)
            }
        }
    }

    // TODO: be careful, i think this code gives one too many instructions?
    fn compute_instructions_for_expression(
        &mut self,
        expression: &IrExpression,
        result_var: CfgIrValue,
    ) -> Result<Vec<CfgIrInstruction>, String> {
        let mut instructions = Vec::new();
        
        match expression {
            IrExpression::BinaryOp(binary_op) => {
                instructions.extend(self.compute_linearized_binary_expression(
                    binary_op,
                    result_var,
                )?);
            }
            _ => {
                // For non-binary expressions, just linearize and assign to result
                let value = self.linearize_subexpression(expression, &mut instructions)?;
                instructions.push(CfgIrInstruction::Assign {
                    dest: result_var,
                    source: value,
                });
            }
        }
        
        Ok(instructions)
    }

    fn add_method_call(&mut self, method_call: &IrMethodCall, store_location: Option<CfgIrLocation>) -> Result<(), String> {
        // TODO: Implement
        
        Ok(())
    }

    fn add_break(&mut self, current_block: &mut CfgBasicBlock) -> Result<(), String> {
        let jump = CfgIrJump {
            target: self.break_to,
        };
        current_block.statements.push(CfgIrInstruction::Jump(jump));
        Ok(())
    }

    fn add_continue(&mut self, current_block: &mut CfgBasicBlock) -> Result<(), String> {
        let jump = CfgIrJump {
            target: self.continue_to,
        };
        current_block.statements.push(CfgIrInstruction::Jump(jump));
        Ok(())
    }

    fn build_if_else_cfg(&mut self, if_else: &IrIfElse, current_block: &mut CfgBasicBlock) -> Result<(), String> {
        // need to figure out short circuiting
        // allocate a new block for the short circuiting
        let header_index = *self.blocks.keys().max().unwrap_or(&0) + 1;
        self.blocks.insert(header_index, CfgBlock::BasicBlock(CfgBasicBlock::new()));
        current_block.next_true_block_index = header_index;

        let true_index = header_index + 1;
        self.blocks.insert(true_index, CfgBlock::BasicBlock(CfgBasicBlock::new()));

        let false_index = true_index + 1;
        self.blocks.insert(false_index, CfgBlock::BasicBlock(CfgBasicBlock::new()));

        let after_index = if if_else.else_block.is_some() {
            false_index + 1
        } else {
            false_index
        };
        self.blocks.insert(after_index, CfgBlock::BasicBlock(CfgBasicBlock::new()));

        // construct blocks for the short circuiting
        // call build_short_circuit_cfg thing
        self.build_short_circuit_cfg(&if_else.condition, header_index, true_index, false_index);
        // recursively build cfg for true block
        self.current_block = true_index;
        self.build_cfg_block(&if_else.if_block, after_index)?;

        if let Some(else_block) = if_else.else_block {
            self.current_block = false_index;
            self.build_cfg_block(&else_block, after_index)?;
        }

        // continue building the cfg for the block
        self.current_block = after_index;
        Ok(())
    }

    fn build_while_loop_cfg(&mut self, while_loop: &IrWhileLoop, current_block: &mut CfgBasicBlock) -> Result<(), String> {
        let header_index = *self.blocks.keys().max().unwrap_or(&0) + 1;
        self.blocks.insert(header_index, CfgBlock::BasicBlock(CfgBasicBlock::new()));
        current_block.next_true_block_index = header_index;
        
        let true_index = header_index + 1;
        self.blocks.insert(true_index, CfgBlock::BasicBlock(CfgBasicBlock::new()));

        let after_index = header_index + 2;
        self.blocks.insert(after_index, CfgBlock::BasicBlock(CfgBasicBlock::new()));

        self.build_short_circuit_cfg(&while_loop.condition, header_index, true_index, after_index)?;
        self.current_block = true_index;
        self.build_cfg_block(&while_loop.body, header_index)?;
        self.break_to = after_index;
        self.continue_to = header_index;
        self.current_block = after_index;
        Ok(())
    }

    fn build_for_loop_cfg(&mut self, for_loop: &IrForLoop, current_block: &mut CfgBasicBlock) -> Result<(), String> {
        let header_index = *self.blocks.keys().max().unwrap_or(&0) + 1;
        self.blocks.insert(header_index, CfgBlock::BasicBlock(CfgBasicBlock::new()));
        current_block.next_true_block_index = header_index;
        
        let true_index = header_index + 1;
        self.blocks.insert(true_index, CfgBlock::BasicBlock(CfgBasicBlock::new()));

        let after_index = header_index + 2;
        self.blocks.insert(after_index, CfgBlock::BasicBlock(CfgBasicBlock::new()));

        self.add_linearized_assignment(&for_loop.initial_assignment, current_block)?;
        self.build_short_circuit_cfg(&for_loop.condition, header_index, true_index, after_index)?;

        let update_index = *self.blocks.keys().max().unwrap_or(&0) + 1;
        let mut update_block = CfgBlock::BasicBlock(CfgBasicBlock::new());
        self.add_linearized_assignment(&for_loop.variable_update, &mut update_block)?;
        update_block.next_true_block_index = header_index;
        self.blocks.insert(update_index, update_block);
        
        self.current_block = true_index;
        self.build_cfg_block(&for_loop.body, update_index)?;
        self.current_block = after_index;
        self.break_to = after_index;
        self.continue_to = update_index;
        Ok(())
    }

    fn build_short_circuit_cfg(
        &mut self,
        boolean_expression: &IrExpression,
        header_index: usize,
        true_index: usize,
        false_index: usize,
    ) -> Result<(), String> {
        // First collect all the blocks we need to create
        let mut blocks_to_create = Vec::new();
        self.plan_short_circuit_blocks(
            boolean_expression,
            header_index,
            true_index,
            false_index,
            &mut blocks_to_create,
        )?;

        // Now create all the blocks
        for (index, block) in blocks_to_create {
            self.blocks.insert(index, CfgBlock::BasicBlock(block));
        }

        Ok(())
    }

    fn plan_short_circuit_blocks(
        &mut self,
        boolean_expression: &IrExpression,
        current_index: usize,
        true_index: usize,
        false_index: usize,
        blocks: &mut Vec<(usize, CfgBasicBlock)>,
    ) -> Result<(), String> {
        let mut current_block = CfgBasicBlock::new();

        match boolean_expression {
            IrExpression::BinaryOp(binary_op) => {
                match &binary_op.op {
                    IrBinaryOperator::Logical(logical_op) => {
                        match logical_op {
                            IrLogicalOp::And => {
                                // Create block for right expression
                                let right_expr_index = self.next_temp_id;
                                self.next_temp_id += 1;

                                // Left expression result
                                let temp_var = CfgIrValue::Variable(
                                    format!("t{}", self.next_temp_id),
                                    binary_op.resolved_type.clone(),
                                );
                                self.next_temp_id += 1;

                                // Evaluate left expression
                                current_block.instructions.extend(
                                    self.compute_instructions_for_expression(&binary_op.left, temp_var.clone())?
                                );

                                // Add conditional jump
                                current_block.next_true_block_index = right_expr_index;
                                current_block.next_false_block_index = Some(false_index);
                                blocks.push((current_index, current_block));

                                // Plan right expression block
                                self.plan_short_circuit_blocks(
                                    &binary_op.right,
                                    right_expr_index,
                                    true_index,
                                    false_index,
                                    blocks,
                                )?;
                            },
                            IrLogicalOp::Or => {
                                // Create block for right expression
                                let right_expr_index = self.next_temp_id;
                                self.next_temp_id += 1;

                                // Left expression result
                                let temp_var = CfgIrValue::Variable(
                                    format!("t{}", self.next_temp_id),
                                    binary_op.resolved_type.clone(),
                                );
                                self.next_temp_id += 1;

                                // Evaluate left expression
                                current_block.instructions.extend(
                                    self.compute_instructions_for_expression(&binary_op.left, temp_var.clone())?
                                );

                                // Add conditional jump
                                current_block.next_true_block_index = true_index;
                                current_block.next_false_block_index = Some(right_expr_index);
                                blocks.push((current_index, current_block));

                                // Plan right expression block
                                self.plan_short_circuit_blocks(
                                    &binary_op.right,
                                    right_expr_index,
                                    true_index,
                                    false_index,
                                    blocks,
                                )?;
                            },
                        }
                    },
                    _ => {
                        // Regular binary operation - evaluate and jump based on result
                        let temp_var = CfgIrValue::Variable(
                            format!("t{}", self.next_temp_id),
                            binary_op.resolved_type.clone(),
                        );
                        self.next_temp_id += 1;

                        current_block.instructions.extend(
                            self.compute_instructions_for_expression(boolean_expression, temp_var.clone())?
                        );

                        current_block.instructions.push(CfgIrInstruction::JumpConditional {
                            variable: temp_var.name,
                            true_target: true_index,
                            false_target: false_index,
                        });

                        current_block.next_true_block_index = true_index;
                        current_block.next_false_block_index = Some(false_index);
                        blocks.push((current_index, current_block));
                    }
                }
            },
            _ => {
                // Non-binary expression - evaluate and jump based on result
                let temp_var = CfgIrValue::Variable(
                    format!("t{}", self.next_temp_id),
                    boolean_expression.get_type().clone(),
                );
                self.next_temp_id += 1;

                current_block.instructions.extend(
                    self.compute_instructions_for_expression(boolean_expression, temp_var.clone())?
                );

                current_block.instructions.push(CfgIrInstruction::JumpConditional {
                    variable: temp_var.name,
                    true_target: true_index,
                    false_target: false_index,
                });

                current_block.next_true_block_index = true_index;
                current_block.next_false_block_index = Some(false_index);
                blocks.push((current_index, current_block));
            }
        }

        Ok(())
    }

    /*
    fn build_short_circuit_cfg(&mut self, boolean_expression: &IrExpression, header_index: usize, true_index: usize, false_index: usize) -> Result<(CfgBasicBlock), String> {
        // take a conditional expression, and return a cfg that represents the short circuiting
        // true_index is the index of the block to jump to if expression is true, and false_index is the index of the block to jump to if expression is false
        let mut cfg = CfgBasicBlock::new();
        // Check if the expression is a logical operation (|| or &&)
        match boolean_expression {
            IrExpression::BinaryOp { op, left, right, resolved_type } => {
                match op {
                    IrBinaryOperator::Logical(logical_op) => {
                        match logical_op {
                            IrLogicalOp::And => {
                                // Handle short-circuiting for AND (&&)
                                // TODO: add a temp variable to store the result of the left expression, as well as the jump
                                let right_expr_index = *self.blocks.keys().max().unwrap_or(&0) + 1;
                                self.blocks.insert(right_expr_index, CfgBlock::BasicBlock(CfgBasicBlock::new()));
                                cfg.next_true_block_index = right_expr_index;
                                cfg.next_false_block_index = Some(false_index);
                                self.build_short_circuit_cfg(right, right_expr_index, true_index, false_index)?;
                                println!("Found logical AND operation");
                                // TODO: Implement short-circuit evaluation for AND
                            },
                            IrLogicalOp::Or => {
                                // Handle short-circuiting for OR (||)
                                // TODO: add a temp variable to store the result of the left expression, as well as the jump
                                let right_expr_index = *self.blocks.keys().max().unwrap_or(&0) + 1;
                                self.blocks.insert(right_expr_index, CfgBlock::BasicBlock(CfgBasicBlock::new()));
                                cfg.next_true_block_index = true_index;
                                cfg.next_false_block_index = Some(right_expr_index);
                                self.build_short_circuit_cfg(right, right_expr_index, true_index, false_index)?;
                                println!("Found logical OR operation");
                                // TODO: Implement short-circuit evaluation for OR
                            },
                        }
                    },
                    _ => {
                        // can just have the expression, no short circuiting
                        let temp_var = CfgIrValue::Variable(format!("t{}", self.next_temp_id), resolved_type.clone());
                        self.next_temp_id += 1;
                        cfg.instructions.extend(self.compute_instructions_for_expression(boolean_expression, temp_var)?);
                        cfg.instructions.push(CfgIrInstruction::JumpConditional {
                            variable: temp_var.name,
                            true_target: true_index,
                            false_target: false_index,
                        });
                        cfg.next_true_block_index = true_index;
                        cfg.next_false_block_index = Some(false_index);
                        println!("Expression is not a logical operation");
                    }
                }
            },
            _ => {
                // Not a binary operation
                println!("Expression is not a binary operation");
            }
        }
        self.blocks.insert(header_index, CfgBlock::BasicBlock(cfg));
        Ok(())
    }
    */

}