#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub token_type: TokenType,
    pub lexeme: String,
    pub line: usize,
    pub column: usize,
}

impl Token {
    pub fn new(token_type: TokenType, lexeme: String, line: usize, column: usize) -> Self {
        return Token {
            token_type,
            lexeme,
            line,
            column,
        };
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    Bool,
    True,
    False,
    Int,
    Long,
    Void,
    If,
    Else,
    For,
    While,
    Continue,
    Break,
    Return,
    Import,
    Len,

    Identifier,
    CharLiteral,
    StringLiteral,
    HexLiteral,
    HexLongLiteral,
    DecimalLiteral,
    DecimalLongLiteral,

    LogicalAnd,
    LogicalOr,
    LessThan,
    GreaterThan,
    LessThanEqualTo,
    GreaterThanEqualTo,

    Plus,
    Minus,
    Multiply,
    Divide,
    Modulo,

    Assign,
    PlusAssign,
    MinusAssign,
    MultiplyAssign,
    DivideAssign,
    ModuloAssign,

    Increment,
    Decrement,

    EqualCompare,
    NotEqualCompare,

    Exclamation,

    Semicolon,
    Comma,
    LeftParen,
    RightParen,
    LeftCurlyBrace,
    RightCurlyBrace,
    LeftSquareBrace,
    RightSquareBrace,

    Invalid,
}
