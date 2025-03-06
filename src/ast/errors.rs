pub struct AstErrorInfo {
    pub line: usize,
    pub column: usize,
    pub offender: String,
}

pub enum SemanticError {
    LiteralOutOfBounds(AstErrorInfo),
}
