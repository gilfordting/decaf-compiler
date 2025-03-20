use crate::ast::types::*;
use crate::ir::types::*;
use std::collections::HashMap;
use std::fmt;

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
        array_mismatch: bool,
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
        op_type: InvalidOperationType,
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
        array_mismatch: bool,
    },
    StringLiteralNotSupported(SourceLocation),
    MissingMainMethod,
    InvalidMainMethodSignature(SourceLocation),
    UnexpectedReturnValue {
        method_name: String,
        location: SourceLocation,
    },
    MissingReturnValue {
        method_name: String,
        location: SourceLocation,
    },
    BreakOutsideLoop(SourceLocation),
    ContinueOutsideLoop(SourceLocation),
    IntegerOutOfRange {
        value: String,
        typ: IrVarType,
        location: SourceLocation,
    },
    ArrayParamNotSupported {
        method_name: String,
        param_name: String,
        location: SourceLocation,
    },
    VoidMethodInExpression {
        method_name: String,
        location: SourceLocation,
    },
    VariableNotFunction {
        variable_name: String,
        location: SourceLocation,
    },
    ArraySizeNotPositiveInteger(SourceLocation),
}

impl fmt::Display for IrBuilderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IrBuilderError::DuplicateVariable(name, loc) => {
                write!(
                    f,
                    "Error at {}: Duplicate variable declaration '{}'",
                    loc, name
                )
            }
            IrBuilderError::DuplicateMethod(name, loc) => {
                write!(
                    f,
                    "Error at {}: Duplicate method declaration '{}'",
                    loc, name
                )
            }
            IrBuilderError::UndefinedVariable(name, loc) => {
                write!(f, "Error at {}: Undefined variable '{}'", loc, name)
            }
            IrBuilderError::UndefinedMethod(name, loc) => {
                write!(f, "Error at {}: Undefined method '{}'", loc, name)
            }
            IrBuilderError::TypeMismatch {
                expected,
                found,
                location,
                array_mismatch,
            } => {
                write!(
                    f,
                    "Error at {}: Type mismatch, expected '{}' but found '{}{}'",
                    location,
                    expected,
                    found,
                    if *array_mismatch { " array" } else { "" }
                )
            }
            IrBuilderError::ArrayIndexNotInteger(loc) => {
                write!(f, "Error at {}: Array index must be an integer", loc)
            }
            IrBuilderError::NonArrayLength(name, loc) => {
                write!(
                    f,
                    "Error at {}: Cannot get length of non-array variable '{}'",
                    loc, name
                )
            }
            IrBuilderError::InvalidReturnType {
                expected,
                found,
                location,
            } => {
                let found_str = match found {
                    Some(typ) => format!("{}", typ),
                    None => "void".to_string(),
                };
                write!(
                    f,
                    "Error at {}: Invalid return type, expected '{}' but found '{}'",
                    location, expected, found_str
                )
            }
            IrBuilderError::DuplicateImport(name, loc) => {
                write!(f, "Error at {}: Duplicate import '{}'", loc, name)
            }
            IrBuilderError::UndefinedImport(name, loc) => {
                write!(f, "Error at {}: Undefined import '{}'", loc, name)
            }
            IrBuilderError::InvalidOperation {
                op_type,
                type_name,
                location,
            } => {
                write!(
                    f,
                    "Error at {}: Invalid operation '{}' for type '{}'",
                    location, op_type, type_name
                )
            }
            IrBuilderError::NonArrayAccess(name, loc) => {
                write!(
                    f,
                    "Error at {}: Cannot access non-array variable '{}' with index",
                    loc, name
                )
            }
            IrBuilderError::InvalidCast { from, to, location } => {
                write!(
                    f,
                    "Error at {}: Invalid cast from '{}' to '{}'",
                    location, from, to
                )
            }
            IrBuilderError::ArgumentCountMismatch {
                method_name,
                expected,
                found,
                location,
            } => {
                write!(
                    f,
                    "Error at {}: Method '{}' expects {} arguments but found {}",
                    location, method_name, expected, found
                )
            }
            IrBuilderError::ArgumentTypeMismatch {
                method_name,
                param_name,
                expected,
                found,
                location,
                array_mismatch,
            } => {
                write!(
                    f,
                    "Error at {}: Method '{}' parameter '{}' expects type '{}' but found '{}{}'",
                    location,
                    method_name,
                    param_name,
                    expected,
                    found,
                    if *array_mismatch { " array" } else { "" }
                )
            }
            IrBuilderError::StringLiteralNotSupported(loc) => {
                write!(
                    f,
                    "Error at {}: String literals are not supported in this context",
                    loc
                )
            }
            IrBuilderError::MissingMainMethod => {
                write!(f, "Error: Missing 'main' method")
            }
            IrBuilderError::InvalidMainMethodSignature(loc) => {
                write!(
                    f,
                    "Error at {}: 'main' method must have void return type and no parameters",
                    loc
                )
            }
            IrBuilderError::UnexpectedReturnValue {
                method_name,
                location,
            } => {
                write!(
                    f,
                    "Error at {}: Void method '{}' cannot return a value",
                    location, method_name
                )
            }
            IrBuilderError::MissingReturnValue {
                method_name,
                location,
            } => {
                write!(
                    f,
                    "Error at {}: Method '{}' must return a value",
                    location, method_name
                )
            }
            IrBuilderError::BreakOutsideLoop(loc) => {
                write!(f, "Error at {}: 'break' statement outside of loop", loc)
            }
            IrBuilderError::ContinueOutsideLoop(loc) => {
                write!(f, "Error at {}: 'continue' statement outside of loop", loc)
            }
            IrBuilderError::IntegerOutOfRange {
                value,
                typ,
                location,
            } => {
                write!(
                    f,
                    "Error at {}: Integer value '{}' is out of range for type '{}'",
                    location, value, typ
                )
            }
            IrBuilderError::ArrayParamNotSupported {
                method_name,
                param_name,
                location,
            } => {
                write!(
                    f,
                    "Error at {}: Method '{}' parameter '{}' cannot be an array",
                    location, method_name, param_name
                )
            }
            IrBuilderError::VoidMethodInExpression {
                method_name,
                location,
            } => {
                write!(
                    f,
                    "Error at {}: Void method '{}' cannot be used in an expression",
                    location, method_name
                )
            }
            IrBuilderError::VariableNotFunction {
                variable_name,
                location,
            } => {
                write!(
                    f,
                    "Error at {}: Variable '{}' is not a function",
                    location, variable_name
                )
            }
            IrBuilderError::ArraySizeNotPositiveInteger(loc) => {
                write!(f, "Error at {}: Array size must be a positive integer", loc)
            }
        }
    }
}

// We also need to implement Display for InvalidOperationType
impl fmt::Display for InvalidOperationType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            InvalidOperationType::EqualAssign(op) => match op {
                AstEqualAssignType::Equal => write!(f, "="),
                AstEqualAssignType::PlusEqual => write!(f, "+="),
                AstEqualAssignType::MinusEqual => write!(f, "-="),
                AstEqualAssignType::TimesEqual => write!(f, "*="),
                AstEqualAssignType::DivideEqual => write!(f, "/="),
                AstEqualAssignType::ModuloEqual => write!(f, "%="),
            },
            InvalidOperationType::Increment(op) => match op {
                AstIncrementType::Increment => write!(f, "++"),
                AstIncrementType::Decrement => write!(f, "--"),
            },
        }
    }
}

