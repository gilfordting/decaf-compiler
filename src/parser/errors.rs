use crate::scanner::errors::ScannerError;

#[derive(Debug)]
pub struct ParserErrorInfo {
    pub line: usize,
    pub col: usize,
    pub lexeme: String,
}

#[derive(Debug)]
pub enum SyntaxError {
    InvalidArrayFieldDecl(ParserErrorInfo),
    InvalidFieldDecl(ParserErrorInfo),
    InvalidBinOpExpression(ParserErrorInfo),
    InvalidLocation(ParserErrorInfo),
    InvalidMethodCall(ParserErrorInfo),
    InvalidCastExpression(ParserErrorInfo),
    InvalidLengthExpression(ParserErrorInfo),
    InvalidNegationExpression(ParserErrorInfo),
    InvalidParenthesizedExpression(ParserErrorInfo),
    InvalidAssignment(ParserErrorInfo),
    UnterminatedStatement(ParserErrorInfo),
    InvalidIfElseBlock(ParserErrorInfo),
    InvalidForLoop(ParserErrorInfo),
    InvalidWhileLoop(ParserErrorInfo),
    InvalidReturn(ParserErrorInfo),
    InvalidBreak(ParserErrorInfo),
    InvalidContinue(ParserErrorInfo),
    InvalidBlock(ParserErrorInfo),
    InvalidParamDef(ParserErrorInfo),
    InvalidMethodDeclaration(ParserErrorInfo),
    InvalidImportDeclaration(ParserErrorInfo),
    ExtraneousTokens(ParserErrorInfo),
    UntypedIdentifier(ParserErrorInfo),
    EarlyEndOfFile(ParserErrorInfo),
    ScannerError(ScannerError),
}

impl std::fmt::Display for SyntaxError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            SyntaxError::InvalidArrayFieldDecl(info) => write!(
                f,
                "Invalid array field declaration at line {}, column {}: '{}'",
                info.line, info.col, info.lexeme
            ),
            SyntaxError::InvalidFieldDecl(info) => {
                write!(
                    f,
                    "Invalid field declaration at line {}, column {}: '{}'",
                    info.line, info.col, info.lexeme
                )
            }
            SyntaxError::InvalidBinOpExpression(info) => write!(
                f,
                "Invalid binary operation expression at line {}, column {}: '{}'",
                info.line, info.col, info.lexeme
            ),
            SyntaxError::InvalidLocation(info) => {
                write!(
                    f,
                    "Invalid location at line {}, column {}: '{}'",
                    info.line, info.col, info.lexeme
                )
            }
            SyntaxError::InvalidMethodCall(info) => {
                write!(
                    f,
                    "Invalid method call at line {}, column {}: '{}'",
                    info.line, info.col, info.lexeme
                )
            }
            SyntaxError::InvalidCastExpression(info) => {
                write!(
                    f,
                    "Invalid cast expression at line {}, column {}: '{}'",
                    info.line, info.col, info.lexeme
                )
            }
            SyntaxError::InvalidLengthExpression(info) => {
                write!(
                    f,
                    "Invalid length expression at line {}, column {}: '{}'",
                    info.line, info.col, info.lexeme
                )
            }
            SyntaxError::InvalidNegationExpression(info) => {
                write!(
                    f,
                    "Invalid negation expression at line {}, column {}: '{}'",
                    info.line, info.col, info.lexeme
                )
            }
            SyntaxError::InvalidParenthesizedExpression(info) => write!(
                f,
                "Invalid parenthesized expression at line {}, column {}: '{}'",
                info.line, info.col, info.lexeme
            ),
            SyntaxError::InvalidAssignment(info) => {
                write!(
                    f,
                    "Invalid assignment at line {}, column {}: '{}'",
                    info.line, info.col, info.lexeme
                )
            }
            SyntaxError::UnterminatedStatement(info) => {
                write!(
                    f,
                    "Unterminated statement at line {}, column {}: '{}'",
                    info.line, info.col, info.lexeme
                )
            }
            SyntaxError::InvalidIfElseBlock(info) => {
                write!(
                    f,
                    "Invalid if-else block at line {}, column {}: '{}'",
                    info.line, info.col, info.lexeme
                )
            }
            SyntaxError::InvalidForLoop(info) => {
                write!(
                    f,
                    "Invalid for loop at line {}, column {}: '{}'",
                    info.line, info.col, info.lexeme
                )
            }
            SyntaxError::InvalidWhileLoop(info) => {
                write!(
                    f,
                    "Invalid while loop at line {}, column {}: '{}'",
                    info.line, info.col, info.lexeme
                )
            }
            SyntaxError::InvalidReturn(info) => {
                write!(
                    f,
                    "Invalid return statement at line {}, column {}: '{}'",
                    info.line, info.col, info.lexeme
                )
            }
            SyntaxError::InvalidBreak(info) => {
                write!(
                    f,
                    "Invalid break statement at line {}, column {}: '{}'",
                    info.line, info.col, info.lexeme
                )
            }
            SyntaxError::InvalidContinue(info) => {
                write!(
                    f,
                    "Invalid continue statement at line {}, column {}: '{}'",
                    info.line, info.col, info.lexeme
                )
            }
            SyntaxError::InvalidBlock(info) => {
                write!(
                    f,
                    "Invalid block at line {}, column {}: '{}'",
                    info.line, info.col, info.lexeme
                )
            }
            SyntaxError::InvalidParamDef(info) => {
                write!(
                    f,
                    "Invalid parameter definition at line {}, column {}: '{}'",
                    info.line, info.col, info.lexeme
                )
            }
            SyntaxError::InvalidMethodDeclaration(info) => {
                write!(
                    f,
                    "Invalid method declaration at line {}, column {}: '{}'",
                    info.line, info.col, info.lexeme
                )
            }
            SyntaxError::InvalidImportDeclaration(info) => {
                write!(
                    f,
                    "Invalid import declaration at line {}, column {}: '{}'",
                    info.line, info.col, info.lexeme
                )
            }
            SyntaxError::ExtraneousTokens(info) => {
                write!(
                    f,
                    "Extraneous tokens at line {}, column {}: '{}'",
                    info.line, info.col, info.lexeme
                )
            }
            SyntaxError::UntypedIdentifier(info) => {
                write!(
                    f,
                    "Identifier without a type at line {}, column {}: '{}'",
                    info.line, info.col, info.lexeme
                )
            }
            SyntaxError::EarlyEndOfFile(info) => {
                write!(
                    f,
                    "Premature end of file reached at line {}, column {}: '{}'",
                    info.line, info.col, info.lexeme
                )
            }
            SyntaxError::ScannerError(e) => e.fmt(f),
        }
    }
}
