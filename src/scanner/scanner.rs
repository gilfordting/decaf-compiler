use crate::scanner::errors::*;
use crate::scanner::tokens::*;

pub struct Scanner {
    source: String,
    position: usize,
    line_num: usize,
    col_num: usize,
}

impl Scanner {
    pub fn new(source: &String) -> Scanner {
        let processed_source = Scanner::strip_comments(source);
        Scanner {
            source: processed_source,
            position: 0,
            line_num: 1,
            col_num: 1,
        }
    }

    fn strip_comments(source: &String) -> String {
        let mut result = String::with_capacity(source.len());
        let mut chars = source.chars().peekable();

        while let Some(&c) = chars.peek() {
            if c != '/' {
                result.push(c);
                chars.next();
                continue;
            }
            chars.next(); // consume the first '/'
            if let Some(&next_char) = chars.peek() {
                match next_char {
                    '/' => {
                        // Line comment
                        chars.next(); // consume second '/'
                                      // Skip until newline or EOF
                        while let Some(&ch) = chars.peek() {
                            if ch == '\n' {
                                break;
                            }
                            chars.next();
                        }
                    }
                    '*' => {
                        // Block comment
                        chars.next(); // consume '*'
                        let mut prev = ' ';
                        // Skip until */ or EOF
                        while let Some(ch) = chars.next() {
                            if prev == '*' && ch == '/' {
                                break;
                            }
                            if ch == '\n' {
                                result.push('\n'); // Preserve newlines
                            }
                            prev = ch;
                        }
                    }
                    _ => result.push('/'),
                }
            } else {
                result.push('/');
            }
        }
        return result;
    }

    fn is_at_end(&self) -> bool {
        return self.position >= self.source.len();
    }

    // alpha: a-zA-Z_
    fn is_alpha(&self, c: char) -> bool {
        return c.is_ascii_alphabetic() || c == '_';
    }

    // alphanumeric: a-zA-Z_0-9
    fn is_alphanumeric(&self, c: char) -> bool {
        return c.is_ascii_alphanumeric() || c == '_';
    }

    fn is_digit(&self, c: char) -> bool {
        return matches!(c, '0'..='9');
    }

    fn is_hex(&self, c: char) -> bool {
        return self.is_digit(c) || matches!(c, 'a'..='f' | 'A'..='F');
    }

    // must be called with at least one character to consume
    fn peek(&self) -> char {
        self.peek_nth(0)
    }

    // peek n characters ahead
    fn peek_nth(&self, offset: usize) -> char {
        assert!(self.position + offset < self.source.len());
        self.source.chars().nth(self.position + offset).unwrap()
    }

    fn skip_whitespace(&mut self) {
        // While the next character is whitespace, skip over it (until we get to the end)
        while self.position < self.source.len()
            && self.source[self.position..]
                .chars()
                .next()
                .unwrap()
                .is_whitespace()
        {
            let c = self.source[self.position..].chars().next().unwrap();
            if c == '\n' {
                self.line_num += 1;
                self.col_num = 1;
            } else {
                self.col_num += 1;
            }
            self.position += 1;
        }
    }

    // Gets the next sequence of alpha
    fn next_alpha_token(&mut self) -> Result<Token, ScannerError> {
        // The first character must be alphabetic or _
        assert!(self.is_alpha(self.peek()));
        let start_pos = self.position;
        let mut curr_pos = start_pos + 1; // Exclusive
        loop {
            // We want to consume more characters until we reach a non-alphanumeric character. curr_pos is the index of the first character we do NOT include.
            // If we're past the end or have gotten to a non-alphanumeric character, break out of the loop
            if curr_pos >= self.source.len()
                || !self.is_alphanumeric(self.source.chars().nth(curr_pos).unwrap())
            {
                break;
            }
            curr_pos += 1;
        }

        let curr_slice = &self.source[start_pos..curr_pos];
        let curr_str = curr_slice.to_string();

        let token_type = match curr_slice {
            "bool" => TokenType::Bool,
            "true" => TokenType::True,
            "false" => TokenType::False,
            "int" => TokenType::Int,
            "long" => TokenType::Long,
            "void" => TokenType::Void,
            "if" => TokenType::If,
            "else" => TokenType::Else,
            "for" => TokenType::For,
            "while" => TokenType::While,
            "continue" => TokenType::Continue,
            "break" => TokenType::Break,
            "return" => TokenType::Return,
            "import" => TokenType::Import,
            "len" => TokenType::Len,
            _ => TokenType::Identifier,
        };

        let token = Token::new(token_type, curr_str, self.line_num, self.col_num);
        self.position = curr_pos;
        // Line number should stay the same.
        self.col_num += curr_slice.len();
        return Ok(token);
    }