// We also need to implement Display for IrVarType and IrReturnType
impl fmt::Display for IrVarType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IrVarType::Int => write!(f, "int"),
            IrVarType::Long => write!(f, "long"),
            IrVarType::Bool => write!(f, "boolean"),
            IrVarType::None => write!(f, "void"),
        }
    }
}

impl fmt::Display for IrReturnType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IrReturnType::Int => write!(f, "int"),
            IrReturnType::Long => write!(f, "long"),
            IrReturnType::Bool => write!(f, "boolean"),
            IrReturnType::Void => write!(f, "void"),
        }
    }
}

#[derive(Debug)]
pub enum InvalidOperationType {
    EqualAssign(AstEqualAssignType),
    Increment(AstIncrementType),
}

pub struct IrBuilder {
    current_method: Option<String>,
    loop_depth: usize,           // Track how many nested loops we're in
    errors: Vec<IrBuilderError>, // Add a field to collect errors
}

impl IrBuilder {
    pub fn new() -> Self {
        Self {
            current_method: None,
            loop_depth: 0,
            errors: Vec::new(),
        }
    }

    // Helper method to add an error to the collection
    fn add_error(&mut self, error: IrBuilderError) {
        self.errors.push(error);
    }

    // Helper method to collect a result or add its error
    fn collect_result<T>(&mut self, result: Result<T, IrBuilderError>) -> Option<T> {
        match result {
            Ok(value) => Some(value),
            Err(error) => {
                self.add_error(error);
                None
            }
        }
    }

    pub fn build_program(&mut self, ast: &AstProgram) -> Result<IrProgram, Vec<IrBuilderError>> {
        // Build global symbol table first
        let mut global_symbols = SymbolTable::new();
        println!("Building global symbol table");

        // Add imports
        for import in &ast.imports {
            if let Some(_) = global_symbols
                .symbols
                .insert(import.name.clone(), Symbol::Import(import.location.clone()))
            {
                self.add_error(IrBuilderError::DuplicateImport(
                    import.name.clone(),
                    import.location.clone(),
                ))
            }
        }

        // Add global variables
        for field in &ast.fields {
            if let Err(error) =
                self.add_variables_to_symbol_table(&mut global_symbols.symbols, field)
            {
                self.add_error(error);
            }
        }

        // Process methods in a single pass - this prevents forward referencing
        let mut ir_methods = Vec::new();
        println!("Processing methods in a single pass");

        // Create a clone of the global symbol table that will be updated as we process each method
        let mut current_symbols = global_symbols.clone();

        for method in &ast.methods {
            // Build the method descriptor
            match self.build_method_descriptor(method) {
                Ok(descriptor) => {
                    // Check for duplicate method
                    if current_symbols.symbols.contains_key(&method.name) {
                        self.add_error(IrBuilderError::DuplicateMethod(
                            method.name.clone(),
                            method.location.clone(),
                        ));
                        continue; // Skip this method if duplicate
                    }

                    // Add the method descriptor to the current symbol table
                    current_symbols
                        .symbols
                        .insert(method.name.clone(), Symbol::Method(descriptor.clone()));

                    // Also add to the global symbol table for the final program
                    global_symbols
                        .symbols
                        .insert(method.name.clone(), Symbol::Method(descriptor));

                    // Now build the method body using the current symbol table
                    self.current_method = Some(method.name.clone());
                    // Store the result in a local variable first to avoid multiple mutable borrows
                    let method_result = self.build_method_def(method, &current_symbols);
                    if let Some(method_def) = self.collect_result(method_result) {
                        ir_methods.push(method_def);
                    }
                }
                Err(error) => {
                    self.add_error(error);
                    // Skip this method if descriptor building failed
                }
            }
        }

        // Check for main method with correct signature
        let mut has_main = false;
        if let Some(symbol) = global_symbols.symbols.get("main") {
            if let Symbol::Method(descriptor) = symbol {
                if descriptor.return_type != IrReturnType::Void || !descriptor.params.is_empty() {
                    self.add_error(IrBuilderError::InvalidMainMethodSignature(
                        descriptor.location.clone(),
                    ));
                } else {
                    has_main = true;
                }
            }
        }

        if !has_main {
            self.add_error(IrBuilderError::MissingMainMethod);
        }

        // Return all collected errors or the program
        if self.errors.is_empty() {
            Ok(IrProgram {
                global_symbols,
                methods: ir_methods,
            })
        } else {
            Err(std::mem::take(&mut self.errors))
        }
    }

    fn build_method_descriptor(
        &self,
        method: &AstMethodDef,
    ) -> Result<MethodDescriptor, IrBuilderError> {
        println!("Building method descriptor for '{}'", method.name);
        let params = method
            .params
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
        println!("Building method definition for '{}'", method.name);

        // Get method descriptor
        let descriptor = match global_symbols.symbols.get(&method.name) {
            Some(Symbol::Method(description)) => description.clone(),
            _ => {
                return Err(IrBuilderError::UndefinedMethod(
                    method.name.clone(),
                    method.location.clone(),
                ))
            }
        };

        // Create local symbol table with parameters and method descriptor variables
        let mut local_symbols = SymbolTable::new();
        local_symbols.parent = Some(Box::new(global_symbols.clone()));

        // Add parameters to local symbol table
        for param in &method.params {
            // Check for duplicate parameters in the current scope
            if local_symbols.symbols.contains_key(&param.name) {
                return Err(IrBuilderError::DuplicateVariable(
                    param.name.clone(),
                    param.location.clone(),
                ));
            }

            let var_desc = VariableDescriptor {
                var_type: self.convert_var_type(&param.typ),
                is_array: false,
                array_size: None,
                location: param.location.clone(),
            };

            local_symbols
                .symbols
                .insert(param.name.clone(), Symbol::Variable(var_desc));
        }

        // Build the method body, collecting any errors
        let body = match self.build_block(&method.body, global_symbols, Some(local_symbols.clone()))
        {
            Ok(body) => body,
            Err(error) => {
                self.add_error(error);
                // Create an empty block as a fallback
                IrBlock {
                    local_symbols: local_symbols.clone(),
                    statements: Vec::new(),
                }
            }
        };

        Ok(IrMethodDef {
            name: method.name.clone(),
            descriptor: descriptor.clone(),
            local_symbols,
            body: Box::new(body),
        })
    }

    fn build_block(
        &mut self,
        block: &AstBlock,
        parent_symbols: &SymbolTable,
        // Make clone_symbols optional with a default value of None
        clone_symbols: Option<SymbolTable>,
    ) -> Result<IrBlock, IrBuilderError> {
        // Create a new symbol table for this block
        let mut local_symbols = SymbolTable::new();
        local_symbols.parent = Some(Box::new(parent_symbols.clone()));

        if let Some(clone_symbols) = clone_symbols {
            local_symbols.symbols.extend(clone_symbols.symbols);
        }

        // Add local variables to symbol table
        for field in &block.fields {
            if let Err(error) =
                self.add_variables_to_symbol_table(&mut local_symbols.symbols, field)
            {
                self.add_error(error);
                // Continue processing other fields
            }
        }

        // Convert statements, continuing after errors
        let mut statements = Vec::new();
        for stmt in &block.statements {
            match self.build_statement(stmt, &local_symbols) {
                Ok(ir_stmt) => statements.push(ir_stmt),
                Err(error) => {
                    self.add_error(error);
                    // Skip this statement and continue with the next one
                }
            }
        }

        Ok(IrBlock {
            local_symbols,
            statements,
        })
    }

