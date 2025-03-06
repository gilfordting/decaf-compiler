use crate::ast::errors::*;
use crate::ast::types::*;

// TODO: convert AST into IR if it has zero issues (is this required for phase 2?)

// Symbol table datatype
pub struct Environment {
    // TODO: add more fields!
}

// Interface that must be implemented for all Ast* types in `types.rs`
pub trait AstSemanticCheck {
    fn check_semantics(&self, env: Environment) -> Vec<SemanticError>;
}

// Semantic rules 21 and 22: int and long bounds
// TODO: this does not handle negative numbers, because literals are not negated (negated literals are expressions)
// see @126 on piazza
impl AstSemanticCheck for AstLiteral {
    fn check_semantics(&self, _env: Environment) -> Vec<SemanticError> {
        match self {
            AstLiteral::Int { raw_str, location } => match raw_str.parse::<i32>() {
                Ok(_) => vec![],
                Err(_) => vec![SemanticError::LiteralOutOfBounds(AstErrorInfo {
                    line: location.line,
                    column: location.column,
                    offender: raw_str.clone(),
                })],
            },
            AstLiteral::Long { raw_str, location } => match raw_str.parse::<i64>() {
                Ok(_) => vec![],
                Err(_) => vec![SemanticError::LiteralOutOfBounds(AstErrorInfo {
                    line: location.line,
                    column: location.column,
                    offender: raw_str.clone(),
                })],
            },
            _ => vec![],
        }
    }
}

// TODO: operate on all variants!
// Aggregate SemanticErrors from children and propagate them upwards
// (above is a base case)

impl AstSemanticCheck for AstProgram {
    fn check_semantics(&self, env: Environment) -> Vec<SemanticError> {
        // TODO: implement semantic checks for program
        vec![]
    }
}

impl AstSemanticCheck for AstImport {
    fn check_semantics(&self, env: Environment) -> Vec<SemanticError> {
        // TODO: implement semantic checks for imports
        vec![]
    }
}

impl AstSemanticCheck for AstFieldDecl {
    fn check_semantics(&self, env: Environment) -> Vec<SemanticError> {
        // TODO: implement semantic checks for field declarations
        vec![]
    }
}

impl AstSemanticCheck for AstVariable {
    fn check_semantics(&self, env: Environment) -> Vec<SemanticError> {
        // TODO: implement semantic checks for variables
        vec![]
    }
}

impl AstSemanticCheck for AstMethodDef {
    fn check_semantics(&self, env: Environment) -> Vec<SemanticError> {
        // TODO: implement semantic checks for method definitions
        vec![]
    }
}

impl AstSemanticCheck for AstParam {
    fn check_semantics(&self, env: Environment) -> Vec<SemanticError> {
        // TODO: implement semantic checks for parameters
        vec![]
    }
}

impl AstSemanticCheck for AstBlock {
    fn check_semantics(&self, env: Environment) -> Vec<SemanticError> {
        // TODO: implement semantic checks for blocks
        vec![]
    }
}

impl AstSemanticCheck for AstStatement {
    fn check_semantics(&self, env: Environment) -> Vec<SemanticError> {
        // TODO: implement semantic checks for statements
        vec![]
    }
}

impl AstSemanticCheck for AstLocation {
    fn check_semantics(&self, env: Environment) -> Vec<SemanticError> {
        // TODO: implement semantic checks for locations
        vec![]
    }
}

impl AstSemanticCheck for AstMethodCall {
    fn check_semantics(&self, env: Environment) -> Vec<SemanticError> {
        // TODO: implement semantic checks for method calls
        vec![]
    }
}

impl AstSemanticCheck for AstArg {
    fn check_semantics(&self, env: Environment) -> Vec<SemanticError> {
        // TODO: implement semantic checks for arguments
        vec![]
    }
}

impl AstSemanticCheck for AstIfElse {
    fn check_semantics(&self, env: Environment) -> Vec<SemanticError> {
        // TODO: implement semantic checks for if/else statements
        vec![]
    }
}

impl AstSemanticCheck for AstForLoop {
    fn check_semantics(&self, env: Environment) -> Vec<SemanticError> {
        // TODO: implement semantic checks for for loops
        vec![]
    }
}

impl AstSemanticCheck for AstWhileLoop {
    fn check_semantics(&self, env: Environment) -> Vec<SemanticError> {
        // TODO: implement semantic checks for while loops
        vec![]
    }
}

impl AstSemanticCheck for AstReturn {
    fn check_semantics(&self, env: Environment) -> Vec<SemanticError> {
        // TODO: implement semantic checks for return statements
        vec![]
    }
}

impl AstSemanticCheck for AstExpression {
    fn check_semantics(&self, env: Environment) -> Vec<SemanticError> {
        // TODO: implement semantic checks for expressions
        vec![]
    }
}

impl AstSemanticCheck for AstAssignment {
    fn check_semantics(&self, env: Environment) -> Vec<SemanticError> {
        // TODO: implement semantic checks for assignments
        vec![]
    }
}