    // TODO: what happens when newline?
    fn next_char_literal(&mut self) -> Result<Token, ScannerError> {
        assert!(self.peek() == '\'');
        let mut literal_length = 1; // Excludes the surrounding ' characters
                                    // Need a valid char next
        if self.position + 1 >= self.source.len() {
            // Error -- not enough chars to continue! Not a valid char literal
            return Err(ScannerError::UnterminatedCharLiteral(ErrorInfo {
                loc: Location {
                    line: self.line_num,
                    col: self.col_num,
                },
                offender: '\''.to_string(),
                advance_length: 1,
            }));
        }

        let c = self.peek_nth(1); // Look another character further
                                  // We could have an escape sequence, though!
        if c == '\\' {
            if self.position + 2 >= self.source.len() {
                // Error: nothing follows this escape sequence!
                return Err(ScannerError::UnterminatedCharLiteral(ErrorInfo {
                    loc: Location {
                        line: self.line_num,
                        col: self.col_num,
                    },
                    offender: "'\\".to_string(),
                    advance_length: 2,
                }));
            }
            // Get the next one
            let escaped_c = self.peek_nth(2);
            match escaped_c {
                '"' | '\\' | '\'' | 't' | 'n' | 'r' | 'f' => {}
                _ => {
                    // Error: did not escape a valid character
                    return Err(ScannerError::InvalidEscapeSequence(ErrorInfo {
                        loc: Location {
                            line: self.line_num,
                            col: self.col_num + 2,
                        },
                        offender: format!("'\\{}", escaped_c),
                        advance_length: 3,
                    }));
                }
            }
            literal_length += 1; // The char literal was one character longer than expected
        } else {
            // If not escaped, we check it's in bounds and not the excluded values
            // ' ' is 32, and ~ is 126
            if c < ' ' || c > '~' {
                // Error: not in valid ASCII range
                return Err(ScannerError::InvalidCharacterRange(ErrorInfo {
                    loc: Location {
                        line: self.line_num,
                        col: self.col_num + 1,
                    },
                    offender: c.to_string(),
                    advance_length: 2,
                }));
            }

            if c == '"' || c == '\'' || c == '\\' {
                // Error: these characters must be escaped
                return Err(ScannerError::UnescapedCharacter(ErrorInfo {
                    loc: Location {
                        line: self.line_num,
                        col: self.col_num + 1,
                    },
                    offender: c.to_string(),
                    advance_length: 2,
                }));
            }
        }

        // One last check: is the last char another '?
        if self.position + literal_length + 1 >= self.source.len() {
            // Error -- not enough chars to continue! Not a valid char literal
            return Err(ScannerError::UnterminatedCharLiteral(ErrorInfo {
                loc: Location {
                    line: self.line_num,
                    col: self.col_num,
                },
                offender: "'".to_string(),
                advance_length: 1,
            }));
        }

        let next_c = self.peek_nth(literal_length + 1);
        if next_c != '\'' {
            return Err(ScannerError::CharLiteralTooLong(ErrorInfo {
                loc: Location {
                    line: self.line_num,
                    col: self.col_num + literal_length + 1,
                },
                offender: next_c.to_string(),
                advance_length: literal_length + 2,
            }));
        }

        // This is a valid char literal! Let's emit it.

        let total_length = literal_length + 2;
        let start_pos = self.position;
        let end_pos = start_pos + total_length;

        let token = Token::new(
            TokenType::CharLiteral,
            self.source[start_pos..end_pos].to_string(),
            self.line_num,
            self.col_num,
        );
        self.position = end_pos;
        // Line number should stay the same.
        self.col_num += total_length;
        return Ok(token);
    }

