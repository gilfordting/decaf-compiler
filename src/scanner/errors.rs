#[derive(Debug)]
pub struct ScannerErrorInfo {
    pub line: usize,
    pub column: usize,
    pub offender: String, // offending segment
    pub advance_length: usize,
}

#[derive(Debug)]
pub enum ScannerError {
    UnterminatedCharLiteral(ScannerErrorInfo),
    CharLiteralTooLong(ScannerErrorInfo),
    InvalidEscapeSequence(ScannerErrorInfo),
    InvalidCharacterRange(ScannerErrorInfo),
    UnescapedCharacter(ScannerErrorInfo),
    UnterminatedStringLiteral(ScannerErrorInfo),
    InvalidHexLiteral(ScannerErrorInfo),
    IncompleteLogicalOperator(ScannerErrorInfo),
    EndOfFile(ScannerErrorInfo),
    UnrecognizedChar(ScannerErrorInfo),
}

impl ScannerError {
    pub fn location(&self) -> &ScannerErrorInfo {
        match self {
            ScannerError::UnterminatedCharLiteral(info) => info,
            ScannerError::CharLiteralTooLong(info) => info,
            ScannerError::InvalidEscapeSequence(info) => info,
            ScannerError::InvalidCharacterRange(info) => info,
            ScannerError::UnescapedCharacter(info) => info,
            ScannerError::UnterminatedStringLiteral(info) => info,
            ScannerError::InvalidHexLiteral(info) => info,
            ScannerError::IncompleteLogicalOperator(info) => info,
            ScannerError::EndOfFile(info) => info,
            ScannerError::UnrecognizedChar(info) => info,
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            ScannerError::UnterminatedCharLiteral(_) => "UnterminatedCharLiteral",
            ScannerError::CharLiteralTooLong { .. } => "CharLiteralTooLong",
            ScannerError::InvalidEscapeSequence { .. } => "InvalidEscapeSequence",
            ScannerError::InvalidCharacterRange { .. } => "InvalidCharacterRange",
            ScannerError::UnescapedCharacter { .. } => "UnescapedCharacter",
            ScannerError::UnterminatedStringLiteral(_) => "UnterminatedStringLiteral",
            ScannerError::InvalidHexLiteral(_) => "InvalidHexLiteral",
            ScannerError::IncompleteLogicalOperator(_) => "IncompleteLogicalOperator",
            ScannerError::EndOfFile(_) => "EndOfFile",
            ScannerError::UnrecognizedChar(_) => "UnrecognizedChar",
        }
    }
}

impl std::fmt::Display for ScannerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        fn escape_string(s: &str) -> String {
            s.chars()
                .map(|c| match c {
                    '\n' => "\\n".to_string(),
                    '\r' => "\\r".to_string(),
                    '\t' => "\\t".to_string(),
                    c => c.to_string(),
                })
                .collect()
        }

        match self {
            ScannerError::UnterminatedCharLiteral(info) => {
                write!(
                    f,
                    "Unterminated character literal, '{}'",
                    escape_string(&info.offender)
                )
            }
            ScannerError::CharLiteralTooLong(info) => {
                write!(
                    f,
                    "Character literal was too long; expected ''' but got '{}'",
                    escape_string(&info.offender)
                )
            }
            ScannerError::InvalidEscapeSequence(info) => {
                write!(
                    f,
                    "Invalid escape sequence '{}'",
                    escape_string(&info.offender)
                )
            }
            ScannerError::InvalidCharacterRange(info) => {
                write!(
                    f,
                    "Character '{}' out of valid ASCII range",
                    escape_string(&info.offender)
                )
            }
            ScannerError::UnescapedCharacter(info) => {
                write!(
                    f,
                    "Character '{}' must be escaped",
                    escape_string(&info.offender)
                )
            }
            ScannerError::UnterminatedStringLiteral(info) => {
                write!(
                    f,
                    "Unterminated string literal '{}'",
                    escape_string(&info.offender)
                )
            }
            ScannerError::InvalidHexLiteral(info) => {
                write!(f, "Invalid hex literal '{}'", escape_string(&info.offender))
            }
            ScannerError::IncompleteLogicalOperator(info) => {
                write!(
                    f,
                    "Expected '&&' or '||', but got '{}'",
                    escape_string(&info.offender)
                )
            }
            ScannerError::EndOfFile(_info) => {
                write!(f, "Reached end of file")
            }
            ScannerError::UnrecognizedChar(info) => {
                write!(
                    f,
                    "Unrecognized character '{}'",
                    escape_string(&info.offender)
                )
            }
        }
    }
}
