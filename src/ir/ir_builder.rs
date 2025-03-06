use std::collections::HashMap;
use crate::ast::types::*;
use crate::ir::types::*;

#[derive(Debug)]
pub enum IrBuilderError {
    DuplicateVariable(String, SourceLocation),
    DuplicateMethod(String, SourceLocation),
    UndefinedVariable(String, SourceLocation),
    UndefinedMethod(String, SourceLocation),
    TypeMismatch {
        expected: IrVarType,
        found: IrVarType,
        location: SourceLocation,
    },
    ArrayIndexNotInteger(SourceLocation),
    NonArrayLength(String, SourceLocation),
    InvalidReturnType {
        expected: IrReturnType,
        found: Option<IrVarType>,
        location: SourceLocation,
    },
    DuplicateImport(String, SourceLocation),
    UndefinedImport(String, SourceLocation),
    InvalidOperation {
        op: AstEqualAssignType,
        type_name: IrVarType,
        location: SourceLocation,
    },
    NonArrayAccess(String, SourceLocation),
    InvalidCast {
        from: IrVarType,
        to: IrVarType,
        location: SourceLocation,
    },
    ArgumentCountMismatch {
        method_name: String,
        expected: usize,
        found: usize,
        location: SourceLocation,
    },
    ArgumentTypeMismatch {
        method_name: String,
        param_name: String,
        expected: IrVarType,
        found: IrVarType,
        location: SourceLocation,
    },
    StringLiteralNotSupported(SourceLocation),
}

pub struct IrBuilder {
    current_method: Option<String>,
}

impl IrBuilder {
    pub fn new() -> Self {
        Self {
            current_method: None,
        }
    }

    pub fn build_program(&mut self, ast: &AstProgram) -> Result<IrProgram, IrBuilderError> {
        // Build global symbol table first
        let mut global_symbols = SymbolTable {
            variables: HashMap::new(),
            methods: HashMap::new(),
            imports: HashMap::new(),
        };

        // Add imports to symbol table
        for import in &ast.imports {
            if global_symbols.imports.insert(import.name.clone(), import.location.clone()).is_some() {
                return Err(IrBuilderError::DuplicateImport(
                    import.name.clone(),
                    import.location.clone(),
                ));
            }
        }

        // Add global variables
        for field in &ast.fields {
            self.add_variables_to_symbol_table(&mut global_symbols.variables, field)?;
        }

        // Add method declarations
        for method in &ast.methods {
            let descriptor = self.build_method_descriptor(method)?;
            if global_symbols.methods.insert(method.name.clone(), descriptor).is_some() {
                return Err(IrBuilderError::DuplicateMethod(
                    method.name.clone(),
                    method.location.clone(),
                ));
            }
        }

        // Convert method definitions
        let mut ir_methods = Vec::new();
        for method in &ast.methods {
            self.current_method = Some(method.name.clone());
            ir_methods.push(self.build_method_def(method, &global_symbols)?);
        }

        Ok(IrProgram {
            global_symbols,
            methods: ir_methods,
        })
    }

    fn build_method_descriptor(&self, method: &AstMethodDef) -> Result<MethodDescriptor, IrBuilderError> {
        let params = method.params
            .iter()
            .map(|param| (param.name.clone(), self.convert_var_type(&param.typ)))
            .collect();

        Ok(MethodDescriptor {
            return_type: self.convert_return_type(&method.return_type),
            params,
            location: method.location.clone(),
        })
    }

