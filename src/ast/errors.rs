#[derive(Debug)]
pub struct AstErrorInfo {
    pub line: usize,
    pub column: usize,
    pub offender: String,
}

#[derive(Debug)]
pub enum SemanticError {
    LiteralOutOfBounds(AstErrorInfo),
}