    fn next_string_literal(&mut self) -> Result<Token, ScannerError> {
        assert!(self.peek() == '\"');
        let mut literal_length = 0; // Excludes surrounding " characters
                                    // Strings are sequences of chars, but they can be empty
                                    // Consume characters until we hit another " character
        loop {
            if self.position + literal_length + 1 >= self.source.len() {
                // Error -- not enough chars to continue! Not a valid string literal
                return Err(ScannerError::UnterminatedStringLiteral(ErrorInfo {
                    loc: Location {
                        line: self.line_num,
                        col: self.col_num,
                    },
                    offender: "\"".to_string(),
                    advance_length: 1,
                }));
            }
            let c = self.peek_nth(literal_length + 1); // Look another character further

            if c == '\"' {
                break;
            } else if c == '\\' {
                // This is an escaped sequence. What follows?
                let escaped_c = self.peek_nth(literal_length + 2);
                match escaped_c {
                    '"' | '\\' | '\'' | 't' | 'n' | 'r' | 'f' => {}
                    _ => {
                        // Error: did not escape a valid character
                        return Err(ScannerError::InvalidEscapeSequence(ErrorInfo {
                            loc: Location {
                                line: self.line_num,
                                col: self.col_num + literal_length + 2,
                            },
                            offender: format!("\\{}", escaped_c),
                            advance_length: literal_length + 3,
                        }));
                    }
                }
                literal_length += 2; // The char literal was one character longer than expected
            } else {
                if c < ' ' || c > '~' {
                    // Error: not in valid ASCII range
                    return Err(ScannerError::InvalidCharacterRange(ErrorInfo {
                        loc: Location {
                            line: self.line_num,
                            col: self.col_num + literal_length + 1,
                        },
                        offender: c.to_string(),
                        advance_length: literal_length + 2,
                    }));
                }

                // TODO: get rid of "?
                if c == '"' || c == '\'' || c == '\\' {
                    // Error: these characters must be escaped
                    return Err(ScannerError::UnescapedCharacter(ErrorInfo {
                        loc: Location {
                            line: self.line_num,
                            col: self.col_num + literal_length + 1,
                        },
                        offender: c.to_string(),
                        advance_length: literal_length + 2,
                    }));
                }
                // Otherwise, we're in the valid range! (for a single character)
                literal_length += 1;
            }
        }

        // This is a valid string literal! Let's emit it.
        let total_length = literal_length + 2;
        let start_pos = self.position;
        let end_pos = start_pos + total_length;

        let token = Token::new(
            TokenType::StringLiteral,
            self.source[start_pos..end_pos].to_string(),
            self.line_num,
            self.col_num,
        );
        self.position = end_pos;
        // Line number should stay the same.
        self.col_num += total_length;
        return Ok(token);
    }

    fn next_hexlike_literal(&mut self) -> Result<Token, ScannerError> {
        // Must start with 0x in order to call function
        assert!(self.peek() == '0' && self.peek_nth(1) == 'x');
        let mut literal_length = 2;
        // We must also have the next digit is a hex digit
        if self.position + 2 >= self.source.len() {
            // We only have 0x left in the stream, there isn't enough left
            return Err(ScannerError::InvalidHexLiteral(ErrorInfo {
                loc: Location {
                    line: self.line_num,
                    col: self.col_num,
                },
                offender: self.source[self.position..self.position + 2].to_string(),
                advance_length: 2,
            }));
        }
        if !self.is_hex(self.peek_nth(2)) {
            // 0x followed by a non-hex digit
            return Err(ScannerError::InvalidHexLiteral(ErrorInfo {
                loc: Location {
                    line: self.line_num,
                    col: self.col_num,
                },
                offender: self.source[self.position..self.position + 3].to_string(),
                advance_length: 3,
            }));
        }
        literal_length += 1;
        let mut is_long = false;
        // Consume until we hit a non-hex character or L
        loop {
            if self.position + literal_length >= self.source.len() {
                // Not enough chars to continue, so we break out
                break;
            }
            let c = self.peek_nth(literal_length); // Look another character further

            // This is the end of a long literal
            if c == 'L' {
                is_long = true;
                literal_length += 1;
                break;
            }

            // Not hex? Leave
            if !self.is_hex(c) {
                break;
            }

            // Otherwise, keep going
            literal_length += 1;
        }

        // Let's emit this hex character
        let total_length = literal_length;
        let start_pos = self.position;
        let end_pos = start_pos + total_length;

        let token = Token::new(
            if is_long {
                TokenType::HexLongLiteral
            } else {
                TokenType::HexLiteral
            },
            self.source[start_pos..end_pos].to_string(),
            self.line_num,
            self.col_num,
        );
        self.position = end_pos;
        // Line number should stay the same.
        self.col_num += total_length;
        return Ok(token);
    }