    fn build_method_def(
        &mut self,
        method: &AstMethodDef,
        global_symbols: &SymbolTable,
    ) -> Result<IrMethodDef, IrBuilderError> {
        let descriptor = global_symbols.methods
            .get(&method.name)
            .cloned()
            .ok_or_else(|| IrBuilderError::UndefinedMethod(
                method.name.clone(),
                method.location.clone(),
            ))?;

        // Create local symbol table with parameters
        let mut local_symbols = SymbolTable {
            variables: HashMap::new(),
            methods: global_symbols.methods.clone(),
            imports: global_symbols.imports.clone(),
        };

        // Add parameters to local symbol table
        for param in &method.params {
            let var_desc = VariableDescriptor {
                var_type: self.convert_var_type(&param.typ),
                is_array: false,
                array_size: None,
                location: param.location.clone(),
            };
            if local_symbols.variables.insert(param.name.clone(), var_desc).is_some() {
                return Err(IrBuilderError::DuplicateVariable(
                    param.name.clone(),
                    param.location.clone(),
                ));
            }
        }

        let body = self.build_block(&method.body, &global_symbols, &mut local_symbols)?;

        Ok(IrMethodDef {
            name: method.name.clone(),
            descriptor,
            local_symbols,
            body: Box::new(body),
        })
    }

    fn build_block(
        &mut self,
        block: &AstBlock,
        global_symbols: &SymbolTable,
        parent_symbols: &mut SymbolTable,
    ) -> Result<IrBlock, IrBuilderError> {
        let mut local_symbols = SymbolTable {
            variables: parent_symbols.variables.clone(),
            methods: parent_symbols.methods.clone(),
            imports: parent_symbols.imports.clone(),
        };

        // Add local variables to symbol table
        for field in &block.fields {
            self.add_variables_to_symbol_table(&mut local_symbols.variables, field)?;
        }

        // Convert statements
        let mut statements = Vec::new();
        for stmt in &block.statements {
            statements.push(self.build_statement(stmt, global_symbols, &local_symbols)?);
        }

        Ok(IrBlock {
            local_symbols,
            statements,
        })
    }

    fn add_variables_to_symbol_table(
        &self,
        variables: &mut HashMap<String, VariableDescriptor>,
        field: &AstFieldDecl,
    ) -> Result<(), IrBuilderError> {
        for var in &field.vars {
            let array_size = if let Some(size_literal) = &var.array_size {
                match size_literal {
                    AstLiteral::Int { raw_str, .. } => Some(raw_str.parse().unwrap()),
                    _ => return Err(IrBuilderError::ArrayIndexNotInteger(var.location.clone())),
                }
            } else {
                None
            };

            let descriptor = VariableDescriptor {
                var_type: self.convert_var_type(&field.type_name),
                is_array: array_size.is_some(),
                array_size,
                location: var.location.clone(),
            };

            if variables.insert(var.name.clone(), descriptor).is_some() {
                return Err(IrBuilderError::DuplicateVariable(
                    var.name.clone(),
                    var.location.clone(),
                ));
            }
        }
        Ok(())
    }

    fn build_statement(
        &mut self,
        stmt: &AstStatement,
        global_symbols: &SymbolTable,
        local_symbols: &SymbolTable,
    ) -> Result<IrStatement, IrBuilderError> {
        match stmt {
            AstStatement::Assignment(assign) => {
                Ok(IrStatement::Assignment(self.build_assignment(assign, global_symbols, local_symbols)?))
            }
            AstStatement::MethodCall(call) => {
                Ok(IrStatement::MethodCall(self.build_method_call(call, global_symbols, local_symbols)?))
            }
            AstStatement::Return(ret) => {
                Ok(IrStatement::Return(self.build_return(ret, global_symbols, local_symbols)?))
            }
            // Implement other statement conversions...
            _ => todo!("Implement other statement types"),
        }
    }

    fn convert_var_type(&self, ast_type: &AstVarType) -> IrVarType {
        match ast_type {
            AstVarType::Int => IrVarType::Int,
            AstVarType::Long => IrVarType::Long,
            AstVarType::Bool => IrVarType::Bool,
        }
    }

    fn convert_return_type(&self, ast_type: &AstReturnType) -> IrReturnType {
        match ast_type {
            AstReturnType::Int => IrReturnType::Int,
            AstReturnType::Long => IrReturnType::Long,
            AstReturnType::Bool => IrReturnType::Bool,
            AstReturnType::Void => IrReturnType::Void,
        }
    }