    fn add_variables_to_symbol_table(
        &self,
        symbols: &mut HashMap<String, Symbol>,
        field: &AstFieldDecl,
    ) -> Result<(), IrBuilderError> {
        for var in &field.vars {
            if symbols.contains_key(&var.name) {
                return Err(IrBuilderError::DuplicateVariable(
                    var.name.clone(),
                    var.location.clone(),
                ));
            }

            let array_size = if let Some(size_literal) = &var.array_size {
                match size_literal {
                    AstLiteral::Int { raw_str, location } => {
                        // Use the helper function to check bounds
                        match self.check_int_bounds(raw_str, false, location)? {
                            IrValue::Int(size) => {
                                if size <= 0 {
                                    return Err(IrBuilderError::ArraySizeNotPositiveInteger(
                                        location.clone(),
                                    ));
                                }
                                Some(size as usize)
                            }
                            _ => unreachable!(),
                        }
                    }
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

            symbols.insert(var.name.clone(), Symbol::Variable(descriptor));
        }
        Ok(())
    }

    fn build_statement(
        &mut self,
        stmt: &AstStatement,
        local_symbols: &SymbolTable,
    ) -> Result<IrStatement, IrBuilderError> {
        match stmt {
            AstStatement::Assignment(assign) => Ok(IrStatement::Assignment(
                self.build_assignment(assign, local_symbols)?,
            )),
            AstStatement::MethodCall(call) => {
                // Debug print for method calls
                println!("Building method call: {} at {:?}", call.name, call.location);

                // Check if any arguments are variables
                for (i, arg) in call.args.iter().enumerate() {
                    if let AstArg::Expression(AstExpression::Location(AstLocation::Variable {
                        name,
                        location,
                    })) = arg
                    {
                        println!("  Arg {}: Variable '{}' at {:?}", i, name, location);
                    }
                }

                Ok(IrStatement::MethodCall(
                    self.build_method_call(call, local_symbols)?,
                ))
            }
            AstStatement::Return(ret) => {
                println!(
                    "Building return for method: {}",
                    self.current_method.clone().unwrap()
                );
                Ok(IrStatement::Return(self.build_return(ret, local_symbols)?))
            }
            AstStatement::Break(location) => {
                if self.loop_depth == 0 {
                    return Err(IrBuilderError::BreakOutsideLoop(location.clone()));
                }
                Ok(IrStatement::Break)
            }
            AstStatement::Continue(location) => {
                if self.loop_depth == 0 {
                    return Err(IrBuilderError::ContinueOutsideLoop(location.clone()));
                }
                Ok(IrStatement::Continue)
            }
            AstStatement::ForLoop(for_loop) => {
                self.enter_loop();
                let result = self.build_for_loop(for_loop, local_symbols)?;
                self.exit_loop();
                Ok(IrStatement::ForLoop(result))
            }
            AstStatement::WhileLoop(while_loop) => {
                self.enter_loop();
                let result = self.build_while_loop(while_loop, local_symbols)?;
                self.exit_loop();
                Ok(IrStatement::WhileLoop(result))
            }
            AstStatement::IfElse(if_else) => {
                println!("Building if-else at {:?}", if_else.location);
                println!("  Condition: {:?}", if_else.condition);

                // Check variables in condition
                self.debug_check_variables_in_expression(&if_else.condition, local_symbols);

                Ok(IrStatement::IfElse(
                    self.build_if_else(if_else, local_symbols)?,
                ))
            }
            // Implement other statement conversions...
            _ => todo!("Implement other statement types"),
        }
    }

    // Helper method to debug variable lookups in expressions

    fn debug_check_variables_in_expression(
        &self,
        expr: &AstExpression,
        local_symbols: &SymbolTable,
    ) {
        match expr {
            AstExpression::Location(AstLocation::Variable { name, location }) => {
                println!("    Variable '{}' at {:?}", name, location);
            }
            AstExpression::BinaryOp { left, right, .. } => {
                println!("    Binary op");
                self.debug_check_variables_in_expression(left, local_symbols);
                self.debug_check_variables_in_expression(right, local_symbols);
            }
            AstExpression::MethodCall(call) => {
                println!("    Method call: {}", call.name);
                for (i, arg) in call.args.iter().enumerate() {
                    if let AstArg::Expression(expr) = arg {
                        println!("      Arg {}", i);
                        self.debug_check_variables_in_expression(expr, local_symbols);
                    }
                }
            }
            _ => {
                println!("    Other expression type: {:?}", expr);
            }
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
        local_symbols: &SymbolTable,
    ) -> Result<IrAssignment, IrBuilderError> {
        match assign {
            AstAssignment::EqualAssign { var, op, value } => {
                // Build the target location
                let target = self.build_location(var, local_symbols)?;

                // Check if we're trying to assign to an array variable without an index
                if let IrLocation::Variable { name, descriptor } = &target {
                    if descriptor.is_array {
                        return Err(IrBuilderError::NonArrayAccess(
                            name.clone(),
                            var.get_location().clone(),
                        ));
                    }
                }

                // Build and type check the value expression
                let value = self.build_expression(value, local_symbols)?;

                // Get the target type from the location descriptor
                let target_type = match &target {
                    IrLocation::Variable { descriptor, .. } => descriptor.var_type.clone(),
                    IrLocation::Array { descriptor, .. } => descriptor.var_type.clone(),
                };

                // Check if the value is an array variable (for all assignment types)
                if let IrExpression::Location(IrLocation::Variable { name, descriptor }) =
                    value.as_ref()
                {
                    if descriptor.is_array {
                        return Err(IrBuilderError::TypeMismatch {
                            expected: target_type,
                            found: value.get_type(),
                            location: var.get_location().clone(),
                            array_mismatch: true,
                        });
                    }
                }

                // Type check the assignment
                match op {
                    AstEqualAssignType::Equal
                    | AstEqualAssignType::PlusEqual
                    | AstEqualAssignType::MinusEqual
                    | AstEqualAssignType::TimesEqual
                    | AstEqualAssignType::DivideEqual
                    | AstEqualAssignType::ModuloEqual => {
                        // For all assignments, check that types match exactly
                        if target_type != value.get_type() {
                            return Err(IrBuilderError::TypeMismatch {
                                expected: target_type,
                                found: value.get_type(),
                                location: var.get_location().clone(),
                                array_mismatch: false,
                            });
                        }

                        // For compound assignments, additionally check that the operation is valid
                        if matches!(
                            op,
                            AstEqualAssignType::PlusEqual
                                | AstEqualAssignType::MinusEqual
                                | AstEqualAssignType::TimesEqual
                                | AstEqualAssignType::DivideEqual
                                | AstEqualAssignType::ModuloEqual
                        ) {
                            match target_type {
                                IrVarType::Int | IrVarType::Long => {
                                    // Already checked types match above
                                }
                                IrVarType::Bool | IrVarType::None => {
                                    return Err(IrBuilderError::InvalidOperation {
                                        op_type: InvalidOperationType::EqualAssign(op.clone()),
                                        type_name: target_type,
                                        location: var.get_location().clone(),
                                    });
                                }
                            }
                        }
                    }
                }

                // For compound assignments, convert them to regular assignments with binary ops
                if matches!(op, AstEqualAssignType::Equal) {
                    // Simple assignment
                    Ok(IrAssignment {
                        target,
                        value,
                        resolved_type: target_type,
                    })
                } else {
                    // Compound assignment
                    let op = match op {
                        AstEqualAssignType::PlusEqual => {
                            IrBinaryOperator::Arithmetic(IrArithmeticOp::Add)
                        }
                        AstEqualAssignType::MinusEqual => {
                            IrBinaryOperator::Arithmetic(IrArithmeticOp::Subtract)
                        }
                        AstEqualAssignType::TimesEqual => {
                            IrBinaryOperator::Arithmetic(IrArithmeticOp::Multiply)
                        }
                        AstEqualAssignType::DivideEqual => {
                            IrBinaryOperator::Arithmetic(IrArithmeticOp::Divide)
                        }
                        AstEqualAssignType::ModuloEqual => {
                            IrBinaryOperator::Arithmetic(IrArithmeticOp::Modulo)
                        }
                        AstEqualAssignType::Equal => unreachable!(),
                    };

                    let target_clone = target.clone();
                    Ok(IrAssignment {
                        target,
                        value: Box::new(IrExpression::BinaryOp {
                            op,
                            left: Box::new(self.location_to_expression(&target_clone)?),
                            right: value,
                            resolved_type: target_type.clone(),
                        }),
                        resolved_type: target_type,
                    })
                }
            }
            AstAssignment::Increment { var, op } => {
                // Build the target location
                let target = self.build_location(var, local_symbols)?;

                // Check if we're trying to increment an array variable (but allow array element access)
                if let IrLocation::Variable { name, descriptor } = &target {
                    if descriptor.is_array {
                        return Err(IrBuilderError::InvalidOperation {
                            op_type: InvalidOperationType::Increment(op.clone()),
                            type_name: descriptor.var_type.clone(),
                            location: var.get_location().clone(),
                        });
                    }
                }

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
                            op_type: InvalidOperationType::Increment(op.clone()),
                            type_name: target_type,
                            location: var.get_location().clone(),
                        });
                    }
                    IrVarType::None => {
                        return Err(IrBuilderError::InvalidOperation {
                            op_type: InvalidOperationType::Increment(op.clone()),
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
                    AstIncrementType::Increment => {
                        IrBinaryOperator::Arithmetic(IrArithmeticOp::Add)
                    }
                    AstIncrementType::Decrement => {
                        IrBinaryOperator::Arithmetic(IrArithmeticOp::Subtract)
                    }
                };

                let target_clone = target.clone();
                Ok(IrAssignment {
                    target,
                    value: Box::new(IrExpression::BinaryOp {
                        op,
                        left: Box::new(self.location_to_expression(&target_clone)?),
                        right: one,
                        resolved_type: target_type.clone(),
                    }),
                    resolved_type: target_type,
                })
            }
        }
    }

    // Helper method to convert an IrLocation to an IrExpression
    fn location_to_expression(
        &self,
        location: &IrLocation,
    ) -> Result<IrExpression, IrBuilderError> {
        match location {
            IrLocation::Variable { name, descriptor } => {
                Ok(IrExpression::Location(IrLocation::Variable {
                    name: name.clone(),
                    descriptor: descriptor.clone(),
                }))
            }
            IrLocation::Array {
                name,
                index,
                descriptor,
            } => Ok(IrExpression::Location(IrLocation::Array {
                name: name.clone(),
                index: index.clone(),
                descriptor: descriptor.clone(),
            })),
        }
    }

    // Implement other conversion methods for expressions, assignments, etc.

    // Add helper method to check if an import exists
    fn check_import(
        &self,
        name: &str,
        symbols: &SymbolTable,
        location: &SourceLocation,
    ) -> Result<(), IrBuilderError> {
        if !symbols.symbols.contains_key(name) {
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
        local_symbols: &SymbolTable,
    ) -> Result<IrMethodCall, IrBuilderError> {
        println!("In build_method_call: {} at {:?}", call.name, call.location);

        if local_symbols.symbols.contains_key(&call.name) {
            return Err(IrBuilderError::VariableNotFunction {
                variable_name: call.name.clone(),
                location: call.location.clone(),
            });
        }

        // First check if it's a local/global method
        if let Some(symbol) = local_symbols.lookup_symbol(&call.name) {
            println!("  Found as local method");
            // Build method call with local method
            match symbol {
                Symbol::Method(method) => {
                    return self.build_local_method_call(call, method.clone(), local_symbols);
                }
                Symbol::Import(location) => {
                    return self.build_imported_method_call(call, local_symbols);
                }
                Symbol::Variable(_) => {
                    return Err(IrBuilderError::VariableNotFunction {
                        variable_name: call.name.clone(),
                        location: call.location.clone(),
                    });
                }
            }
        }

        println!("  Method not found: {}", call.name);
        Err(IrBuilderError::UndefinedMethod(
            call.name.clone(),
            call.location.clone(),
        ))
    }

    fn build_local_method_call(
        &self,
        call: &AstMethodCall,
        descriptor: MethodDescriptor,
        local_symbols: &SymbolTable,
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

        // Save the return type before we move descriptor
        let return_type = descriptor.return_type.clone();

        // Convert and type check each argument
        let mut ir_args = Vec::new();
        for (arg, (param_name, expected_type)) in call.args.iter().zip(&descriptor.params) {
            match arg {
                AstArg::StringLiteral { location, .. } => {
                    return Err(IrBuilderError::StringLiteralNotSupported(location.clone()));
                }
                AstArg::Expression(expr) => {
                    // Check if the expression is a direct reference to an array variable
                    if let AstExpression::Location(AstLocation::Variable { name, location }) = expr
                    {
                        // Only check simple variable references, not array indexing
                        let ir_expr = self.build_expression(expr, local_symbols)?;
                        if let IrExpression::Location(IrLocation::Variable { descriptor, .. }) =
                            ir_expr.as_ref()
                        {
                            if descriptor.is_array {
                                return Err(IrBuilderError::ArrayParamNotSupported {
                                    method_name: call.name.clone(),
                                    param_name: param_name.clone(),
                                    location: location.clone(),
                                });
                            }
                        }
                        // Unbox the expression before adding to ir_args
                        ir_args.push(*ir_expr);
                    } else {
                        // For all other expressions (including array indexing), just do normal type checking
                        let ir_expr = self.build_expression(expr, local_symbols)?;
                        let arg_type = ir_expr.get_type();
                        let is_array_mismatch = matches!(ir_expr.as_ref(), IrExpression::Location(IrLocation::Variable { descriptor, .. }) if descriptor.is_array);

                        if arg_type != *expected_type || is_array_mismatch {
                            return Err(IrBuilderError::ArgumentTypeMismatch {
                                method_name: call.name.clone(),
                                param_name: param_name.clone(),
                                expected: expected_type.clone(),
                                found: arg_type,
                                location: call.location.clone(),
                                array_mismatch: is_array_mismatch,
                            });
                        }
                        // Now you can safely move out of ir_expr
                        ir_args.push(*ir_expr);
                    }
                }
            }
        }

        Ok(IrMethodCall {
            name: call.name.clone(),
            args: ir_args,
            descriptor,
            resolved_type: return_type,
        })
    }

    fn build_imported_method_call(
        &self,
        call: &AstMethodCall,
        local_symbols: &SymbolTable,
    ) -> Result<IrMethodCall, IrBuilderError> {
        // Create a basic method descriptor for the imported method
        let descriptor = MethodDescriptor {
            return_type: IrReturnType::Int,
            params: Vec::new(),
            location: call.location.clone(),
        };

        // Process arguments - just check that variables exist and literals are valid
        let mut ir_args = Vec::new();
        for arg in &call.args {
            match arg {
                AstArg::StringLiteral { raw_str, location } => {
                    // String literals are allowed for imported methods
                    ir_args.push(IrExpression::Literal(IrLiteral {
                        value: IrValue::String(raw_str.clone()),
                        resolved_type: IrVarType::None, // String literals don't have a Decaf type
                    }));
                }
                AstArg::Expression(expr) => {
                    match expr {
                        AstExpression::Location(loc) => {
                            // Check that the variable exists
                            match loc {
                                AstLocation::Variable { name, location } => {
                                    // Use lookup_variable to check in all parent scopes
                                    if let Some(Symbol::Variable(descriptor)) =
                                        local_symbols.lookup_symbol(name)
                                    {
                                        continue;
                                    } else {
                                        return Err(IrBuilderError::UndefinedVariable(
                                            name.clone(),
                                            location.clone(),
                                        ));
                                    }

                                    // Variable exists, build the expression
                                    let ir_expr = self.build_expression(expr, local_symbols)?;
                                    ir_args.push(*ir_expr);
                                }
                                AstLocation::Array {
                                    name,
                                    index,
                                    location,
                                } => {
                                    // Use lookup_variable to check in all parent scopes
                                    if let Some(Symbol::Variable(descriptor)) =
                                        local_symbols.lookup_symbol(name)
                                    {
                                        continue;
                                    } else {
                                        return Err(IrBuilderError::UndefinedVariable(
                                            name.clone(),
                                            location.clone(),
                                        ));
                                    }
                                    // Check that the index is valid
                                    let _ = self.build_expression(index, local_symbols)?;
                                    // Array and index are valid, build the expression
                                    let ir_expr = self.build_expression(expr, local_symbols)?;
                                    ir_args.push(*ir_expr);
                                }
                            }
                        }
                        AstExpression::Literal(lit) => {
                            // Just validate the literal
                            let ir_literal = self.build_literal(lit)?;
                            ir_args.push(IrExpression::Literal(ir_literal));
                        }
                        // For other expression types, just build and validate them
                        _ => {
                            let ir_expr = self.build_expression(expr, local_symbols)?;
                            ir_args.push(*ir_expr);
                        }
                    }
                }
            }
        }

        Ok(IrMethodCall {
            name: call.name.clone(),
            args: ir_args,
            descriptor,
            resolved_type: IrReturnType::Int,
        })
    }

    fn build_location(
        &self,
        location: &AstLocation,
        local_symbols: &SymbolTable,
    ) -> Result<IrLocation, IrBuilderError> {
        match location {
            AstLocation::Variable { name, location } => {
                // First check local symbols with shadowing
                if let Some(symbol) = local_symbols.lookup_symbol(name) {
                    match symbol {
                        Symbol::Variable(descriptor) => {
                            return Ok(IrLocation::Variable {
                                name: name.clone(),
                                descriptor: descriptor.clone(),
                            });
                        }
                        _ => {
                            return Err(IrBuilderError::UndefinedVariable(
                                name.clone(),
                                location.clone(),
                            ));
                        }
                    }
                }

                // Variable not found in either scope
                Err(IrBuilderError::UndefinedVariable(
                    name.clone(),
                    location.clone(),
                ))
            }
            AstLocation::Array {
                name,
                index,
                location,
            } => {
                // First look up the variable with shadowing
                let descriptor =
                    if let Some(Symbol::Variable(descriptor)) = local_symbols.lookup_symbol(name) {
                        descriptor
                    } else {
                        return Err(IrBuilderError::UndefinedVariable(
                            name.clone(),
                            location.clone(),
                        ));
                    };

                // Check (a): verify that this is an array variable
                if !descriptor.is_array {
                    return Err(IrBuilderError::NonArrayAccess(
                        name.clone(),
                        location.clone(),
                    ));
                }

                // Build and check (b): verify index expression is int type
                let index_expr = self.build_expression(index, local_symbols)?;
                if index_expr.get_type() != IrVarType::Int {
                    return Err(IrBuilderError::ArrayIndexNotInteger(location.clone()));
                }

                // Check if index expression is an array
                if matches!(&*index_expr, IrExpression::Location(IrLocation::Variable { descriptor, .. }) if descriptor.is_array)
                {
                    return Err(IrBuilderError::ArrayParamNotSupported {
                        method_name: self.current_method.clone().unwrap(),
                        param_name: name.clone(),
                        location: location.clone(),
                    });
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
        local_symbols: &SymbolTable,
    ) -> Result<Box<IrExpression>, IrBuilderError> {
        match expr {
            AstExpression::BinaryOp {
                op,
                left,
                right,
                location,
            } => {
                let left_expr = self.build_expression(left, local_symbols)?;
                let right_expr = self.build_expression(right, local_symbols)?;

                let left_type = left_expr.get_type();
                let right_type = right_expr.get_type();

                let left_is_array = matches!(left_expr.as_ref(), IrExpression::Location(IrLocation::Variable { descriptor, .. }) if descriptor.is_array);
                let right_is_array = matches!(right_expr.as_ref(), IrExpression::Location(IrLocation::Variable { descriptor, .. }) if descriptor.is_array);

                if left_is_array {
                    return Err(IrBuilderError::TypeMismatch {
                        expected: IrVarType::Int,
                        found: left_type,
                        location: location.clone(),
                        array_mismatch: true,
                    });
                }
                if right_is_array {
                    return Err(IrBuilderError::TypeMismatch {
                        expected: IrVarType::Int,
                        found: right_type,
                        location: location.clone(),
                        array_mismatch: true,
                    });
                }
                // Check for void method calls
                if left_type == IrVarType::None {
                    if let IrExpression::MethodCall(call) = left_expr.as_ref() {
                        return Err(IrBuilderError::VoidMethodInExpression {
                            method_name: call.name.clone(),
                            location: location.clone(),
                        });
                    }
                }

                if right_type == IrVarType::None {
                    if let IrExpression::MethodCall(call) = right_expr.as_ref() {
                        return Err(IrBuilderError::VoidMethodInExpression {
                            method_name: call.name.clone(),
                            location: location.clone(),
                        });
                    }
                }

                // Convert AST operator to IR operator and determine result type
                let (ir_op, resolved_type) = match op {
                    // Arithmetic operators
                    AstBinaryOperator::Plus
                    | AstBinaryOperator::Minus
                    | AstBinaryOperator::Multiply
                    | AstBinaryOperator::Divide
                    | AstBinaryOperator::Modulo => {
                        // Check that both operands are exactly the same numeric type
                        if left_type != right_type {
                            return Err(IrBuilderError::TypeMismatch {
                                expected: left_type,
                                found: right_type,
                                location: location.clone(),
                                array_mismatch: false,
                            });
                        }

                        // Only allow arithmetic on numeric types
                        match left_type {
                            IrVarType::Int | IrVarType::Long => {
                                let ir_op = match op {
                                    AstBinaryOperator::Plus => {
                                        IrBinaryOperator::Arithmetic(IrArithmeticOp::Add)
                                    }
                                    AstBinaryOperator::Minus => {
                                        IrBinaryOperator::Arithmetic(IrArithmeticOp::Subtract)
                                    }
                                    AstBinaryOperator::Multiply => {
                                        IrBinaryOperator::Arithmetic(IrArithmeticOp::Multiply)
                                    }
                                    AstBinaryOperator::Divide => {
                                        IrBinaryOperator::Arithmetic(IrArithmeticOp::Divide)
                                    }
                                    AstBinaryOperator::Modulo => {
                                        IrBinaryOperator::Arithmetic(IrArithmeticOp::Modulo)
                                    }
                                    _ => unreachable!(),
                                };
                                (ir_op, left_type)
                            }
                            IrVarType::Bool => {
                                return Err(IrBuilderError::TypeMismatch {
                                    expected: IrVarType::Int,
                                    found: IrVarType::Bool,
                                    location: location.clone(),
                                    array_mismatch: false,
                                })
                            }
                            IrVarType::None => {
                                return Err(IrBuilderError::TypeMismatch {
                                    expected: IrVarType::Int,
                                    found: IrVarType::None,
                                    location: location.clone(),
                                    array_mismatch: false,
                                });
                            }
                        }
                    }

                    // Comparison operators
                    AstBinaryOperator::LessThan
                    | AstBinaryOperator::LessThanEqualTo
                    | AstBinaryOperator::GreaterThan
                    | AstBinaryOperator::GreaterThanEqualTo => {
                        // Check that both operands are numeric types
                        match (left_type, right_type) {
                            (
                                IrVarType::Int | IrVarType::Long,
                                IrVarType::Int | IrVarType::Long,
                            ) => {
                                let ir_op = match op {
                                    AstBinaryOperator::LessThan => {
                                        IrBinaryOperator::Comparison(IrComparisonOp::LessThan)
                                    }
                                    AstBinaryOperator::LessThanEqualTo => {
                                        IrBinaryOperator::Comparison(IrComparisonOp::LessThanEqual)
                                    }
                                    AstBinaryOperator::GreaterThan => {
                                        IrBinaryOperator::Comparison(IrComparisonOp::GreaterThan)
                                    }
                                    AstBinaryOperator::GreaterThanEqualTo => {
                                        IrBinaryOperator::Comparison(
                                            IrComparisonOp::GreaterThanEqual,
                                        )
                                    }
                                    _ => unreachable!(),
                                };
                                (ir_op, IrVarType::Bool)
                            }
                            (IrVarType::Bool, _) | (_, IrVarType::Bool) => {
                                return Err(IrBuilderError::TypeMismatch {
                                    expected: IrVarType::Int,
                                    found: IrVarType::Bool,
                                    location: location.clone(),
                                    array_mismatch: false,
                                });
                            }
                            (IrVarType::None, _) | (_, IrVarType::None) => {
                                return Err(IrBuilderError::TypeMismatch {
                                    expected: IrVarType::Int,
                                    found: IrVarType::None,
                                    location: location.clone(),
                                    array_mismatch: false,
                                });
                            }
                        }
                    }

                    // Equal operators
                    AstBinaryOperator::Equal | AstBinaryOperator::NotEqual => {
                        // Check that both operands have exactly the same type
                        if left_type != right_type {
                            return Err(IrBuilderError::TypeMismatch {
                                expected: left_type,
                                found: right_type,
                                location: location.clone(),
                                array_mismatch: false,
                            });
                        }

                        // Only allow comparison on int, long, or bool
                        match left_type {
                            IrVarType::Int | IrVarType::Long | IrVarType::Bool => {
                                let ir_op = match op {
                                    AstBinaryOperator::Equal => {
                                        IrBinaryOperator::Equal(IrEqualOp::Equal)
                                    }
                                    AstBinaryOperator::NotEqual => {
                                        IrBinaryOperator::Equal(IrEqualOp::NotEqual)
                                    }
                                    _ => unreachable!(),
                                };
                                (ir_op, IrVarType::Bool)
                            }
                            IrVarType::None => {
                                return Err(IrBuilderError::TypeMismatch {
                                    expected: IrVarType::Int,
                                    found: IrVarType::None,
                                    location: location.clone(),
                                    array_mismatch: false,
                                });
                            }
                        }
                    }

                    // Logical operators
                    AstBinaryOperator::LogicalAnd | AstBinaryOperator::LogicalOr => {
                        // Check that both operands are boolean
                        if left_type != IrVarType::Bool || right_type != IrVarType::Bool {
                            return Err(IrBuilderError::TypeMismatch {
                                expected: IrVarType::Bool,
                                found: if left_type != IrVarType::Bool {
                                    left_type
                                } else {
                                    right_type
                                },
                                location: location.clone(),
                                array_mismatch: false,
                            });
                        }

                        let ir_op = match op {
                            AstBinaryOperator::LogicalAnd => {
                                IrBinaryOperator::Logical(IrLogicalOp::And)
                            }
                            AstBinaryOperator::LogicalOr => {
                                IrBinaryOperator::Logical(IrLogicalOp::Or)
                            }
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
                // Special case for integer literals to optimize and do bounds checking
                if let AstExpression::Literal(lit) = &**expr {
                    match (op, lit) {
                        (AstNegationType::Numerical, AstLiteral::Int { raw_str, location }) => {
                            // Special handling for minimum value: "2147483648" or "0x80000000"
                            // These are special cases because they are outside i32 positive range
                            if raw_str == "2147483648" || raw_str.to_lowercase() == "0x80000000" {
                                return Ok(Box::new(IrExpression::Literal(IrLiteral {
                                    value: IrValue::Int(i32::MIN),
                                    resolved_type: IrVarType::Int,
                                })));
                            }

                            // Use helper function to check bounds
                            let value = self.check_int_bounds(raw_str, false, location)?;
                            let negated_value =
                                self.check_negation_bounds(&value, raw_str, location)?;

                            return Ok(Box::new(IrExpression::Literal(IrLiteral {
                                value: negated_value,
                                resolved_type: IrVarType::Int,
                            })));
                        }
                        (AstNegationType::Numerical, AstLiteral::Long { raw_str, location }) => {
                            // Remove the 'L' suffix
                            let num_str = raw_str.trim_end_matches('L');

                            // Special handling for minimum value: "9223372036854775808" or "0x8000000000000000"
                            // These are special cases because they are outside i64 positive range
                            if num_str == "9223372036854775808"
                                || num_str.to_lowercase() == "0x8000000000000000"
                            {
                                return Ok(Box::new(IrExpression::Literal(IrLiteral {
                                    value: IrValue::Long(i64::MIN),
                                    resolved_type: IrVarType::Long,
                                })));
                            }

                            // Use helper function to check bounds
                            let value = self.check_int_bounds(raw_str, true, location)?;
                            let negated_value =
                                self.check_negation_bounds(&value, raw_str, location)?;

                            return Ok(Box::new(IrExpression::Literal(IrLiteral {
                                value: negated_value,
                                resolved_type: IrVarType::Long,
                            })));
                        }
                        _ => {
                            // Not a numeric literal or not a numerical negation, proceed with normal handling
                        }
                    }
                }

                // For non-literal expressions or non-numeric literals, use the existing logic
                let inner_expr = self.build_expression(expr, local_symbols)?;
                let inner_type = inner_expr.get_type();

                // Check if inner expression is an array by examining the built expression
                let is_array = matches!(inner_expr.as_ref(), IrExpression::Location(IrLocation::Variable { descriptor, .. }) if descriptor.is_array);
                if is_array {
                    return Err(IrBuilderError::TypeMismatch {
                        expected: inner_type.clone(),
                        found: inner_type.clone(),
                        location: location.clone(),
                        array_mismatch: true,
                    });
                }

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
                                array_mismatch: false,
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
                                array_mismatch: false,
                            });
                        }
                        // Convert !x to (x == false)
                        Ok(Box::new(IrExpression::BinaryOp {
                            op: IrBinaryOperator::Equal(IrEqualOp::Equal),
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

            AstExpression::Literal(lit) => {
                let ir_literal = self.build_literal(lit)?;
                Ok(Box::new(IrExpression::Literal(ir_literal)))
            }

            AstExpression::Location(loc) => {
                let ir_loc = self.build_location(loc, local_symbols)?;
                Ok(Box::new(IrExpression::Location(ir_loc)))
            }

            AstExpression::MethodCall(call) => {
                println!(
                    "Building method call expression: {} at {:?}",
                    call.name, call.location
                );
                // what the fuck is this code doing lmao
                // Check if any arguments are variables
                for (i, arg) in call.args.iter().enumerate() {
                    if let AstArg::Expression(AstExpression::Location(AstLocation::Variable {
                        name,
                        location,
                    })) = arg
                    {
                        println!("  Arg {}: Variable '{}' at {:?}", i, name, location);
                    }
                }

                let ir_call = self.build_method_call(call, local_symbols)?;
                Ok(Box::new(IrExpression::MethodCall(ir_call)))
            }

            AstExpression::Length { id, location } => {
                // First look up the variable
                let descriptor = match local_symbols.lookup_symbol(id) {
                    Some(Symbol::Variable(descriptor)) => descriptor,
                    _ => {
                        return Err(IrBuilderError::UndefinedVariable(
                            id.clone(),
                            location.clone(),
                        ))
                    }
                };

                // Check that it's an array
                if !descriptor.is_array {
                    return Err(IrBuilderError::NonArrayLength(id.clone(), location.clone()));
                }

                Ok(Box::new(IrExpression::Length {
                    array_name: id.clone(),
                    descriptor: descriptor.clone(),
                }))
            }

            AstExpression::Cast {
                type_name,
                expr,
                location,
            } => {
                let inner_expr = self.build_expression(expr, local_symbols)?;
                let from_type = inner_expr.get_type();
                let to_type = match type_name {
                    AstCastType::Int => IrVarType::Int,
                    AstCastType::Long => IrVarType::Long,
                };

                // First check that we're only casting int/long
                match from_type {
                    IrVarType::Int | IrVarType::Long => Ok(Box::new(IrExpression::Cast {
                        expr: inner_expr,
                        from_type,
                        to_type,
                    })),
                    _ => Err(IrBuilderError::InvalidCast {
                        from: from_type,
                        to: to_type,
                        location: location.clone(),
                    }),
                }
            }
        }
    }

    fn build_literal(&self, literal: &AstLiteral) -> Result<IrLiteral, IrBuilderError> {
        match literal {
            AstLiteral::Int { raw_str, location } => {
                // Use helper function to check bounds
                let value = self.check_int_bounds(raw_str, false, location)?;
                Ok(IrLiteral {
                    value,
                    resolved_type: IrVarType::Int,
                })
            }
            AstLiteral::Long { raw_str, location } => {
                // Use helper function to check bounds
                let value = self.check_int_bounds(raw_str, true, location)?;
                Ok(IrLiteral {
                    value,
                    resolved_type: IrVarType::Long,
                })
            }
            AstLiteral::Bool { value, .. } => Ok(IrLiteral {
                value: IrValue::Bool(matches!(value, AstBoolValue::True)),
                resolved_type: IrVarType::Bool,
            }),
            AstLiteral::Char { raw_str, location } => {
                // Convert the character to its ASCII value as an integer
                // Assuming raw_str is a string like 'a'
                if raw_str.len() >= 3 {
                    // Extract the character between the quotes
                    let ch = raw_str.chars().nth(1).unwrap_or('\0');
                    let ascii_value = ch as i32;
                    Ok(IrLiteral {
                        value: IrValue::Int(ascii_value),
                        resolved_type: IrVarType::Int,
                    })
                } else {
                    // Handle invalid char literal
                    Err(IrBuilderError::IntegerOutOfRange {
                        value: raw_str.clone(),
                        typ: IrVarType::Int,
                        location: location.clone(),
                    })
                }
            }
            // Handle other literal types as needed
            _ => todo!("Implement other literal types"),
        }
    }

    fn build_return(
        &self,
        ret: &AstReturn,
        local_symbols: &SymbolTable,
    ) -> Result<IrReturn, IrBuilderError> {
        // Get current method name and descriptor
        // TODO change this panic to an error
        println!(
            "Building return for method: {}",
            self.current_method.clone().unwrap()
        );
        let method_name = self
            .current_method
            .as_ref()
            .expect("building return outside method");
        let method_desc = match local_symbols.lookup_symbol(method_name) {
            Some(Symbol::Method(descriptor)) => descriptor,
            Some(Symbol::Variable(_)) => {
                return Err(IrBuilderError::VariableNotFunction {
                    variable_name: method_name.clone(),
                    location: ret.location.clone(),
                })
            }
            _ => {
                return Err(IrBuilderError::UndefinedMethod(
                    method_name.clone(),
                    ret.location.clone(),
                ))
            }
        };

        match (&method_desc.return_type, &ret.value) {
            // Method returns void but return has value
            (IrReturnType::Void, Some(_)) => Err(IrBuilderError::UnexpectedReturnValue {
                method_name: method_name.clone(),
                location: ret.location.clone(),
            }),

            // Method returns non-void but return has no value
            (IrReturnType::Int | IrReturnType::Long | IrReturnType::Bool, None) => {
                Err(IrBuilderError::MissingReturnValue {
                    method_name: method_name.clone(),
                    location: ret.location.clone(),
                })
            }

            // Method returns non-void and return has value
            (
                return_type @ (IrReturnType::Int | IrReturnType::Long | IrReturnType::Bool),
                Some(expr),
            ) => {
                let value = self.build_expression(expr, local_symbols)?;

                // Check that the return value type matches the method return type
                let expected_type = match return_type {
                    IrReturnType::Int => IrVarType::Int,
                    IrReturnType::Long => IrVarType::Long,
                    IrReturnType::Bool => IrVarType::Bool,
                    _ => unreachable!(),
                };

                // Check if we're trying to return an array
                if let IrExpression::Location(IrLocation::Variable { descriptor, .. }) =
                    value.as_ref()
                {
                    if descriptor.is_array {
                        return Err(IrBuilderError::TypeMismatch {
                            expected: expected_type,
                            found: value.get_type(),
                            location: ret.location.clone(),
                            array_mismatch: true,
                        });
                    }
                }

                // Check that the return value type matches the method return type
                if value.get_type() != expected_type {
                    return Err(IrBuilderError::TypeMismatch {
                        expected: expected_type,
                        found: value.get_type(),
                        location: ret.location.clone(),
                        array_mismatch: false,
                    });
                }

                Ok(IrReturn {
                    value: Some(value),
                    resolved_type: return_type.clone(),
                })
            }

            // Method returns void and return has no value
            (IrReturnType::Void, None) => Ok(IrReturn {
                value: None,
                resolved_type: IrReturnType::Void,
            }),
        }
    }

    // Add helper methods to track loop depth
    fn enter_loop(&mut self) {
        self.loop_depth += 1;
    }

    fn exit_loop(&mut self) {
        self.loop_depth -= 1;
    }

    fn build_for_loop(
        &mut self,
        for_loop: &AstForLoop,
        local_symbols: &SymbolTable,
    ) -> Result<IrForLoop, IrBuilderError> {
        // Build the loop variable location
        let loop_var = self.build_location(
            &AstLocation::Variable {
                name: for_loop.loop_var.clone(),
                location: for_loop.location.clone(),
            },
            local_symbols,
        )?;

        // Check if the loop variable is an array
        if let IrLocation::Variable { name, descriptor } = &loop_var {
            if descriptor.is_array {
                return Err(IrBuilderError::NonArrayAccess(
                    name.clone(),
                    for_loop.location.clone(),
                ));
            }
        }

        // Build and check initial value
        let initial_val = self.build_expression(&for_loop.initial_val, local_symbols)?;

        // Get the target type from the loop variable
        let target_type = match &loop_var {
            IrLocation::Variable { descriptor, .. } => descriptor.var_type.clone(),
            IrLocation::Array { descriptor, .. } => descriptor.var_type.clone(),
        };

        // Check for type mismatch in the initial value
        if target_type != initial_val.get_type()
            || matches!(&*initial_val, IrExpression::Location(IrLocation::Variable { descriptor, .. }) if descriptor.is_array)
        {
            return Err(IrBuilderError::TypeMismatch {
                expected: target_type,
                found: initial_val.get_type(),
                location: for_loop.location.clone(),
                array_mismatch: matches!(&*initial_val, IrExpression::Location(IrLocation::Variable { descriptor, .. }) if descriptor.is_array),
            });
        }

        // Build and check condition
        let condition = self.build_expression(&for_loop.loop_check, local_symbols)?;
        if condition.get_type() != IrVarType::Bool {
            return Err(IrBuilderError::TypeMismatch {
                expected: IrVarType::Bool,
                found: condition.get_type(),
                location: for_loop.location.clone(),
                array_mismatch: false,
            });
        }

        // Build update assignment
        let update = self.build_assignment(&for_loop.loop_update, local_symbols)?;

        // Build loop body
        let body = self.build_block(&for_loop.loop_body, local_symbols, None)?;

        Ok(IrForLoop {
            loop_var,
            initial_val,
            condition,
            update: Box::new(update),
            body: Box::new(body),
        })
    }

    fn build_while_loop(
        &mut self,
        while_loop: &AstWhileLoop,
        local_symbols: &SymbolTable,
    ) -> Result<IrWhileLoop, IrBuilderError> {
        // Build and check condition
        let condition = self.build_expression(&while_loop.condition, local_symbols)?;
        if condition.get_type() != IrVarType::Bool
            || matches!(&*condition, IrExpression::Location(IrLocation::Variable { descriptor, .. }) if descriptor.is_array)
        {
            return Err(IrBuilderError::TypeMismatch {
                expected: IrVarType::Bool,
                found: condition.get_type(),
                location: while_loop.location.clone(),
                array_mismatch: matches!(&*condition, IrExpression::Location(IrLocation::Variable { descriptor, .. }) if descriptor.is_array),
            });
        }

        // Build loop body
        let body = self.build_block(&while_loop.body, local_symbols, None)?;

        Ok(IrWhileLoop {
            condition,
            body: Box::new(body),
        })
    }

    fn build_if_else(
        &mut self,
        if_else: &AstIfElse,
        local_symbols: &SymbolTable,
    ) -> Result<IrIfElse, IrBuilderError> {
        println!("Building if-else at {:?}", if_else.location);

        // Build and check condition
        let condition = self.build_expression(&if_else.condition, local_symbols)?;

        // Verify condition is boolean
        if condition.get_type() != IrVarType::Bool
            || matches!(&*condition, IrExpression::Location(IrLocation::Variable { descriptor, .. }) if descriptor.is_array)
        {
            return Err(IrBuilderError::TypeMismatch {
                expected: IrVarType::Bool,
                found: condition.get_type(),
                location: if_else.location.clone(),
                array_mismatch: matches!(&*condition, IrExpression::Location(IrLocation::Variable { descriptor, .. }) if descriptor.is_array),
            });
        }

        println!("  Building if block");
        // Build if block
        let if_block = self.build_block(&if_else.if_body, local_symbols, None)?;

        // Build else block if it exists
        let else_block = if let Some(else_body) = &if_else.else_body {
            println!("  Building else block");
            Some(Box::new(self.build_block(
                else_body,
                local_symbols,
                None,
            )?))
        } else {
            None
        };

        Ok(IrIfElse {
            condition,
            if_block: Box::new(if_block),
            else_block,
        })
    }

    // Helper function to check integer bounds and parse literals
    fn check_int_bounds(
        &self,
        raw_str: &str,
        is_long: bool,
        location: &SourceLocation,
    ) -> Result<IrValue, IrBuilderError> {
        if is_long {
            // Handle long integer
            let num_str = raw_str.trim_end_matches('L');

            // Check for hex literals
            if num_str.starts_with("0x") || num_str.starts_with("0X") {
                match i64::from_str_radix(&num_str[2..], 16) {
                    Ok(value) => Ok(IrValue::Long(value)),
                    Err(_) => Err(IrBuilderError::IntegerOutOfRange {
                        value: raw_str.to_string(),
                        typ: IrVarType::Long,
                        location: location.clone(),
                    }),
                }
            } else {
                // For decimal literals
                match num_str.parse::<i64>() {
                    Ok(value) => Ok(IrValue::Long(value)),
                    Err(_) => Err(IrBuilderError::IntegerOutOfRange {
                        value: raw_str.to_string(),
                        typ: IrVarType::Long,
                        location: location.clone(),
                    }),
                }
            }
        } else {
            // Handle int integer
            // Check for hex literals
            if raw_str.starts_with("0x") || raw_str.starts_with("0X") {
                match i32::from_str_radix(&raw_str[2..], 16) {
                    Ok(value) => Ok(IrValue::Int(value)),
                    Err(_) => Err(IrBuilderError::IntegerOutOfRange {
                        value: raw_str.to_string(),
                        typ: IrVarType::Int,
                        location: location.clone(),
                    }),
                }
            } else {
                // For decimal literals
                match raw_str.parse::<i32>() {
                    Ok(value) => Ok(IrValue::Int(value)),
                    Err(_) => Err(IrBuilderError::IntegerOutOfRange {
                        value: raw_str.to_string(),
                        typ: IrVarType::Int,
                        location: location.clone(),
                    }),
                }
            }
        }
    }

    // Helper function to check if negation would cause overflow
    fn check_negation_bounds(
        &self,
        value: &IrValue,
        raw_str: &str,
        location: &SourceLocation,
    ) -> Result<IrValue, IrBuilderError> {
        match value {
            IrValue::Int(val) => {
                if *val == i32::MIN {
                    return Err(IrBuilderError::IntegerOutOfRange {
                        value: format!("-{}", raw_str),
                        typ: IrVarType::Int,
                        location: location.clone(),
                    });
                }
                Ok(IrValue::Int(-val))
            }
            IrValue::Long(val) => {
                if *val == i64::MIN {
                    return Err(IrBuilderError::IntegerOutOfRange {
                        value: format!("-{}", raw_str),
                        typ: IrVarType::Long,
                        location: location.clone(),
                    });
                }
                Ok(IrValue::Long(-val))
            }
            _ => unreachable!("Only Int and Long values should be passed to check_negation_bounds"),
        }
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
                IrReturnType::Void => IrVarType::None,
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
            symbols: HashMap::new(),
            parent: None,
        }
    }
}

// Add this implementation to get the location from an AstLocation
impl AstLocation {
    fn get_location(&self) -> &SourceLocation {
        match self {
            AstLocation::Variable { location, .. } => location,
            AstLocation::Array { location, .. } => location,
        }
    }
}

// Add this implementation to SymbolTable to properly handle variable lookups
impl SymbolTable {
    pub fn lookup_symbol(&self, name: &str) -> Option<&Symbol> {
        // First check in current scope
        println!("Looking up symbol '{}' in current scope", name);
        if let Some(symbol) = self.symbols.get(name) {
            Some(symbol)
        } else {
            // If not found, manually traverse the parent chain
            let mut current_parent = &self.parent;
            while let Some(parent_box) = current_parent {
                let parent = &**parent_box;

                // Check if variable exists in this parent scope
                if let Some(symbol) = parent.symbols.get(name) {
                    return Some(symbol);
                }

                // Move to next parent
                current_parent = &parent.parent;
            }

            // Not found in any scope
            None
        }
    }
}