    fn next_decimallike_literal(&mut self) -> Result<Token, ScannerError> {
        // Must start with digit in order to call function
        assert!(self.is_digit(self.peek()));

        let mut literal_length = 1;
        let mut is_long = false;
        // Consume until we hit a non-digit character or L
        loop {
            if self.position + literal_length >= self.source.len() {
                // Not enough chars to continue, so we break out
                break;
            }
            let c = self.peek_nth(literal_length); // Look another character further

            // This is the end of a long literal
            if c == 'L' {
                is_long = true;
                literal_length += 1;
                break;
            }

            // Not digit? Leave
            if !self.is_digit(c) {
                break;
            }

            // Otherwise, keep going
            literal_length += 1;
        }

        // Let's emit this hex character
        let total_length = literal_length;
        let start_pos = self.position;
        let end_pos = start_pos + total_length;

        let token = Token::new(
            if is_long {
                TokenType::DecimalLongLiteral
            } else {
                TokenType::DecimalLiteral
            },
            self.source[start_pos..end_pos].to_string(),
            self.line_num,
            self.col_num,
        );
        self.position = end_pos;
        // Line number should stay the same.
        self.col_num += total_length;
        return Ok(token);
    }

    fn next_logical_op(&mut self) -> Result<Token, ScannerError> {
        let first_char = self.peek();
        assert!(first_char == '&' || first_char == '|');
        // must be && or ||
        if self.position + 1 >= self.source.len() {
            // Error: expected &&/|| but got &/| + end of file
            return Err(ScannerError::IncompleteLogicalOperator(ErrorInfo {
                loc: Location {
                    line: self.line_num,
                    col: self.col_num,
                },
                offender: first_char.to_string(),
                advance_length: 1,
            }));
        }
        if self.peek_nth(1) != first_char {
            // Error: expected &&/|| but got &/| + smth else
            return Err(ScannerError::IncompleteLogicalOperator(ErrorInfo {
                loc: Location {
                    line: self.line_num,
                    col: self.col_num,
                },
                offender: format!("{}{}", first_char, self.peek_nth(1)),
                advance_length: 2,
            }));
        }

        let token = Token::new(
            if first_char == '&' {
                TokenType::LogicalAnd
            } else {
                TokenType::LogicalOr
            },
            self.source[self.position..self.position + 2].to_string(),
            self.line_num,
            self.col_num,
        );
        self.position += 2;
        // Line number should stay the same.
        self.col_num += 2;
        return Ok(token);
    }