    fn build_assignment(
        &self,
        assign: &AstAssignment,
        global_symbols: &SymbolTable,
        local_symbols: &SymbolTable,
    ) -> Result<IrAssignment, IrBuilderError> {
        match assign {
            AstAssignment::EqualAssign { var, op, value } => {
                // Build the target location
                let target = self.build_location(var, global_symbols, local_symbols)?; // currently here
                
                // Build and type check the value expression
                let value = self.build_expression(value, global_symbols, local_symbols)?;
                
                // Get the target type from the location descriptor
                let target_type = match &target {
                    IrLocation::Variable { descriptor, .. } => descriptor.var_type.clone(),
                    IrLocation::Array { descriptor, .. } => descriptor.var_type.clone(),
                };

                // Type check the assignment
                match op {
                    AstEqualAssignType::Equal => {
                        // For simple assignment, just check that types match
                        if target_type != value.get_type() {
                            return Err(IrBuilderError::TypeMismatch {
                                expected: target_type,
                                found: value.get_type(),
                                location: var.get_location().clone(),
                            });
                        }
                    }
                    // For compound assignments, check that the operation is valid for the types
                    AstEqualAssignType::PlusEqual | 
                    AstEqualAssignType::MinusEqual |
                    AstEqualAssignType::TimesEqual |
                    AstEqualAssignType::DivideEqual |
                    AstEqualAssignType::ModuloEqual => {
                        // Only numeric types can use arithmetic operators
                        match target_type {
                            IrVarType::Int | IrVarType::Long => {
                                if !matches!(value.get_type(), IrVarType::Int | IrVarType::Long) {
                                    return Err(IrBuilderError::TypeMismatch {
                                        expected: target_type,
                                        found: value.get_type(),
                                        location: var.get_location().clone(),
                                    });
                                }
                            }
                            IrVarType::Bool => {
                                return Err(IrBuilderError::InvalidOperation {
                                    op: op.clone(),
                                    type_name: target_type,
                                    location: var.get_location().clone(),
                                });
                            }
                        }
                    }
                }

                // For compound assignments, convert them to regular assignments with binary ops
                let value = match op {
                    AstEqualAssignType::Equal => value,
                    _ => {
                        let op = match op {
                            AstEqualAssignType::PlusEqual => IrBinaryOperator::Arithmetic(IrArithmeticOp::Add),
                            AstEqualAssignType::MinusEqual => IrBinaryOperator::Arithmetic(IrArithmeticOp::Subtract),
                            AstEqualAssignType::TimesEqual => IrBinaryOperator::Arithmetic(IrArithmeticOp::Multiply),
                            AstEqualAssignType::DivideEqual => IrBinaryOperator::Arithmetic(IrArithmeticOp::Divide),
                            AstEqualAssignType::ModuloEqual => IrBinaryOperator::Arithmetic(IrArithmeticOp::Modulo),
                            AstEqualAssignType::Equal => unreachable!(),
                        };
                        
                        // Create a binary operation: target op= value  ->  target = target op value
                        Box::new(IrExpression::BinaryOp {
                            op,
                            left: Box::new(self.location_to_expression(&target)?),
                            right: value,
                            resolved_type: target_type.clone(),
                        })
                    }
                };

                Ok(IrAssignment {
                    target,
                    value,
                    resolved_type: target_type,
                })
            }
            AstAssignment::Increment { var, op } => {
                // Build the target location
                let target = self.build_location(var, global_symbols, local_symbols)?;
                
                // Get the target type
                let target_type = match &target {
                    IrLocation::Variable { descriptor, .. } => descriptor.var_type.clone(),
                    IrLocation::Array { descriptor, .. } => descriptor.var_type.clone(),
                };

                // Check that the type supports increment/decrement
                match target_type {
                    IrVarType::Int | IrVarType::Long => (),
                    IrVarType::Bool => {
                        return Err(IrBuilderError::InvalidOperation {
                            op: op.clone(),
                            type_name: target_type,
                            location: var.get_location().clone(),
                        });
                    }
                }

                // Convert increment/decrement to += 1 or -= 1
                let one = Box::new(IrExpression::Literal(IrLiteral {
                    value: IrValue::Int(1),
                    resolved_type: IrVarType::Int,
                }));

                let op = match op {
                    AstIncrementType::Increment => IrBinaryOperator::Arithmetic(IrArithmeticOp::Add),
                    AstIncrementType::Decrement => IrBinaryOperator::Arithmetic(IrArithmeticOp::Subtract),
                };

                Ok(IrAssignment {
                    target,
                    value: Box::new(IrExpression::BinaryOp {
                        op,
                        left: Box::new(self.location_to_expression(&target)?),
                        right: one,
                        resolved_type: target_type.clone(),
                    }),
                    resolved_type: target_type,
                })
            }
        }
    }

