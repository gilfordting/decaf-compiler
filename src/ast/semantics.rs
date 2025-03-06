use crate::ast::errors::*;
use crate::ast::types::*;

// TODO: convert AST into IR if it has zero issues (is this required for phase 2?)

// Symbol table datatype
pub struct Environment {
    // TODO: add more fields!
}

// Interface that must be implemented for all Ast* types in `types.rs`
pub trait AstNode {
    fn check_semantics(&self, env: Environment) -> Vec<SemanticError>;
}

// Semantic rules 21 and 22: int and long bounds
impl AstNode for AstLiteral {
    fn check_semantics(&self, _env: Environment) -> Vec<SemanticError> {
        match self {
            AstLiteral::Int(value_str, location) => match value_str.parse::<i32>() {
                Ok(_) => vec![],
                Err(_) => vec![SemanticError::LiteralOutOfBounds(AstErrorInfo {
                    line: location.line,
                    column: location.column,
                    offender: value_str.clone(),
                })],
            },
            AstLiteral::Long(value_str, location) => match value_str.parse::<i64>() {
                Ok(_) => vec![],
                Err(_) => vec![SemanticError::LiteralOutOfBounds(AstErrorInfo {
                    line: location.line,
                    column: location.column,
                    offender: value_str.clone(),
                })],
            },
            _ => vec![],
        }
    }
}

// TODO: operate on all variants!
// Aggregate SemanticErrors from children and propagate them upwards
// (above is a base case)
