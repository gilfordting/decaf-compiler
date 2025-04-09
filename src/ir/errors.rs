use crate::ast::types::*;
use crate::ir::types::*;
use crate::parser::errors::SyntaxError;
use std::fmt;

#[derive(Debug)]
pub enum InvalidOperationType {
    EqualAssign(AstEqualAssignType),
    Increment(AstIncrementType),
}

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
    SyntaxError(SyntaxError),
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
            IrBuilderError::SyntaxError(e) => e.fmt(f),
        }
    }
}