    // Helper method to convert an IrLocation to an IrExpression
    fn location_to_expression(&self, location: &IrLocation) -> Result<IrExpression, IrBuilderError> {
        Ok(IrExpression::Location(location.clone()))
    }

    // Implement other conversion methods for expressions, assignments, etc.

    // Add helper method to check if an import exists
    fn check_import(&self, name: &str, symbols: &SymbolTable, location: &SourceLocation) -> Result<(), IrBuilderError> {
        if !symbols.imports.contains_key(name) {
            return Err(IrBuilderError::UndefinedImport(
                name.to_string(),
                location.clone(),
            ));
        }
        Ok(())
    }

    // When building method calls, check if the method is imported
    fn build_method_call(
        &self,
        call: &AstMethodCall,
        global_symbols: &SymbolTable,
        local_symbols: &SymbolTable,
    ) -> Result<IrMethodCall, IrBuilderError> {
        // First check if it's a local/global method
        if let Some(descriptor) = local_symbols.methods.get(&call.name) {
            // Build method call with local method
            return self.build_local_method_call(call, descriptor.clone());
        }
        // TODO: i dont think we need this code lmao
        // If not found locally, check if it's imported
        if local_symbols.imports.contains_key(&call.name) {
            // Build imported method call
            return self.build_imported_method_call(call);
        }

        Err(IrBuilderError::UndefinedMethod(
            call.name.clone(),
            call.location.clone(),
        ))
    }

    fn build_local_method_call(
        &self,
        call: &AstMethodCall,
        descriptor: MethodDescriptor,
    ) -> Result<IrMethodCall, IrBuilderError> {
        // Check that the number of arguments matches the number of parameters
        if call.args.len() != descriptor.params.len() {
            return Err(IrBuilderError::ArgumentCountMismatch {
                method_name: call.name.clone(),
                expected: descriptor.params.len(),
                found: call.args.len(),
                location: call.location.clone(),
            });
        }

        // Convert and type check each argument
        let mut ir_args = Vec::new();
        for (arg, (param_name, expected_type)) in call.args.iter().zip(&descriptor.params) {
            match arg {
                AstArg::Expression(expr) => {
                    let ir_expr = self.build_expression(expr, &SymbolTable::default(), &SymbolTable::default())?;
                    let arg_type = ir_expr.get_type();

                    // Check that argument type matches parameter type exactly (no implicit casting)
                    if arg_type != *expected_type {
                        return Err(IrBuilderError::ArgumentTypeMismatch {
                            method_name: call.name.clone(),
                            param_name: param_name.clone(),
                            expected: expected_type.clone(),
                            found: arg_type,
                            location: call.location.clone(),
                        });
                    }
                    ir_args.push(ir_expr);
                }
                AstArg::StringLiteral { .. } => {
                    return Err(IrBuilderError::StringLiteralNotSupported(call.location.clone()));
                }
            }
        }

        Ok(IrMethodCall {
            name: call.name.clone(),
            args: ir_args,
            descriptor,
            resolved_type: descriptor.return_type,
        })
    }

    fn build_imported_method_call(
        &self,
        call: &AstMethodCall,
    ) -> Result<IrMethodCall, IrBuilderError> {
        // For imported methods, we might want to handle them differently
        // This could involve looking up external method signatures or
        // handling them specially during code generation
        todo!("Implement imported method call handling")
    }