    fn next_op(&mut self) -> Result<Token, ScannerError> {
        let first_char = self.peek();
        assert!(matches!(
            first_char,
            '<' | '>' | '+' | '-' | '*' | '/' | '%'
        ));
        // for all of these, they could also be their _= variants
        // for +-, could be ++ and --

        // If this is the end of stream, must be single character
        if self.position + 1 >= self.source.len() {
            let token = Token::new(
                match first_char {
                    '<' => TokenType::LessThan,
                    '>' => TokenType::GreaterThan,
                    '+' => TokenType::Plus,
                    '-' => TokenType::Minus,
                    '*' => TokenType::Multiply,
                    '/' => TokenType::Divide,
                    '%' => TokenType::Modulo,
                    _ => TokenType::Invalid, // should never get here tho
                },
                first_char.to_string(),
                self.line_num,
                self.col_num,
            );
            self.position += 1;
            // Line number should stay the same.
            self.col_num += 1;
            return Ok(token);
        }

        let next_char = self.peek_nth(1);
        // If there's an extra character, check if it's an equal sign
        if next_char == '=' {
            let token = Token::new(
                match first_char {
                    '<' => TokenType::LessThanEqualTo,
                    '>' => TokenType::GreaterThanEqualTo,
                    '+' => TokenType::PlusAssign,
                    '-' => TokenType::MinusAssign,
                    '*' => TokenType::MultiplyAssign,
                    '/' => TokenType::DivideAssign,
                    '%' => TokenType::ModuloAssign,
                    _ => TokenType::Invalid, // should never get here tho
                },
                self.source[self.position..self.position + 2].to_string(),
                self.line_num,
                self.col_num,
            );
            self.position += 2;
            // Line number should stay the same.
            self.col_num += 2;
            return Ok(token);
        }

        // We have extra characters but they're NOT equal signs.
        // Might be increment/decrement
        if (first_char == '+' || first_char == '-') && first_char == next_char {
            let token: Token = Token::new(
                if first_char == '+' {
                    TokenType::Increment
                } else {
                    TokenType::Decrement
                },
                self.source[self.position..self.position + 2].to_string(),
                self.line_num,
                self.col_num,
            );
            self.position += 2;
            // Line number should stay the same.
            self.col_num += 2;
            return Ok(token);
        }

        // Extra characters, but not increment/decrement. We can just emit the raw thing
        let token = Token::new(
            match first_char {
                '<' => TokenType::LessThan,
                '>' => TokenType::GreaterThan,
                '+' => TokenType::Plus,
                '-' => TokenType::Minus,
                '*' => TokenType::Multiply,
                '/' => TokenType::Divide,
                '%' => TokenType::Modulo,
                _ => TokenType::Invalid, // should never get here tho
            },
            first_char.to_string(),
            self.line_num,
            self.col_num,
        );
        self.position += 1;
        // Line number should stay the same.
        self.col_num += 1;
        return Ok(token);
    }

    fn next_equal_op(&mut self) -> Result<Token, ScannerError> {
        let first_char = self.peek();
        assert!(first_char == '=');
        // If end of stream or next char is not '=', must be single character =
        if self.position + 1 >= self.source.len() || self.peek_nth(1) != '=' {
            let token = Token::new(
                TokenType::Assign,
                first_char.to_string(),
                self.line_num,
                self.col_num,
            );
            self.position += 1;
            // Line number should stay the same.
            self.col_num += 1;
            return Ok(token);
        }
        // Must be ==
        let token = Token::new(
            TokenType::EqualCompare,
            self.source[self.position..self.position + 2].to_string(),
            self.line_num,
            self.col_num,
        );
        self.position += 2;
        // Line number should stay the same.
        self.col_num += 2;
        return Ok(token);
    }

    // must be called when first char is !, returns ! or !=
    fn next_excl_op(&mut self) -> Result<Token, ScannerError> {
        let first_char = self.peek();
        assert!(first_char == '!');
        // If not enough or the next one isn't =, we know it must be ! by itself
        if self.position + 1 >= self.source.len() || self.peek_nth(1) != '=' {
            let token = Token::new(
                TokenType::Exclamation,
                first_char.to_string(),
                self.line_num,
                self.col_num,
            );
            self.position += 1;
            self.col_num += 1;
            return Ok(token);
        }

        let token = Token::new(
            TokenType::NotEqualCompare,
            self.source[self.position..self.position + 2].to_string(),
            self.line_num,
            self.col_num,
        );
        self.position += 2;
        self.col_num += 2;
        return Ok(token);
    }

    fn next_delimiter(&mut self) -> Result<Token, ScannerError> {
        let first_char = self.peek();
        let token_type = match first_char {
            ';' => TokenType::Semicolon,
            ',' => TokenType::Comma,
            '(' => TokenType::LeftParen,
            ')' => TokenType::RightParen,
            '{' => TokenType::LeftCurlyBrace,
            '}' => TokenType::RightCurlyBrace,
            '[' => TokenType::LeftSquareBrace,
            ']' => TokenType::RightSquareBrace,
            _ => TokenType::Invalid,
        };
        assert!(token_type != TokenType::Invalid);
        let token = Token::new(
            token_type,
            first_char.to_string(),
            self.line_num,
            self.col_num,
        );
        self.position += 1;
        self.col_num += 1;
        return Ok(token);
    }

