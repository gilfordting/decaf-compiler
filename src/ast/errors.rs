pub struct ErrorInfo {
    pub line: usize,
    pub column: usize,
    pub offender: String,
}

pub enum SemanticError {
    LiteralOutOfBounds(ErrorInfo),
}