    fn build_location(
        &self,
        location: &AstLocation,
        global_symbols: &SymbolTable,
        local_symbols: &SymbolTable,
    ) -> Result<IrLocation, IrBuilderError> {
        match location {
            AstLocation::Variable { name, location } => {
                // First check local symbols
                if let Some(descriptor) = local_symbols.variables.get(name) {
                    return Ok(IrLocation::Variable {
                        name: name.clone(),
                        descriptor: descriptor.clone(),
                    });
                }
                
                // Then check global symbols
                if let Some(descriptor) = global_symbols.variables.get(name) {
                    return Ok(IrLocation::Variable {
                        name: name.clone(),
                        descriptor: descriptor.clone(),
                    });
                }

                // Variable not found in either scope
                Err(IrBuilderError::UndefinedVariable(
                    name.clone(),
                    location.clone(),
                ))
            }
            AstLocation::Array { name, index, location } => {
                // First check local symbols
                let descriptor = if let Some(descriptor) = local_symbols.variables.get(name) {
                    descriptor
                } else if let Some(descriptor) = global_symbols.variables.get(name) {
                    descriptor
                } else {
                    return Err(IrBuilderError::UndefinedVariable(
                        name.clone(),
                        location.clone(),
                    ));
                };

                // Verify that this is actually an array
                if !descriptor.is_array {
                    return Err(IrBuilderError::NonArrayAccess(
                        name.clone(),
                        location.clone(),
                    ));
                }

                // Build and type check the index expression
                let index_expr = self.build_expression(index, global_symbols, local_symbols)?;
                
                // Verify that the index is an integer type
                match index_expr.get_type() {
                    IrVarType::Int => (),
                    _ => return Err(IrBuilderError::ArrayIndexNotInteger(location.clone())),
                }

                Ok(IrLocation::Array {
                    name: name.clone(),
                    index: index_expr,
                    descriptor: descriptor.clone(),
                })
            }
        }
    }