    fn next_token(&mut self) -> Result<Token, ScannerError> {
        self.skip_whitespace();
        if self.is_at_end() {
            return Err(ScannerError::EndOfFile(ErrorInfo {
                loc: Location {
                    line: self.line_num,
                    col: self.col_num,
                },
                offender: "".to_string(),
                advance_length: 0,
            }));
        }

        let first_char = self.peek();

        // This covers keywords and identifiers
        if self.is_alpha(first_char) {
            return self.next_alpha_token();
        }

        return match first_char {
            '\'' => self.next_char_literal(),
            '\"' => self.next_string_literal(),
            '0' => {
                // If it's 0x, then it's a hex literal
                if self.position + 1 < self.source.len() && self.peek_nth(1) == 'x' {
                    self.next_hexlike_literal()
                } else {
                    self.next_decimallike_literal()
                }
            }
            '1'..='9' => self.next_decimallike_literal(),
            '&' | '|' => self.next_logical_op(),
            '<' | '>' | '+' | '-' | '*' | '/' | '%' => self.next_op(),
            '=' => self.next_equal_op(),
            '!' => self.next_excl_op(),
            ';' | ',' | '(' | ')' | '[' | ']' | '{' | '}' => self.next_delimiter(),
            _ => Err(ScannerError::UnrecognizedChar(ErrorInfo {
                loc: Location {
                    line: self.line_num,
                    col: self.col_num,
                },
                offender: self.peek().to_string(),
                advance_length: 1,
            })),
        };
    }

    pub fn tokenize(&mut self) -> Result<Vec<Token>, ScannerError> {
        let mut tokens = Vec::new();
        loop {
            match self.next_token() {
                Ok(token) => tokens.push(token),
                Err(ScannerError::EndOfFile(_)) => break,
                Err(e) => return Err(e),
            }
        }
        Ok(tokens)
    }

    pub fn write_to_file(&mut self, mut writer: Box<dyn std::io::Write>) {
        let mut err = false;
        loop {
            match self.next_token() {
                Ok(token) => {
                    let extra_info = match token.token_type {
                        TokenType::Identifier => "IDENTIFIER",
                        TokenType::CharLiteral => "CHARLITERAL",
                        TokenType::StringLiteral => "STRINGLITERAL",
                        TokenType::HexLiteral | TokenType::DecimalLiteral => "INTLITERAL",
                        TokenType::HexLongLiteral | TokenType::DecimalLongLiteral => "LONGLITERAL",
                        TokenType::True | TokenType::False => "BOOLEANLITERAL",
                        _ => "",
                    };
                    if extra_info.is_empty() {
                        writeln!(writer, "{} {}", token.line, token.lexeme).unwrap()
                    } else {
                        writeln!(writer, "{} {} {}", token.line, extra_info, token.lexeme).unwrap()
                    }
                }
                Err(ScannerError::EndOfFile { .. }) => {
                    break;
                }
                Err(e) => {
                    writeln!(
                        writer,
                        "{} at line {}:{}: {}",
                        e.name(),
                        e.location().line,
                        e.location().col,
                        e
                    )
                    .unwrap();
                    match e {
                        ScannerError::UnterminatedCharLiteral(info)
                        | ScannerError::CharLiteralTooLong(info)
                        | ScannerError::InvalidEscapeSequence(info)
                        | ScannerError::InvalidCharacterRange(info)
                        | ScannerError::UnescapedCharacter(info)
                        | ScannerError::UnterminatedStringLiteral(info)
                        | ScannerError::InvalidHexLiteral(info)
                        | ScannerError::IncompleteLogicalOperator(info)
                        | ScannerError::EndOfFile(info)
                        | ScannerError::UnrecognizedChar(info) => {
                            self.position += info.advance_length;
                        }
                    }
                    err = true;
                }
            }
        }
        if err {
            std::process::exit(1);
        }
    }
}