    fn build_expression(
        &self,
        expr: &AstExpression,
        global_symbols: &SymbolTable,
        local_symbols: &SymbolTable,
    ) -> Result<Box<IrExpression>, IrBuilderError> {
        match expr {
            AstExpression::BinaryOp { op, left, right, location } => {
                let left_expr = self.build_expression(left, global_symbols, local_symbols)?;
                let right_expr = self.build_expression(right, global_symbols, local_symbols)?;
                
                let left_type = left_expr.get_type();
                let right_type = right_expr.get_type();

                // Convert AST operator to IR operator and determine result type
                let (ir_op, resolved_type) = match op {
                    // Arithmetic operators
                    AstBinaryOperator::Plus |
                    AstBinaryOperator::Minus |
                    AstBinaryOperator::Multiply |
                    AstBinaryOperator::Divide |
                    AstBinaryOperator::Modulo => {
                        // Check that both operands are exactly the same numeric type
                        if left_type != right_type {
                            return Err(IrBuilderError::TypeMismatch {
                                expected: left_type,
                                found: right_type,
                                location: location.clone(),
                            });
                        }

                        // Only allow arithmetic on numeric types
                        match left_type {
                            IrVarType::Int | IrVarType::Long => {
                                let ir_op = match op {
                                    AstBinaryOperator::Plus => IrBinaryOperator::Arithmetic(IrArithmeticOp::Add),
                                    AstBinaryOperator::Minus => IrBinaryOperator::Arithmetic(IrArithmeticOp::Subtract),
                                    AstBinaryOperator::Multiply => IrBinaryOperator::Arithmetic(IrArithmeticOp::Multiply),
                                    AstBinaryOperator::Divide => IrBinaryOperator::Arithmetic(IrArithmeticOp::Divide),
                                    AstBinaryOperator::Modulo => IrBinaryOperator::Arithmetic(IrArithmeticOp::Modulo),
                                    _ => unreachable!(),
                                };
                                (ir_op, left_type)
                            }
                            IrVarType::Bool => return Err(IrBuilderError::TypeMismatch {
                                expected: IrVarType::Int,
                                found: IrVarType::Bool,
                                location: location.clone(),
                            }),
                        }
                    }

                    // Comparison operators
                    AstBinaryOperator::LessThan |
                    AstBinaryOperator::LessThanEqualTo |
                    AstBinaryOperator::GreaterThan |
                    AstBinaryOperator::GreaterThanEqualTo |
                    AstBinaryOperator::Equal |
                    AstBinaryOperator::NotEqual => {
                        // Require exact type matches for comparisons
                        if left_type != right_type {
                            return Err(IrBuilderError::TypeMismatch {
                                expected: left_type,
                                found: right_type,
                                location: location.clone(),
                            });
                        }

                        let ir_op = match op {
                            AstBinaryOperator::LessThan => IrBinaryOperator::Comparison(IrComparisonOp::LessThan),
                            AstBinaryOperator::LessThanEqualTo => IrBinaryOperator::Comparison(IrComparisonOp::LessThanEqual),
                            AstBinaryOperator::GreaterThan => IrBinaryOperator::Comparison(IrComparisonOp::GreaterThan),
                            AstBinaryOperator::GreaterThanEqualTo => IrBinaryOperator::Comparison(IrComparisonOp::GreaterThanEqual),
                            AstBinaryOperator::Equal => IrBinaryOperator::Comparison(IrComparisonOp::Equal),
                            AstBinaryOperator::NotEqual => IrBinaryOperator::Comparison(IrComparisonOp::NotEqual),
                            _ => unreachable!(),
                        };
                        (ir_op, IrVarType::Bool)
                    }

                    // Logical operators
                    AstBinaryOperator::LogicalAnd |
                    AstBinaryOperator::LogicalOr => {
                        // Check that both operands are boolean
                        if left_type != IrVarType::Bool || right_type != IrVarType::Bool {
                            return Err(IrBuilderError::TypeMismatch {
                                expected: IrVarType::Bool,
                                found: if left_type != IrVarType::Bool { left_type } else { right_type },
                                location: location.clone(),
                            });
                        }

                        let ir_op = match op {
                            AstBinaryOperator::LogicalAnd => IrBinaryOperator::Logical(IrLogicalOp::And),
                            AstBinaryOperator::LogicalOr => IrBinaryOperator::Logical(IrLogicalOp::Or),
                            _ => unreachable!(),
                        };
                        (ir_op, IrVarType::Bool)
                    }
                };

                Ok(Box::new(IrExpression::BinaryOp {
                    op: ir_op,
                    left: left_expr,
                    right: right_expr,
                    resolved_type,
                }))
            }

            AstExpression::Negation { op, expr, location } => {
                let inner_expr = self.build_expression(expr, global_symbols, local_symbols)?;
                let inner_type = inner_expr.get_type();

                match op {
                    AstNegationType::Numerical => {
                        // Check that operand is numeric
                        match inner_type {
                            IrVarType::Int | IrVarType::Long => {
                                Ok(Box::new(IrExpression::BinaryOp {
                                    op: IrBinaryOperator::Arithmetic(IrArithmeticOp::Subtract),
                                    left: Box::new(IrExpression::Literal(IrLiteral {
                                        value: IrValue::Int(0),
                                        resolved_type: IrVarType::Int,
                                    })),
                                    right: inner_expr,
                                    resolved_type: inner_type,
                                }))
                            }
                            _ => Err(IrBuilderError::TypeMismatch {
                                expected: IrVarType::Int,
                                found: inner_type,
                                location: location.clone(),
                            }),
                        }
                    }
                    AstNegationType::Logical => {
                        // Check that operand is boolean
                        if inner_type != IrVarType::Bool {
                            return Err(IrBuilderError::TypeMismatch {
                                expected: IrVarType::Bool,
                                found: inner_type,
                                location: location.clone(),
                            });
                        }
                        // Convert !x to (x == false)
                        Ok(Box::new(IrExpression::BinaryOp {
                            op: IrBinaryOperator::Comparison(IrComparisonOp::Equal),
                            left: inner_expr,
                            right: Box::new(IrExpression::Literal(IrLiteral {
                                value: IrValue::Bool(false),
                                resolved_type: IrVarType::Bool,
                            })),
                            resolved_type: IrVarType::Bool,
                        }))
                    }
                }
            }

            AstExpression::Literal(lit) => self.build_literal(lit),

            AstExpression::Location(loc) => {
                let ir_loc = self.build_location(loc, global_symbols, local_symbols)?;
                Ok(Box::new(IrExpression::Location(ir_loc)))
            }

            AstExpression::MethodCall(call) => {
                let ir_call = self.build_method_call(call, global_symbols, local_symbols)?;
                Ok(Box::new(IrExpression::MethodCall(ir_call)))
            }

            AstExpression::Length { id, location } => {
                // Check that the identifier refers to an array
                let descriptor = if let Some(desc) = local_symbols.variables.get(id) {
                    desc
                } else if let Some(desc) = global_symbols.variables.get(id) {
                    desc
                } else {
                    return Err(IrBuilderError::UndefinedVariable(
                        id.clone(),
                        location.clone(),
                    ));
                };

                if !descriptor.is_array {
                    return Err(IrBuilderError::NonArrayLength(
                        id.clone(),
                        location.clone(),
                    ));
                }

                Ok(Box::new(IrExpression::Length {
                    array_name: id.clone(),
                    descriptor: descriptor.clone(),
                }))
            }

            AstExpression::Cast { type_name, expr, location } => {
                let inner_expr = self.build_expression(expr, global_symbols, local_symbols)?;
                let from_type = inner_expr.get_type();
                let to_type = match type_name {
                    AstCastType::Int => IrVarType::Int,
                    AstCastType::Long => IrVarType::Long,
                };

                // Validate cast
                match (from_type, to_type) {
                    (IrVarType::Int, IrVarType::Long) |
                    (IrVarType::Long, IrVarType::Int) => {
                        Ok(Box::new(IrExpression::Cast {
                            expr: inner_expr,
                            from_type,
                            to_type,
                        }))
                    }
                    _ => Err(IrBuilderError::InvalidCast {
                        from: from_type,
                        to: to_type,
                        location: location.clone(),
                    }),
                }
            }
        }
    }

    fn build_literal(&self, lit: &AstLiteral) -> Result<Box<IrExpression>, IrBuilderError> {
        let ir_literal = match lit {
            AstLiteral::Int { raw_str, .. } => IrLiteral {
                value: IrValue::Int(raw_str.parse().unwrap()),
                resolved_type: IrVarType::Int,
            },
            AstLiteral::Long { raw_str, .. } => IrLiteral {
                value: IrValue::Long(raw_str.parse().unwrap()),
                resolved_type: IrVarType::Long,
            },
            AstLiteral::Bool { value, .. } => IrLiteral {
                value: IrValue::Bool(matches!(value, AstBoolValue::True)),
                resolved_type: IrVarType::Bool,
            },
            AstLiteral::Char { .. } => todo!("Handle char literals"),
        };

        Ok(Box::new(IrExpression::Literal(ir_literal)))
    }
}

// Add a trait to get the type of an expression
trait TypedExpression {
    fn get_type(&self) -> IrVarType;
}

impl TypedExpression for Box<IrExpression> {
    fn get_type(&self) -> IrVarType {
        match &**self {
            IrExpression::BinaryOp { resolved_type, .. } => resolved_type.clone(),
            IrExpression::Literal(lit) => lit.resolved_type.clone(),
            IrExpression::Location(loc) => match loc {
                IrLocation::Variable { descriptor, .. } => descriptor.var_type.clone(),
                IrLocation::Array { descriptor, .. } => descriptor.var_type.clone(),
            },
            IrExpression::MethodCall(call) => match call.resolved_type {
                IrReturnType::Int => IrVarType::Int,
                IrReturnType::Long => IrVarType::Long,
                IrReturnType::Bool => IrVarType::Bool,
                IrReturnType::Void => panic!("Method call with void return type used in expression"),
            },
            IrExpression::Length { .. } => IrVarType::Int,
            IrExpression::Cast { to_type, .. } => to_type.clone(),
        }
    }
}

// Add Default implementation for SymbolTable
impl Default for SymbolTable {
    fn default() -> Self {
        Self {
            variables: HashMap::new(),
            methods: HashMap::new(),
            imports: HashMap::new(),
        }
    }
}
