use std::ops::Add;

use crate::parser::errors::*;
use crate::parser::types::*;
use crate::scanner::tokens::{Token, TokenType};

pub struct Parser {
    source: Vec<Token>,
    position: usize,
}

// TODO: some of these are greedy and might hit the end of the file

// Double checks!
// has_* functions must not advance self.position!! TODO check again
// parse_ will advance self.position
// also, all parsers must assert their has methods
// parse_* methods can use unwrap, because they're confident they will be successful
impl Parser {
    pub fn new(source: Vec<Token>) -> Parser {
        Parser {
            source,
            position: 0,
        }
    }

    // find all usages of this, and make sure they all call it with a valid index
    fn error_info_from_index(&self, index: usize) -> ErrorInfo {
        assert!(index < self.source.len());
        let token = &self.source[index];
        ErrorInfo {
            line: token.line,
            col: token.column,
            lexeme: token.lexeme.clone(),
        }
    }

    // This is now implicit in peek?
    fn finished(&self) -> bool {
        self.position >= self.source.len()
    }

    fn peek(&self) -> Option<Token> {
        if self.position >= self.source.len() {
            None
        } else {
            Some(self.source[self.position].clone())
        }
    }

    // Parse any token

    // Returns None if there is no token to be consumed.
    fn parse_token(&mut self) -> Option<Token> {
        if let Some(token) = self.peek() {
            self.position += 1;
            return Some(token);
        }
        return None;
    }

    // Basic literals

    fn has_string_literal(&self) -> bool {
        if let Some(token) = self.peek() {
            return token.token_type == TokenType::StringLiteral;
        }
        return false;
    }

    fn parse_string_literal(&mut self) -> StringLiteral {
        assert!(self.has_string_literal());
        let lit = StringLiteral {
            token: self.peek().unwrap(),
        };
        self.position += 1;
        return lit;
    }

    fn has_char_literal(&self) -> bool {
        if let Some(token) = self.peek() {
            return token.token_type == TokenType::CharLiteral;
        }
        return false;
    }

    fn parse_char_literal(&mut self) -> CharLiteral {
        assert!(self.has_char_literal());
        let lit = CharLiteral {
            token: self.peek().unwrap(),
        };
        self.position += 1;
        return lit;
    }

    fn has_bool_literal(&self) -> bool {
        if let Some(token) = self.peek() {
            return match token.token_type {
                TokenType::True | TokenType::False => true,
                _ => false,
            };
        }
        return false;
    }

    fn parse_bool_literal(&mut self) -> BoolLiteral {
        assert!(self.has_bool_literal());
        let lit = BoolLiteral {
            token: self.peek().unwrap(),
        };
        self.position += 1;
        return lit;
    }

    fn has_long_literal(&self) -> bool {
        if let Some(token) = self.peek() {
            return match token.token_type {
                TokenType::DecimalLongLiteral | TokenType::HexLongLiteral => true,
                _ => false,
            };
        }
        return false;
    }

    fn parse_long_literal(&mut self) -> LongLiteral {
        assert!(self.has_long_literal());
        let lit = LongLiteral {
            token: self.peek().unwrap(),
        };
        self.position += 1;
        return lit;
    }

    fn has_int_literal(&self) -> bool {
        if let Some(token) = self.peek() {
            return match token.token_type {
                TokenType::DecimalLiteral | TokenType::HexLiteral => true,
                _ => false,
            };
        }
        return false;
    }

    fn parse_int_literal(&mut self) -> IntLiteral {
        assert!(self.has_int_literal());
        let lit = IntLiteral {
            token: self.peek().unwrap(),
        };
        self.position += 1;
        return lit;
    }

    // Identifiers and literals
    fn has_identifier(&self) -> bool {
        if let Some(token) = self.peek() {
            return token.token_type == TokenType::Identifier;
        }
        return false;
    }

    fn parse_identifier(&mut self) -> Identifier {
        assert!(self.has_identifier());
        let id = Identifier {
            token: self.peek().unwrap(),
        };
        self.position += 1;
        return id;
    }

    fn has_literal(&self) -> bool {
        return self.has_int_literal()
            || self.has_long_literal()
            || self.has_char_literal()
            || self.has_bool_literal();
    }

    fn parse_literal(&mut self) -> Literal {
        assert!(self.has_literal());
        return if self.has_int_literal() {
            Literal::Int(self.parse_int_literal())
        } else if self.has_long_literal() {
            Literal::Long(self.parse_long_literal())
        } else if self.has_char_literal() {
            Literal::Char(self.parse_char_literal())
        } else if self.has_bool_literal() {
            Literal::Bool(self.parse_bool_literal())
        } else {
            panic!("should never get here -- literals are one of ints, longs, chars, bools")
        };
    }

    // Types that precede fields and methods
    fn has_type(&self) -> bool {
        if let Some(token) = self.peek() {
            return match token.token_type {
                TokenType::Int | TokenType::Long | TokenType::Bool => true,
                _ => false,
            };
        }
        return false;
    }

    fn parse_type(&mut self) -> Type {
        assert!(self.has_type());
        let typ = Type {
            token: self.peek().unwrap(),
        };
        self.position += 1;
        return typ;
    }

    fn has_return_type(&self) -> bool {
        if self.has_type() {
            return true;
        }
        if let Some(token) = self.peek() {
            return token.token_type == TokenType::Void;
        }
        return false;
    }

    fn parse_return_type(&mut self) -> ReturnType {
        assert!(self.has_return_type());
        let token = self.peek().unwrap();

        let typ = if token.token_type == TokenType::Void {
            ReturnType::Empty(token)
        } else {
            ReturnType::Value(Type { token })
        };

        self.position += 1;
        return typ;
    }

    // Below here, we start to get into multi-token definitions.
    // Previously, either the grammar item was present or not.
    // But here, we can have malformed grammar items -- this signifies that something is wrong, not just that the thing isn't present

    fn handle_array_field_error(
        &mut self,
        pos: usize,
        start_pos: usize,
    ) -> Result<bool, SyntaxError> {
        if pos >= self.source.len() {
            return Err(SyntaxError::EarlyEndOfFile(
                self.error_info_from_index(self.source.len() - 1),
            ));
        }
        self.position = start_pos;
        Err(SyntaxError::InvalidArrayFieldDecl(
            self.error_info_from_index(pos),
        ))
    }

    // Array field declarations
    fn has_array_field_decl(&mut self) -> Result<bool, SyntaxError> {
        // Need identifier, then square brace, then int literal, then square brace
        if !self.has_identifier() {
            return Ok(false);
        }

        let start_pos = self.position;
        self.position += 1;

        let Some(token) = self.peek() else {
            self.position = start_pos;
            return Ok(false); // nothing past this -- we just have an identifier at the end, which could be fine
        };

        if token.token_type != TokenType::LeftSquareBrace {
            self.position = start_pos;
            return Ok(false); // we got a different token, which just means that it was an identifier followed by smth else
        }

        // good so far -- commit point! this couldn't be anything else, so if we mess up we know smth is wrong
        // TODO: this is not true, it could be a location. I don't know if this actually matters (they're used in diff places) but can't hurt
        self.position += 1;
        if !self.has_int_literal() {
            // at this point, we got the left square brace but not the int literal. malformed field declaration
            return self.handle_array_field_error(self.position, start_pos);
        }

        self.position += 1;
        // If we didn't get anything, throw error
        let Some(token) = self.peek() else {
            return self.handle_array_field_error(self.position + 1, start_pos);
            // TODO: when the index passed is out-of-range, handle it and turn into out of bounds error
        };

        if token.token_type != TokenType::RightSquareBrace {
            return self.handle_array_field_error(self.position + 1, start_pos);
        }

        self.position = start_pos;
        Ok(true)
    }

    fn parse_array_field_decl(&mut self) -> ArrayFieldDecl {
        assert!(matches!(self.has_array_field_decl(), Ok(true)));
        let id = self.parse_identifier();
        let left = self.parse_token().unwrap();
        let size = self.parse_int_literal();
        let right = self.parse_token().unwrap();
        return ArrayFieldDecl {
            id,
            size,
            square_braces: (left, right),
        };
    }

    // Variables

    // the returned usize tells us how many tokens are in the thing of interest
    fn has_variable(&mut self) -> Result<(bool, usize), SyntaxError> {
        let valid_array_field_decl = self.has_array_field_decl()?;
        if valid_array_field_decl {
            return Ok((true, 4));
        }
        if self.has_identifier() {
            return Ok((true, 1));
        }
        return Ok((false, 0));
    }

    fn parse_variable(&mut self) -> Variable {
        let (valid, _) = self
            .has_variable()
            .expect("should have called has_variable previously");
        assert!(valid);
        // either identifier or array field decl
        return if matches!(self.has_array_field_decl(), Ok(true)) {
            Variable::Array(self.parse_array_field_decl())
        } else if self.has_identifier() {
            Variable::Singular(self.parse_identifier())
        } else {
            panic!("should never get here")
        };
    }

    // Field declarations: <type> (<variable>, <variable>, ...);

    fn handle_field_decl_error(
        &mut self,
        pos: usize,
        start_pos: usize,
    ) -> Result<(bool, usize), SyntaxError> {
        if pos >= self.source.len() {
            return Err(SyntaxError::EarlyEndOfFile(
                self.error_info_from_index(self.source.len() - 1),
            ));
        }
        self.position = start_pos;
        Err(SyntaxError::InvalidFieldDecl(
            self.error_info_from_index(pos),
        ))
    }

    fn has_field_decl(&mut self) -> Result<(bool, usize), SyntaxError> {
        // Field declarations are ;
        if !self.has_type() {
            // Might just not be present
            return Ok((false, 0));
        }
        let start_pos = self.position;
        self.position += 1;
        let (var_valid, var_length) = self.has_variable()?;
        if !var_valid {
            // Need at least one variable
            // Error here -- has type, so should be either a field declaration or method declaration. But in this case, it can't be either
            return self.handle_field_decl_error(self.position, start_pos);
        }
        self.position += var_length;
        let mut var_list_length = 1 + var_length; // length of variable list in terms of tokens (1 for type token)
        let mut num_vars = 1;

        // Now, we keep going.
        // Comma then variable
        // Or semicolon
        loop {
            let Some(token) = self.peek() else {
                // field declaration terminated early
                return self.handle_field_decl_error(self.position, start_pos);
            };

            match token.token_type {
                TokenType::Semicolon => {
                    // we've reached the end!
                    // let's roll back self.position
                    var_list_length += 1;
                    self.position = start_pos;
                    return Ok((true, var_list_length)); // +2 for type and ;
                }
                TokenType::Comma => {
                    // keep going! we need to verify that we have another var
                    self.position += 1;
                    var_list_length += 1;
                    let (var_valid, var_length) = self.has_variable()?;
                    if var_valid {
                        self.position += var_length;
                        var_list_length += var_length;
                        num_vars += 1;
                    } else {
                        // comma followed by nonsense
                        return self.handle_field_decl_error(self.position, start_pos);
                    }
                }
                TokenType::LeftParen => {
                    // This is only fine (it's actually a method decl) if we HAVEN'T hit any commas
                    if num_vars == 1 {
                        self.position = start_pos;
                        return Ok((false, 0));
                    }
                    return self.handle_field_decl_error(self.position, start_pos);
                }
                _ => {
                    return self.handle_field_decl_error(self.position, start_pos);
                }
            }
        }
    }

    fn parse_field_decl(&mut self) -> FieldDecl {
        assert!(matches!(self.has_field_decl(), Ok((true, _))));
        // Consume!
        let field_type = self.parse_type();
        let first_var = self.parse_variable();
        let mut vars = vec![first_var];
        let mut commas = Vec::new();

        while self.peek().unwrap().token_type == TokenType::Comma {
            commas.push(self.parse_token().unwrap());
            vars.push(self.parse_variable());
        }

        let semicolon = self.parse_token().unwrap();

        return FieldDecl {
            field_type,
            vars,
            commas,
            semicolon,
        };
    }

    // Expressions

    // hacked grammar such that <expr> -> <expr'> binop <expr> | <expr'>
    // this is right descent?

    // TODO: fix has_expression and has_expression_prime

    // fn has_expression(&mut self) -> Result<(ExpressionType, usize), SyntaxError> {
    //     let (or_expr_type, num_tokens) = self.has_or_expression()?;
    //     if or_expr_type ==
    //     let (expr_prime_type, expr_prime_length) = self.has_expression_prime()?;

    //     if expr_prime_type == ExpressionPrimeType::Invalid {
    //         return Ok((ExpressionType::Invalid, 0)); // equivalent to false, no expression found
    //     }
    //     let start_pos = self.position;
    //     // at the very least, we have a normal expression
    //     // now try to get binary ops -- this is the other case of the union
    //     self.position += expr_prime_length;
    //     let Some(token) = self.peek() else {
    //         // No more tokens left? We just have an expression by itself
    //         self.position = start_pos;
    //         return Ok((ExpressionType::Reg, expr_prime_length));
    //     };

    //     // There's something else, we should check it
    //     let mut total_length = expr_prime_length;
    //     match token.token_type {
    //         TokenType::Plus
    //         | TokenType::Minus
    //         | TokenType::Multiply
    //         | TokenType::Divide
    //         | TokenType::Modulo
    //         | TokenType::LogicalAnd
    //         | TokenType::LogicalOr
    //         | TokenType::EqualCompare
    //         | TokenType::NotEqualCompare
    //         | TokenType::LessThan
    //         | TokenType::GreaterThan
    //         | TokenType::LessThanEqualTo
    //         | TokenType::GreaterThanEqualTo => {
    //             // Try to parse the second operand
    //             self.position += 1;
    //             total_length += 1;
    //             let (expr_type, expr_length) = self.has_expression()?;
    //             if expr_type == ExpressionType::Invalid {
    //                 let pos = self.position;
    //                 if self.finished() {
    //                     return Err(SyntaxError::EarlyEndOfFile(
    //                         self.error_info_from_index(pos - 1),
    //                     ));
    //                 }
    //                 self.position = start_pos;
    //                 return Err(SyntaxError::InvalidBinOpExpression(
    //                     self.error_info_from_index(pos - 1),
    //                 ));
    //             }
    //             self.position = start_pos;
    //             total_length += expr_length;
    //             return Ok((ExpressionType::BinOp, total_length)); // success!
    //         }
    //         _ => {
    //             self.position = start_pos;
    //             return Ok((ExpressionType::Reg, expr_prime_length)); // no binary op, so we just return expression by itself
    //         }
    //     }
    // }

    // fn parse_expression(&mut self) -> Expression {
    //     let (expr_type, _) = self
    //         .has_expression()
    //         .expect("has_expression should have been called previously");
    //     assert!(expr_type != ExpressionType::Invalid);
    //     match expr_type {
    //         ExpressionType::Invalid => panic!("should never get here"),
    //         ExpressionType::BinOp => Expression::BinOp(BinOp {
    //             left: self.parse_expression_prime(),
    //             op: self.parse_token().unwrap(),
    //             right: Box::new(self.parse_expression()),
    //         }),
    //         ExpressionType::Reg => Expression::Reg(self.parse_expression_prime()),
    //     }
    // }

    fn has_expression(&mut self) -> Result<(ExpressionType, usize), SyntaxError> {
        // First, try or expression
        let (or_expr_type, num_tokens) = self.has_or_expression()?;
        // No or expression? Must be invalid, we need at least one.
        if or_expr_type == OrExpressionType::Invalid {
            return Ok((ExpressionType::Invalid, 0));
        }
        return Ok((ExpressionType::Or, num_tokens));
    }

    fn parse_expression(&mut self) -> Expression {
        let (expr_type, _) = self
            .has_expression()
            .expect("has_expression should have been called previously");
        assert!(expr_type != ExpressionType::Invalid);
        match expr_type {
            ExpressionType::Invalid => {
                panic!("should never get here, error in calling method")
            }
            ExpressionType::Or => Expression::OrExpression(self.parse_or_expression()),
        }
    }

    fn has_or_expression(&mut self) -> Result<(OrExpressionType, usize), SyntaxError> {
        // First, try and expression
        let (and_expr_type, num_left_tokens) = self.has_and_expression()?;
        // No and expression? Must be invalid, we need at least one.
        if and_expr_type == AndExpressionType::Invalid {
            return Ok((OrExpressionType::Invalid, 0));
        }
        let start_pos = self.position;
        let mut total_length = 0;
        self.position += num_left_tokens;
        total_length += num_left_tokens;
        // Check for or op
        let Some(token) = self.peek() else {
            // we just have and expr
            self.position = start_pos;
            return Ok((OrExpressionType::AndExpression, num_left_tokens));
        };
        match token.token_type {
            TokenType::LogicalOr => {
                // we need or expression on right
                self.position += 1;
                total_length += 1;
                let (or_expr_type, num_right_tokens) = self.has_or_expression()?;
                if or_expr_type == OrExpressionType::Invalid {
                    self.position = start_pos;
                    return Ok((OrExpressionType::AndExpression, num_left_tokens));
                }
                self.position = start_pos;
                total_length += num_right_tokens;
                return Ok((OrExpressionType::ConcreteOr, total_length));
            }
            _ => {
                self.position = start_pos;
                return Ok((OrExpressionType::AndExpression, num_left_tokens));
            }
        };
    }

    fn parse_or_expression(&mut self) -> OrExpression {
        let (or_expr_type, _) = self
            .has_or_expression()
            .expect("has_or_expression should have been called previously");
        assert!(or_expr_type != OrExpressionType::Invalid);
        match or_expr_type {
            OrExpressionType::Invalid => {
                panic!("should never get here, error in calling method")
            }
            OrExpressionType::ConcreteOr => OrExpression::ConcreteOr(ConcreteOrExpression {
                left: self.parse_and_expression(),
                op: self.parse_token().unwrap(),
                right: Box::new(self.parse_or_expression()),
            }),
            OrExpressionType::AndExpression => {
                OrExpression::AndExpression(self.parse_and_expression())
            }
        }
    }

    fn has_and_expression(&mut self) -> Result<(AndExpressionType, usize), SyntaxError> {
        // First, try eq expression
        let (eq_expr_type, num_left_tokens) = self.has_eq_expression()?;
        // No eq expression? Must be invalid, we need at least one.
        if eq_expr_type == EqExpressionType::Invalid {
            return Ok((AndExpressionType::Invalid, 0));
        }
        let start_pos = self.position;
        let mut total_length = 0;
        self.position += num_left_tokens;
        total_length += num_left_tokens;
        // Check for and op
        let Some(token) = self.peek() else {
            // we just have eq expr
            self.position = start_pos;
            return Ok((AndExpressionType::EqExpression, num_left_tokens));
        };
        match token.token_type {
            TokenType::LogicalAnd => {
                // we need and expression on right
                self.position += 1;
                total_length += 1;
                let (and_expr_type, num_right_tokens) = self.has_and_expression()?;
                if and_expr_type == AndExpressionType::Invalid {
                    self.position = start_pos;
                    return Ok((AndExpressionType::EqExpression, num_left_tokens));
                }
                self.position = start_pos;
                total_length += num_right_tokens;
                return Ok((AndExpressionType::ConcreteAnd, total_length));
            }
            _ => {
                self.position = start_pos;
                return Ok((AndExpressionType::EqExpression, num_left_tokens));
            }
        };
    }

    fn parse_and_expression(&mut self) -> AndExpression {
        let (and_expr_type, _) = self
            .has_and_expression()
            .expect("has_and_expression should have been called previously");
        assert!(and_expr_type != AndExpressionType::Invalid);
        match and_expr_type {
            AndExpressionType::Invalid => {
                panic!("should never get here, error in calling method")
            }
            AndExpressionType::ConcreteAnd => AndExpression::ConcreteAnd(ConcreteAndExpression {
                left: self.parse_eq_expression(),
                op: self.parse_token().unwrap(),
                right: Box::new(self.parse_and_expression()),
            }),
            AndExpressionType::EqExpression => {
                AndExpression::EqExpression(self.parse_eq_expression())
            }
        }
    }

    fn has_eq_expression(&mut self) -> Result<(EqExpressionType, usize), SyntaxError> {
        // First, try rel expression
        let (rel_expr_type, num_left_tokens) = self.has_rel_expression()?;
        // No rel expression? Must be invalid, we need at least one.
        if rel_expr_type == RelExpressionType::Invalid {
            return Ok((EqExpressionType::Invalid, 0));
        }
        let start_pos = self.position;
        let mut total_length = 0;
        self.position += num_left_tokens;
        total_length += num_left_tokens;
        // Check for eq op
        let Some(token) = self.peek() else {
            // we just have rel expr
            self.position = start_pos;
            return Ok((EqExpressionType::RelExpression, num_left_tokens));
        };
        match token.token_type {
            TokenType::EqualCompare | TokenType::NotEqualCompare => {
                // we need eq expression on right
                self.position += 1;
                total_length += 1;
                let (eq_expr_type, num_right_tokens) = self.has_eq_expression()?;
                if eq_expr_type == EqExpressionType::Invalid {
                    self.position = start_pos;
                    return Ok((EqExpressionType::RelExpression, num_left_tokens));
                }
                self.position = start_pos;
                total_length += num_right_tokens;
                return Ok((EqExpressionType::ConcreteEq, total_length));
            }
            _ => {
                self.position = start_pos;
                return Ok((EqExpressionType::RelExpression, num_left_tokens));
            }
        };
    }

    fn parse_eq_expression(&mut self) -> EqExpression {
        let (eq_expr_type, _) = self
            .has_eq_expression()
            .expect("has_eq_expression should have been called previously");
        assert!(eq_expr_type != EqExpressionType::Invalid);
        match eq_expr_type {
            EqExpressionType::Invalid => {
                panic!("should never get here, error in calling method")
            }
            EqExpressionType::ConcreteEq => EqExpression::ConcreteEq(ConcreteEqExpression {
                left: self.parse_rel_expression(),
                op: self.parse_token().unwrap(),
                right: Box::new(self.parse_eq_expression()),
            }),
            EqExpressionType::RelExpression => {
                EqExpression::RelExpression(self.parse_rel_expression())
            }
        }
    }

    fn has_rel_expression(&mut self) -> Result<(RelExpressionType, usize), SyntaxError> {
        // First, try add expression
        let (add_expr_type, num_left_tokens) = self.has_add_expression()?;
        // No add expression? Must be invalid, we need at least one.
        if add_expr_type == AddExpressionType::Invalid {
            return Ok((RelExpressionType::Invalid, 0));
        }
        let start_pos = self.position;
        let mut total_length = 0;
        self.position += num_left_tokens;
        total_length += num_left_tokens;
        // Check for rel op
        let Some(token) = self.peek() else {
            // we just have add expr
            self.position = start_pos;
            return Ok((RelExpressionType::AddExpression, num_left_tokens));
        };
        match token.token_type {
            TokenType::LessThan
            | TokenType::LessThanEqualTo
            | TokenType::GreaterThan
            | TokenType::GreaterThanEqualTo => {
                // we need rel expression on right
                self.position += 1;
                total_length += 1;
                let (rel_expr_type, num_right_tokens) = self.has_rel_expression()?;
                if rel_expr_type == RelExpressionType::Invalid {
                    self.position = start_pos;
                    return Ok((RelExpressionType::AddExpression, num_left_tokens));
                }
                self.position = start_pos;
                total_length += num_right_tokens;
                return Ok((RelExpressionType::ConcreteRel, total_length));
            }
            _ => {
                self.position = start_pos;
                return Ok((RelExpressionType::AddExpression, num_left_tokens));
            }
        };
    }

    fn parse_rel_expression(&mut self) -> RelExpression {
        let (rel_expr_type, _) = self
            .has_rel_expression()
            .expect("has_rel_expression should have been called previously");
        assert!(rel_expr_type != RelExpressionType::Invalid);
        match rel_expr_type {
            RelExpressionType::Invalid => {
                panic!("should never get here, error in calling method")
            }
            RelExpressionType::ConcreteRel => RelExpression::ConcreteRel(ConcreteRelExpression {
                left: self.parse_add_expression(),
                op: self.parse_token().unwrap(),
                right: Box::new(self.parse_rel_expression()),
            }),
            RelExpressionType::AddExpression => {
                RelExpression::AddExpression(self.parse_add_expression())
            }
        }
    }

    fn has_add_expression(&mut self) -> Result<(AddExpressionType, usize), SyntaxError> {
        // First, try mul expression
        let (mul_expr_type, num_left_tokens) = self.has_mul_expression()?;
        // No mul expression? Must be invalid, we need at least one.
        if mul_expr_type == MulExpressionType::Invalid {
            return Ok((AddExpressionType::Invalid, 0));
        }
        let start_pos = self.position;
        let mut total_length = 0;
        self.position += num_left_tokens;
        total_length += num_left_tokens;
        // Check for add op
        let Some(token) = self.peek() else {
            // we just have mul expr
            self.position = start_pos;
            return Ok((AddExpressionType::MulExpression, num_left_tokens));
        };
        match token.token_type {
            TokenType::Plus | TokenType::Minus => {
                // we need mul expression on right
                self.position += 1;
                total_length += 1;
                let (add_expr_type, num_right_tokens) = self.has_add_expression()?;
                if add_expr_type == AddExpressionType::Invalid {
                    self.position = start_pos;
                    return Ok((AddExpressionType::MulExpression, num_left_tokens));
                }
                self.position = start_pos;
                total_length += num_right_tokens;
                return Ok((AddExpressionType::ConcreteAdd, total_length));
            }
            _ => {
                self.position = start_pos;
                return Ok((AddExpressionType::MulExpression, num_left_tokens));
            }
        };
    }

    fn parse_add_expression(&mut self) -> AddExpression {
        let (add_expr_type, _) = self
            .has_add_expression()
            .expect("has_add_expression should have been called previously");
        assert!(add_expr_type != AddExpressionType::Invalid);
        match add_expr_type {
            AddExpressionType::Invalid => {
                panic!("should never get here, error in calling method")
            }
            AddExpressionType::ConcreteAdd => AddExpression::ConcreteAdd(ConcreteAddExpression {
                left: self.parse_mul_expression(),
                op: self.parse_token().unwrap(),
                right: Box::new(self.parse_add_expression()),
            }),
            AddExpressionType::MulExpression => {
                AddExpression::MulExpression(self.parse_mul_expression())
            }
        }
    }

    fn has_mul_expression(&mut self) -> Result<(MulExpressionType, usize), SyntaxError> {
        // First, try mul expression
        let (cast_expr_type, num_left_tokens) = self.has_cast_expression()?;
        // No cast expression? Must be invalid, we need at least one.
        if cast_expr_type == CastExpressionType::Invalid {
            return Ok((MulExpressionType::Invalid, 0));
        }
        let start_pos = self.position;
        let mut total_length = 0;
        self.position += num_left_tokens;
        total_length += num_left_tokens;
        // Check for mul op
        let Some(token) = self.peek() else {
            // we just have cast expr
            self.position = start_pos;
            return Ok((MulExpressionType::CastExpression, num_left_tokens));
        };
        match token.token_type {
            TokenType::Multiply | TokenType::Divide | TokenType::Modulo => {
                // we need mul expression on right
                self.position += 1;
                total_length += 1;
                let (mul_expr_type, num_right_tokens) = self.has_mul_expression()?;
                if mul_expr_type == MulExpressionType::Invalid {
                    self.position = start_pos;
                    return Ok((MulExpressionType::CastExpression, num_left_tokens));
                }
                self.position = start_pos;
                total_length += num_right_tokens;
                return Ok((MulExpressionType::ConcreteMul, total_length));
            }
            _ => {
                self.position = start_pos;
                return Ok((MulExpressionType::CastExpression, num_left_tokens));
            }
        };
    }

    fn parse_mul_expression(&mut self) -> MulExpression {
        let (mul_expr_type, _) = self
            .has_mul_expression()
            .expect("has_mul_expression should have been called previously");
        assert!(mul_expr_type != MulExpressionType::Invalid);
        match mul_expr_type {
            MulExpressionType::Invalid => {
                panic!("should never get here, error in calling method")
            }
            MulExpressionType::ConcreteMul => MulExpression::ConcreteMul(ConcreteMulExpression {
                left: self.parse_cast_expression(),
                op: self.parse_token().unwrap(),
                right: Box::new(self.parse_mul_expression()),
            }),
            MulExpressionType::CastExpression => {
                MulExpression::CastExpression(self.parse_cast_expression())
            }
        }
    }

    fn has_cast_expression(&mut self) -> Result<(CastExpressionType, usize), SyntaxError> {
        let (has_int_cast, num_tokens) = self.has_int_cast()?;
        if has_int_cast {
            return Ok((CastExpressionType::ConcreteCastInt, num_tokens));
        }

        let (has_long_cast, num_tokens) = self.has_long_cast()?;
        if has_long_cast {
            return Ok((CastExpressionType::ConcreteCastLong, num_tokens));
        }

        let (has_unary_expr, num_tokens) = self.has_unary_expression()?;

        if has_unary_expr != UnaryExpressionType::Invalid {
            return Ok((CastExpressionType::UnaryExpression, num_tokens));
        }

        return Ok((CastExpressionType::Invalid, 0));
    }

    fn parse_cast_expression(&mut self) -> CastExpression {
        let (cast_expr_type, _) = self
            .has_cast_expression()
            .expect("has_cast_expression should have been called previously");
        assert!(cast_expr_type != CastExpressionType::Invalid);
        match cast_expr_type {
            CastExpressionType::Invalid => {
                panic!("should never get here, error in calling method")
            }
            CastExpressionType::ConcreteCastInt => {
                CastExpression::ConcreteCast(CastExpr::Int(self.parse_int_cast()))
            }
            CastExpressionType::ConcreteCastLong => {
                CastExpression::ConcreteCast(CastExpr::Long(self.parse_long_cast()))
            }
            CastExpressionType::UnaryExpression => {
                CastExpression::UnaryExpression(self.parse_unary_expression())
            }
        }
    }

    fn has_unary_expression(&mut self) -> Result<(UnaryExpressionType, usize), SyntaxError> {
        let (has_num_neg, num_tokens) = self.has_numerical_negate()?;
        if has_num_neg {
            return Ok((UnaryExpressionType::ConcreteNegationNumerical, num_tokens));
        }

        let (has_log_neg, num_tokens) = self.has_logical_negate()?;
        if has_log_neg {
            return Ok((UnaryExpressionType::ConcreteNegationLogical, num_tokens));
        }

        let (has_primary_expr, num_tokens) = self.has_primary_expression()?;

        if has_primary_expr != PrimaryExpressionType::Invalid {
            return Ok((UnaryExpressionType::PrimaryExpression, num_tokens));
        }

        return Ok((UnaryExpressionType::Invalid, 0));
    }

    fn parse_unary_expression(&mut self) -> UnaryExpression {
        let (unary_expr_type, _) = self
            .has_unary_expression()
            .expect("has_unary_expression should have been called previously");
        assert!(unary_expr_type != UnaryExpressionType::Invalid);
        match unary_expr_type {
            UnaryExpressionType::Invalid => {
                panic!("should never get here, error in calling method")
            }
            UnaryExpressionType::ConcreteNegationLogical => UnaryExpression::ConcreteNegation(
                NegationExpr::Logical(self.parse_logical_negate()),
            ),
            UnaryExpressionType::ConcreteNegationNumerical => UnaryExpression::ConcreteNegation(
                NegationExpr::Numerical(self.parse_numerical_negate()),
            ),
            UnaryExpressionType::PrimaryExpression => {
                UnaryExpression::PrimaryExpression(self.parse_primary_expression())
            }
        }
    }

    fn has_primary_expression(&mut self) -> Result<(PrimaryExpressionType, usize), SyntaxError> {
        if self.has_literal() {
            return Ok((PrimaryExpressionType::Literal, 1));
        }

        let (method_type, token_length) = self.has_method_call()?;
        if method_type != MethodCallType::Invalid {
            return Ok((PrimaryExpressionType::MethodCall, token_length)); // name and 2 parens
        }

        let (location_type, num_tokens) = self.has_location()?;
        if location_type != LocationType::Invalid {
            return Ok((PrimaryExpressionType::Location, num_tokens));
        }

        let (has_len, num_tokens) = self.has_length_expr()?;
        if has_len {
            return Ok((PrimaryExpressionType::Length, num_tokens));
        }

        let (has_paren, num_tokens) = self.has_parenthesized_expr()?;
        if has_paren {
            return Ok((PrimaryExpressionType::ParenthesizedExpr, num_tokens));
        }

        // If none match, must not be an expression
        return Ok((PrimaryExpressionType::Invalid, 0));
    }

    fn parse_primary_expression(&mut self) -> PrimaryExpression {
        let (expr_type, _) = self
            .has_primary_expression()
            .expect("has_primary_expression should have been called previously");
        assert!(expr_type != PrimaryExpressionType::Invalid);
        match expr_type {
            PrimaryExpressionType::Invalid => {
                panic!("should never get here, error in calling method")
            }
            PrimaryExpressionType::Location => PrimaryExpression::Location(self.parse_location()),
            PrimaryExpressionType::MethodCall => {
                PrimaryExpression::MethodCall(self.parse_method_call())
            }
            PrimaryExpressionType::Literal => PrimaryExpression::Literal(self.parse_literal()),
            PrimaryExpressionType::Length => PrimaryExpression::Length(self.parse_length_expr()),
            PrimaryExpressionType::ParenthesizedExpr => {
                PrimaryExpression::ParenthesizedExpr(self.parse_parenthesized_expr())
            }
        }
    }

    fn handle_location_error(
        &mut self,
        pos: usize,
        start_pos: usize,
    ) -> Result<(LocationType, usize), SyntaxError> {
        if pos >= self.source.len() {
            return Err(SyntaxError::EarlyEndOfFile(
                self.error_info_from_index(self.source.len() - 1),
            ));
        }
        self.position = start_pos;
        Err(SyntaxError::InvalidLocation(
            self.error_info_from_index(pos),
        ))
    }

    // Locations
    fn has_location(&mut self) -> Result<(LocationType, usize), SyntaxError> {
        // First, check that we have an identifier
        if !self.has_identifier() {
            return Ok((LocationType::Invalid, 0));
        }
        let start_pos = self.position;
        self.position += 1;
        let mut total_length = 1;

        let Some(token) = self.peek() else {
            self.position = start_pos;
            return Ok((LocationType::RegVar, total_length));
        };

        // If there's a following square bracket, it must be the other kind.
        if token.token_type != TokenType::LeftSquareBrace {
            self.position = start_pos;
            return Ok((LocationType::RegVar, total_length));
        }

        // Try to match further: expression, right bracket
        self.position += 1;
        total_length += 1;
        let (expr_type, expr_length) = self.has_expression()?;

        // No expression after this left square brace, error! If there's id and then [, must be finished
        if expr_type == ExpressionType::Invalid {
            return self.handle_location_error(self.position, start_pos);
        }
        self.position += expr_length;
        total_length += expr_length;

        // Nothing left
        let Some(token) = self.peek() else {
            return self.handle_location_error(self.position, start_pos);
        };

        if token.token_type != TokenType::RightSquareBrace {
            return self.handle_location_error(self.position, start_pos);
        }
        self.position = start_pos;
        total_length += 1;
        return Ok((LocationType::Array, total_length));
    }

    fn parse_location(&mut self) -> Location {
        let (loc_type, _) = self
            .has_location()
            .expect("should have called has_location previously");
        assert!(loc_type != LocationType::Invalid);
        match loc_type {
            LocationType::Invalid => panic!("should never get here, function called wrong"),
            LocationType::RegVar => Location::RegVar(self.parse_identifier()),
            LocationType::Array => {
                let arr_name = self.parse_identifier();
                let left = self.parse_token().unwrap();
                let expr = self.parse_expression();
                let right = self.parse_token().unwrap();
                Location::Array(ArrLocation {
                    arr_name,
                    square_braces: (left, right),
                    index: Box::new(expr),
                })
            }
        }
    }

    // External arguments

    fn has_extern_arg(&mut self) -> Result<(ExternArgType, usize), SyntaxError> {
        let (expr_type, num_tokens) = self.has_expression()?;

        if expr_type != ExpressionType::Invalid {
            return Ok((ExternArgType::Expression, num_tokens));
        }

        if self.has_string_literal() {
            return Ok((ExternArgType::StrLiteral, 1));
        }
        return Ok((ExternArgType::Invalid, 0));
    }

    fn parse_extern_arg(&mut self) -> ExternArg {
        let (extern_arg_type, _) = self
            .has_extern_arg()
            .expect("Should have called has_extern_arg previously");
        assert!(extern_arg_type != ExternArgType::Invalid);
        match extern_arg_type {
            ExternArgType::Invalid => panic!("should never get here, function called improperly"),
            ExternArgType::Expression => ExternArg::Expression(self.parse_expression()),
            ExternArgType::StrLiteral => ExternArg::StrLiteral(self.parse_string_literal()),
        }
    }

    // Method calls

    fn handle_method_call_error(
        &mut self,
        pos: usize,
        start_pos: usize,
    ) -> Result<(MethodCallType, usize), SyntaxError> {
        if pos >= self.source.len() {
            return Err(SyntaxError::EarlyEndOfFile(
                self.error_info_from_index(self.source.len() - 1),
            ));
        }
        self.position = start_pos;
        Err(SyntaxError::InvalidMethodCall(
            self.error_info_from_index(pos),
        ))
    }

    fn has_method_call(&mut self) -> Result<(MethodCallType, usize), SyntaxError> {
        // identifier followed by either comma separated list of expressions or external args
        if !self.has_identifier() {
            return Ok((MethodCallType::Invalid, 0));
        }
        let start_pos = self.position;

        // after the identifier, we gotta have a left parenthesis
        self.position += 1;
        let mut total_length = 1;

        let Some(token) = self.peek() else {
            self.position = start_pos;
            return Ok((MethodCallType::Invalid, 0)); // this is just an identifier by itself
        };

        if token.token_type != TokenType::LeftParen {
            self.position = start_pos;
            return Ok((MethodCallType::Invalid, 0)); // just identifier followed by smth else
        }

        // move past the left parenthesis
        self.position += 1;
        total_length += 1;
        let Some(token) = self.peek() else {
            return self.handle_method_call_error(self.position, start_pos); // id followed by parenthesis cannot be anything else
        };

        // Three cases: no arguments, all expressions, or all external arguments.

        // No arguments:
        if token.token_type == TokenType::RightParen {
            total_length += 1;
            self.position = start_pos;
            return Ok((MethodCallType::NoArgs, total_length));
        }

        // All expressions:
        let (expr_type, num_tokens) = self.has_expression()?;
        if expr_type != ExpressionType::Invalid {
            // we can keep going! match either:
            // , expr
            // or: )
            self.position += num_tokens; // skip past this expression, keep going
            total_length += num_tokens;

            loop {
                let Some(token) = self.peek() else {
                    return self.handle_method_call_error(self.position, start_pos);
                    // we never closed the parentheses but sudden end of input stream
                };
                match token.token_type {
                    TokenType::RightParen => {
                        self.position = start_pos;
                        total_length += 1;
                        return Ok((MethodCallType::Expressions, total_length));
                    }
                    TokenType::Comma => {
                        // need to match an expression as well
                        self.position += 1;
                        total_length += 1;
                        let (expr_type, num_tokens) = self.has_expression()?;
                        if expr_type != ExpressionType::Invalid {
                            self.position += num_tokens;
                            total_length += num_tokens;
                            continue;
                        } else {
                            // if invalid, we want to break out and try the other case
                            self.position = start_pos + 2;
                            total_length = 2; // we had an identifier and a left parenthesis
                            break;
                        }
                    }
                    _ => {
                        self.position = start_pos + 2;
                        total_length = 2;
                        break;
                    }
                }
            }
        }

        // All external args:

        let (extern_arg_type, num_tokens) = self.has_extern_arg()?;
        if extern_arg_type != ExternArgType::Invalid {
            // we can keep going! match either:
            // , extern_arg
            // or: )

            self.position += num_tokens; // skip past this extern_arg, keep going
            total_length += num_tokens;
            loop {
                let Some(token) = self.peek() else {
                    return self.handle_method_call_error(self.position, start_pos);
                    // we never closed the parentheses but sudden end of input stream
                };
                match token.token_type {
                    TokenType::RightParen => {
                        self.position = start_pos;
                        total_length += 1;
                        return Ok((MethodCallType::ExternArgs, total_length));
                    }
                    TokenType::Comma => {
                        // need to match an extern_arg as well
                        self.position += 1;
                        total_length += 1;
                        let (extern_arg_type, num_tokens) = self.has_extern_arg()?;
                        if extern_arg_type != ExternArgType::Invalid {
                            self.position += num_tokens;
                            total_length += num_tokens;
                        } else {
                            self.position = start_pos + 2; // go back to right after left paren
                            break;
                        }
                    }
                    _ => {
                        self.position = start_pos + 2; // go back to right after left paren
                        break;
                    }
                }
            }
        }

        // if we're down here, this means we had id ( and then no valid args. this is an invalid method call
        return self.handle_method_call_error(self.position, start_pos);
    }

    fn parse_method_call(&mut self) -> MethodCall {
        let (method_type, _) = self
            .has_method_call()
            .expect("should have called has_method_call previously");
        assert!(method_type != MethodCallType::Invalid);

        // Parse the method name
        let func_name = self.parse_identifier();
        let left_paren = self.parse_token().unwrap();
        let mut commas = Vec::new();

        match method_type {
            MethodCallType::Invalid => panic!("should never get here"),
            MethodCallType::NoArgs => {
                let right_paren = self.parse_token().unwrap();
                return MethodCall::NoArgs(NoArgsMethodCall {
                    func_name,
                    parens: (left_paren, right_paren),
                });
            }
            MethodCallType::Expressions => {
                let mut args = Vec::new();
                // Parse first expression
                args.push(self.parse_expression());

                // Parse remaining expressions
                while self.peek().unwrap().token_type == TokenType::Comma {
                    commas.push(self.parse_token().unwrap()); // Parse comma
                    args.push(self.parse_expression());
                }

                let right_paren = self.parse_token().unwrap();

                return MethodCall::Expressions(ExpressionMethodCall {
                    func_name,
                    parens: (left_paren, right_paren),
                    commas,
                    args,
                });
            }
            MethodCallType::ExternArgs => {
                let mut args = Vec::new();
                // Parse first extern arg
                args.push(self.parse_extern_arg());

                // Parse remaining extern args
                while self.peek().unwrap().token_type == TokenType::Comma {
                    commas.push(self.parse_token().unwrap()); // Parse comma
                    args.push(self.parse_extern_arg());
                }

                let right_paren = self.parse_token().unwrap();

                return MethodCall::ExternArgs(ExternArgMethodCall {
                    func_name,
                    parens: (left_paren, right_paren),
                    commas,
                    args,
                });
            }
        }
    }

    // Casting expressions
    fn handle_cast_error(
        &mut self,
        pos: usize,
        start_pos: usize,
    ) -> Result<(bool, usize), SyntaxError> {
        if pos >= self.source.len() {
            return Err(SyntaxError::EarlyEndOfFile(
                self.error_info_from_index(self.source.len() - 1),
            ));
        }
        self.position = start_pos;
        Err(SyntaxError::InvalidCastExpression(
            self.error_info_from_index(pos),
        ))
    }

    fn has_cast_expr(&mut self, cast_type: CastType) -> Result<(bool, usize), SyntaxError> {
        let Some(token) = self.peek() else {
            return Ok((false, 0));
        };
        // looks like int ( expr ) or long ( expr )
        let expected_token_type = match cast_type {
            CastType::Int => TokenType::Int,
            CastType::Long => TokenType::Long,
        };
        if token.token_type != expected_token_type {
            return Ok((false, 0));
        }
        let start_pos = self.position;
        self.position += 1;
        let Some(token) = self.peek() else {
            return self.handle_cast_error(self.position, start_pos);
        };
        if token.token_type != TokenType::LeftParen {
            return self.handle_cast_error(self.position, start_pos);
        }
        self.position += 1;
        let (expr_type, num_tokens) = self.has_cast_expression()?;
        if expr_type == CastExpressionType::Invalid {
            // int( followed by non-expression
            return self.handle_cast_error(self.position, start_pos);
        }
        self.position += num_tokens;
        // nothing after int(expr
        let Some(token) = self.peek() else {
            return self.handle_cast_error(self.position, start_pos);
        };
        if token.token_type != TokenType::RightParen {
            return self.handle_cast_error(self.position, start_pos);
        }
        self.position = start_pos;
        return Ok((true, 3 + num_tokens));
    }

    fn parse_cast_expr(&mut self, cast_type: CastType) -> CastExpr {
        let (contained, _) = self
            .has_cast_expr(cast_type)
            .expect("should have called has_cast_expr previously");
        assert!(contained);
        let keyword = self.parse_token().unwrap();
        let left = self.parse_token().unwrap();
        let value = self.parse_cast_expression();
        let right = self.parse_token().unwrap();
        return match cast_type {
            CastType::Int => CastExpr::Int(IntCastExpr {
                int_keyword: keyword,
                parens: (left, right),
                value: Box::new(value),
            }),
            CastType::Long => CastExpr::Long(LongCastExpr {
                long_keyword: keyword,
                parens: (left, right),
                value: Box::new(value),
            }),
        };
    }

    fn has_int_cast(&mut self) -> Result<(bool, usize), SyntaxError> {
        return self.has_cast_expr(CastType::Int);
    }

    fn parse_int_cast(&mut self) -> IntCastExpr {
        let (contained, _) = self
            .has_int_cast()
            .expect("should have called has_int_cast previously");
        assert!(contained);
        match self.parse_cast_expr(CastType::Int) {
            CastExpr::Int(int_cast) => int_cast,
            _ => panic!("parse_cast_expr with CastType::Int should return CastExpr::Int"),
        }
    }

    fn has_long_cast(&mut self) -> Result<(bool, usize), SyntaxError> {
        return self.has_cast_expr(CastType::Long);
    }

    fn parse_long_cast(&mut self) -> LongCastExpr {
        let (contained, _) = self
            .has_long_cast()
            .expect("should have called has_long_cast previously");
        assert!(contained);
        match self.parse_cast_expr(CastType::Long) {
            CastExpr::Long(long_cast) => long_cast,
            _ => panic!("parse_cast_expr with CastType::Long should return CastExpr::Long"),
        }
    }

    fn handle_length_expr_error(
        &mut self,
        pos: usize,
        start_pos: usize,
    ) -> Result<(bool, usize), SyntaxError> {
        if pos >= self.source.len() {
            return Err(SyntaxError::EarlyEndOfFile(
                self.error_info_from_index(self.source.len() - 1),
            ));
        }
        self.position = start_pos;
        Err(SyntaxError::InvalidLengthExpression(
            self.error_info_from_index(pos),
        ))
    }

    // Length expression, len ( identifier )
    fn has_length_expr(&mut self) -> Result<(bool, usize), SyntaxError> {
        let Some(token) = self.peek() else {
            return Ok((false, 0));
        };

        // Not the Len keyword -- that's fine
        if token.token_type != TokenType::Len {
            return Ok((false, 0));
        }

        // Now we've committed to the length operator
        let start_pos = self.position;
        self.position += 1;
        let Some(token) = self.peek() else {
            return self.handle_length_expr_error(self.position, start_pos);
        };
        if token.token_type != TokenType::LeftParen {
            return self.handle_length_expr_error(self.position, start_pos);
        }
        self.position += 1;
        let Some(token) = self.peek() else {
            return self.handle_length_expr_error(self.position, start_pos);
        };
        if token.token_type != TokenType::Identifier {
            return self.handle_length_expr_error(self.position, start_pos);
        }
        self.position += 1;
        let Some(token) = self.peek() else {
            return self.handle_length_expr_error(self.position, start_pos);
        };
        if token.token_type != TokenType::RightParen {
            return self.handle_length_expr_error(self.position, start_pos);
        }

        self.position = start_pos;
        return Ok((true, 4));
    }

    fn parse_length_expr(&mut self) -> LengthExpr {
        let (contained, _) = self
            .has_length_expr()
            .expect("should have called has_length_expr previously");
        assert!(contained);
        let len_keyword = self.parse_token().unwrap();
        let left = self.parse_token().unwrap();
        let id = self.parse_identifier();
        let right = self.parse_token().unwrap();
        return LengthExpr {
            len_keyword,
            parens: (left, right),
            id,
        };
    }

    // Negation expressions (numerical and logical)
    fn handle_negation_error(
        &mut self,
        pos: usize,
        start_pos: usize,
    ) -> Result<(bool, usize), SyntaxError> {
        if pos >= self.source.len() {
            return Err(SyntaxError::EarlyEndOfFile(
                self.error_info_from_index(self.source.len() - 1),
            ));
        }
        self.position = start_pos;
        Err(SyntaxError::InvalidNegationExpression(
            self.error_info_from_index(pos),
        ))
    }

    fn has_negation(&mut self, negation_type: NegationType) -> Result<(bool, usize), SyntaxError> {
        let Some(token) = self.peek() else {
            return Ok((false, 0));
        };

        let expected_negation_type = match negation_type {
            NegationType::Logical => TokenType::Exclamation,
            NegationType::Numerical => TokenType::Minus,
        };

        if token.token_type != expected_negation_type {
            return Ok((false, 0));
        }
        let start_pos = self.position;
        self.position += 1;
        let (expr_type, num_tokens) = self.has_unary_expression()?;
        if expr_type == UnaryExpressionType::Invalid {
            return self.handle_negation_error(self.position, start_pos);
        }

        self.position = start_pos;
        return Ok((true, 1 + num_tokens));
    }

    fn parse_negation(&mut self, negation_type: NegationType) -> NegationExpr {
        let (contained, _) = self
            .has_negation(negation_type)
            .expect("should have called has_negation previously");
        assert!(contained);
        let negation = self.parse_token().unwrap();
        let val = self.parse_unary_expression();

        return match negation_type {
            NegationType::Logical => NegationExpr::Logical(LogicalNegateExpr {
                negation,
                val: Box::new(val),
            }),
            NegationType::Numerical => NegationExpr::Numerical(NumericalNegateExpr {
                negation,
                val: Box::new(val),
            }),
        };
    }

    fn has_numerical_negate(&mut self) -> Result<(bool, usize), SyntaxError> {
        return self.has_negation(NegationType::Numerical);
    }

    fn parse_numerical_negate(&mut self) -> NumericalNegateExpr {
        let (contained, _) = self
            .has_numerical_negate()
            .expect("should have called has_numerical_negate previously");
        assert!(contained);
        match self.parse_negation(NegationType::Numerical) {
            NegationExpr::Numerical(numerical_negation) => numerical_negation,
            _ => panic!("parse_negation called with NegationType::Numerical should return NegationExpr::Numerical")
        }
    }

    fn has_logical_negate(&mut self) -> Result<(bool, usize), SyntaxError> {
        return self.has_negation(NegationType::Logical);
    }

    fn parse_logical_negate(&mut self) -> LogicalNegateExpr {
        let (contained, _) = self
            .has_logical_negate()
            .expect("should have called has_logical_negate previously");
        assert!(contained);
        match self.parse_negation(NegationType::Logical) {
            NegationExpr::Logical(logical_negation) => logical_negation,
            _ => panic!("parse_negation called with NegationType::Logical should return NegationExpr::Logical")
        }
    }

    fn handle_parenthesized_expr(
        &mut self,
        pos: usize,
        start_pos: usize,
    ) -> Result<(bool, usize), SyntaxError> {
        if pos >= self.source.len() {
            return Err(SyntaxError::EarlyEndOfFile(
                self.error_info_from_index(self.source.len() - 1),
            ));
        }
        self.position = start_pos;
        Err(SyntaxError::InvalidParenthesizedExpression(
            self.error_info_from_index(pos),
        ))
    }

    fn has_parenthesized_expr(&mut self) -> Result<(bool, usize), SyntaxError> {
        let Some(token) = self.peek() else {
            return Ok((false, 0));
        };
        if token.token_type != TokenType::LeftParen {
            return Ok((false, 0));
        }
        // after this, we're committed
        let start_pos = self.position;
        self.position += 1;
        let (expr_type, num_tokens) = self.has_expression()?;
        if expr_type == ExpressionType::Invalid {
            return self.handle_parenthesized_expr(self.position, start_pos);
        }
        self.position += num_tokens;
        let Some(token) = self.peek() else {
            return self.handle_parenthesized_expr(self.position, start_pos);
        };
        if token.token_type != TokenType::RightParen {
            return self.handle_parenthesized_expr(self.position, start_pos);
        }
        self.position = start_pos;
        return Ok((true, 2 + num_tokens));
    }

    fn parse_parenthesized_expr(&mut self) -> ParenthesizedExpr {
        let (contained, _) = self
            .has_parenthesized_expr()
            .expect("should have called has_parenthesized_expr previously");
        assert!(contained);
        let left = self.parse_token().unwrap();
        let val = self.parse_expression();
        let right = self.parse_token().unwrap();
        return ParenthesizedExpr {
            parens: (left, right),
            val: Box::new(val),
        };
    }

    // Assignments

    // Returns validity and length
    fn has_reg_assignment(&mut self) -> Result<(bool, usize), SyntaxError> {
        let Some(token) = self.peek() else {
            return Ok((false, 0));
        };
        let start_pos = self.position;
        match token.token_type {
            TokenType::Assign
            | TokenType::PlusAssign
            | TokenType::MinusAssign
            | TokenType::MultiplyAssign
            | TokenType::DivideAssign
            | TokenType::ModuloAssign => {
                self.position += 1;
                // after this, we're committed
                let (expr_type, expr_length) = self.has_expression()?;
                if expr_type == ExpressionType::Invalid {
                    if self.finished() {
                        return Err(SyntaxError::EarlyEndOfFile(
                            self.error_info_from_index(self.position - 1),
                        ));
                    }
                    return Err(SyntaxError::InvalidAssignment(
                        self.error_info_from_index(self.position),
                    ));
                }
                self.position = start_pos;
                return Ok((true, 1 + expr_length));
            }
            _ => {
                return Ok((false, 0));
            }
        }
    }

    fn parse_reg_assignment(&mut self) -> RegAssignment {
        let (contained, _) = self
            .has_reg_assignment()
            .expect("should have called has_reg_assignment previously");
        assert!(contained);
        let assign_type = self.parse_token().unwrap();
        let value = self.parse_expression();
        return RegAssignment { assign_type, value };
    }

    fn has_increment(&mut self) -> (bool, usize) {
        let Some(token) = self.peek() else {
            return (false, 0);
        };
        match token.token_type {
            TokenType::Increment | TokenType::Decrement => (true, 1),
            _ => (false, 0),
        }
    }

    fn parse_increment(&mut self) -> IncrAssignment {
        let (contained, _) = self.has_increment();
        assert!(contained);
        return IncrAssignment {
            op: self.parse_token().unwrap(),
        };
    }

    // Returns validity and length of valid statement
    fn has_assign_expr(&mut self) -> Result<(bool, usize), SyntaxError> {
        let (valid_reg_assignment, reg_assignment_length) = self.has_reg_assignment()?;
        if valid_reg_assignment {
            return Ok((true, reg_assignment_length));
        }
        let (valid_increment, increment_length) = self.has_increment();
        if valid_increment {
            return Ok((true, increment_length));
        }
        return Ok((false, 0));
    }

    fn parse_assign_expr(&mut self) -> AssignExpr {
        let (valid, _) = self
            .has_assign_expr()
            .expect("should have called has_assign_expr previously");
        assert!(valid);
        let (valid_reg_assignment, _) = self
            .has_reg_assignment()
            .expect("if error, should have complained earlier");
        if valid_reg_assignment {
            return AssignExpr::Assignment(self.parse_reg_assignment());
        }
        let (valid_increment, _) = self.has_increment();
        if valid_increment {
            return AssignExpr::Increment(self.parse_increment());
        }
        panic!("should never get here, incorrect usage");
    }

    // Variable assignment

    // Returns validity and length of valid statement
    fn has_var_assignment(&mut self) -> Result<(bool, usize), SyntaxError> {
        let (has_loc, loc_size) = self.has_location()?;
        if has_loc == LocationType::Invalid {
            return Ok((false, 0));
        }
        // We have a location, but we're not locked into this type of expression yet -- could be a normal expression
        // Then test for assign expr
        let start_pos = self.position;
        self.position += loc_size;
        let (complete, assign_size) = self.has_assign_expr()?;
        self.position = start_pos;
        if !complete {
            return Ok((false, 0));
        }
        return Ok((true, loc_size + assign_size));
    }

    fn parse_var_assignment(&mut self) -> VarAssignment {
        let (valid, _) = self
            .has_var_assignment()
            .expect("should have called has_var_assignment previously");
        assert!(valid);
        let var = self.parse_location();
        let assignment = self.parse_assign_expr();
        return VarAssignment { var, assignment };
    }

    // Statements
    fn handle_unterminated_statement_error(
        &mut self,
        pos: usize,
        start_pos: usize,
    ) -> Result<(bool, usize), SyntaxError> {
        if pos >= self.source.len() {
            return Err(SyntaxError::EarlyEndOfFile(
                self.error_info_from_index(self.source.len() - 1),
            ));
        }
        self.position = start_pos;
        Err(SyntaxError::UnterminatedStatement(
            self.error_info_from_index(pos),
        ))
    }

    fn has_statement(&mut self) -> Result<(StatementType, usize), SyntaxError> {
        let (valid, length) = self.has_assign_statement()?;
        if valid {
            return Ok((StatementType::Assignment, length));
        }
        let (valid, length) = self.has_method_call_statement()?;
        if valid {
            return Ok((StatementType::MethodCall, length));
        }
        let (valid, length, _) = self.has_if_else_statement()?;
        if valid {
            return Ok((StatementType::IfElse, length));
        }
        let (valid, length) = self.has_for_loop_statement()?;
        if valid {
            return Ok((StatementType::ForLoop, length));
        }
        let (valid, length) = self.has_while_loop_statement()?;
        if valid {
            return Ok((StatementType::WhileLoop, length));
        }
        let (valid, length, _) = self.has_return_statement()?;
        if valid {
            return Ok((StatementType::Return, length));
        }
        let (valid, length) = self.has_break_statement()?;
        if valid {
            return Ok((StatementType::Break, length));
        }
        let (valid, length) = self.has_continue_statement()?;
        if valid {
            return Ok((StatementType::Continue, length));
        }
        return Ok((StatementType::Invalid, 0));
    }

    fn parse_statement(&mut self) -> Statement {
        let (statement_type, _) = self
            .has_statement()
            .expect("should have called has_statement previously");
        match statement_type {
            StatementType::Invalid => panic!("error in calling method, should never get here"),
            StatementType::Assignment => Statement::Assignment(self.parse_assign_statement()),
            StatementType::MethodCall => Statement::MethodCall(self.parse_method_call_statement()),
            StatementType::IfElse => Statement::IfElse(self.parse_if_else_statement()),
            StatementType::ForLoop => Statement::ForLoop(self.parse_for_loop_statement()),
            StatementType::WhileLoop => Statement::WhileLoop(self.parse_while_loop_statement()),
            StatementType::Return => Statement::Return(self.parse_return_statement()),
            StatementType::Break => Statement::Break(self.parse_break_statement()),
            StatementType::Continue => Statement::Continue(self.parse_continue_statement()),
        }
    }

    fn has_assign_statement(&mut self) -> Result<(bool, usize), SyntaxError> {
        let (valid, var_assign_length) = self.has_var_assignment()?;
        if !valid {
            return Ok((false, 0));
        }
        let start_pos = self.position;
        self.position += var_assign_length;
        let Some(token) = self.peek() else {
            return self.handle_unterminated_statement_error(self.position, start_pos);
        };
        if token.token_type != TokenType::Semicolon {
            return self.handle_unterminated_statement_error(self.position, start_pos);
        }
        self.position = start_pos;
        return Ok((true, var_assign_length + 1));
    }

    fn parse_assign_statement(&mut self) -> AssignStatement {
        let (valid, _) = self
            .has_assign_statement()
            .expect("should have called has_assign_statement previously");
        assert!(valid);
        let var_assign = self.parse_var_assignment();
        let semicolon = self.parse_token().unwrap();
        return AssignStatement {
            var_assign,
            semicolon,
        };
    }

    // TODO: use the question mark everywhere
    fn has_method_call_statement(&mut self) -> Result<(bool, usize), SyntaxError> {
        let (call_type, num_tokens) = self.has_method_call()?;
        if call_type == MethodCallType::Invalid {
            return Ok((false, 0));
        }
        let start_pos = self.position;
        self.position += num_tokens;
        let Some(token) = self.peek() else {
            return self.handle_unterminated_statement_error(self.position, start_pos);
        };
        if token.token_type != TokenType::Semicolon {
            return self.handle_unterminated_statement_error(self.position, start_pos);
        }
        self.position = start_pos;
        return Ok((true, num_tokens + 1));
    }

    fn parse_method_call_statement(&mut self) -> MethodCallStatement {
        let (valid, _) = self
            .has_method_call_statement()
            .expect("should have called has_method_call_statement previously");
        assert!(valid);
        let call = self.parse_method_call();
        let semicolon = self.parse_token().unwrap();
        return MethodCallStatement { call, semicolon };
    }

    fn handle_if_else_statement_error(
        &mut self,
        pos: usize,
        start_pos: usize,
    ) -> Result<(bool, usize, bool), SyntaxError> {
        if pos >= self.source.len() {
            return Err(SyntaxError::EarlyEndOfFile(
                self.error_info_from_index(self.source.len() - 1),
            ));
        }
        self.position = start_pos;
        Err(SyntaxError::InvalidIfElseBlock(
            self.error_info_from_index(pos),
        ))
    }

    // validity, length, and if there's an else clause
    fn has_if_else_statement(&mut self) -> Result<(bool, usize, bool), SyntaxError> {
        let Some(token) = self.peek() else {
            return Ok((false, 0, false));
        };
        if token.token_type != TokenType::If {
            return Ok((false, 0, false));
        }
        // Locked into if else block
        let start_pos = self.position;
        let mut total_length = 1;
        self.position += 1;
        let Some(token) = self.peek() else {
            return self.handle_if_else_statement_error(self.position, start_pos);
        };
        if token.token_type != TokenType::LeftParen {
            return self.handle_if_else_statement_error(self.position, start_pos);
        }
        self.position += 1;
        total_length += 1;
        let (expr_type, expr_length) = self.has_expression()?;
        if expr_type == ExpressionType::Invalid {
            return self.handle_if_else_statement_error(self.position, start_pos);
        }
        self.position += expr_length;
        total_length += expr_length;
        let Some(token) = self.peek() else {
            return self.handle_if_else_statement_error(self.position, start_pos);
        };
        if token.token_type != TokenType::RightParen {
            return self.handle_if_else_statement_error(self.position, start_pos);
        }
        self.position += 1;
        total_length += 1;
        // Now for the block
        let (valid_block, block_length) = self.has_block()?;
        if !valid_block {
            return self.handle_if_else_statement_error(self.position, start_pos);
        }
        self.position += block_length;
        total_length += block_length;
        let Some(token) = self.peek() else {
            self.position = start_pos;
            return Ok((true, total_length, false));
        };

        // now, we enter else territory
        if token.token_type != TokenType::Else {
            self.position = start_pos;
            return Ok((true, total_length, false));
        }
        // we need to get a block after this
        self.position += 1;
        total_length += 1;
        let (valid_block_2, block_length_2) = self.has_block()?;
        if !valid_block_2 {
            return self.handle_if_else_statement_error(self.position, start_pos);
        }
        // we have a full if else block!
        total_length += block_length_2;
        self.position = start_pos;
        return Ok((true, total_length, true));
    }

    fn parse_if_else_statement(&mut self) -> IfElseStatement {
        let (valid, _, has_else) = self
            .has_if_else_statement()
            .expect("should have called has_if_else_statement previously");
        assert!(valid);
        let if_keyword = self.parse_token().unwrap();
        let left = self.parse_token().unwrap();
        let if_expr = self.parse_expression();
        let right = self.parse_token().unwrap();
        let if_body = self.parse_block();
        let else_block = if has_else {
            Some(ElseStatement {
                else_keyword: self.parse_token().unwrap(),
                else_body: self.parse_block(),
            })
        } else {
            None
        };
        return IfElseStatement {
            if_keyword,
            parens: (left, right),
            if_expr,
            if_body,
            else_block,
        };
    }

    fn handle_for_loop_statement_error(
        &mut self,
        pos: usize,
        start_pos: usize,
    ) -> Result<(bool, usize), SyntaxError> {
        if pos >= self.source.len() {
            return Err(SyntaxError::EarlyEndOfFile(
                self.error_info_from_index(self.source.len() - 1),
            ));
        }
        self.position = start_pos;
        Err(SyntaxError::InvalidForLoop(self.error_info_from_index(pos)))
    }

    fn has_for_loop_statement(&mut self) -> Result<(bool, usize), SyntaxError> {
        let Some(token) = self.peek() else {
            return Ok((false, 0));
        };
        if token.token_type != TokenType::For {
            return Ok((false, 0));
        }
        // locked into for
        let start_pos = self.position;
        self.position += 1;
        let mut total_length = 1;
        let Some(token) = self.peek() else {
            return self.handle_for_loop_statement_error(self.position, start_pos);
        };
        if token.token_type != TokenType::LeftParen {
            return self.handle_for_loop_statement_error(self.position, start_pos);
        }

        self.position += 1;
        total_length += 1;
        if !self.has_identifier() {
            return self.handle_for_loop_statement_error(self.position, start_pos);
        }
        self.position += 1;
        total_length += 1;
        let Some(token) = self.peek() else {
            return self.handle_for_loop_statement_error(self.position, start_pos);
        };
        if token.token_type != TokenType::Assign {
            return self.handle_for_loop_statement_error(self.position, start_pos);
        }
        self.position += 1;
        total_length += 1;
        let (ival_expr_type, ival_expr_length) = self.has_expression()?;
        if ival_expr_type == ExpressionType::Invalid {
            return self.handle_for_loop_statement_error(self.position, start_pos);
        }
        self.position += ival_expr_length;
        total_length += ival_expr_length;
        let Some(token) = self.peek() else {
            return self.handle_for_loop_statement_error(self.position, start_pos);
        };
        if token.token_type != TokenType::Semicolon {
            return self.handle_for_loop_statement_error(self.position, start_pos);
        }
        self.position += 1;
        total_length += 1;
        let (check_expr_type, check_expr_length) = self.has_expression()?;
        if check_expr_type == ExpressionType::Invalid {
            return self.handle_for_loop_statement_error(self.position, start_pos);
        }
        self.position += check_expr_length;
        total_length += check_expr_length;
        let Some(token) = self.peek() else {
            return self.handle_for_loop_statement_error(self.position, start_pos);
        };
        if token.token_type != TokenType::Semicolon {
            return self.handle_for_loop_statement_error(self.position, start_pos);
        }
        self.position += 1;
        total_length += 1;
        let (update_valid, update_length) = self.has_var_assignment()?;
        if !update_valid {
            return self.handle_for_loop_statement_error(self.position, start_pos);
        }
        self.position += update_length;
        total_length += update_length;
        let Some(token) = self.peek() else {
            return self.handle_for_loop_statement_error(self.position, start_pos);
        };
        if token.token_type != TokenType::RightParen {
            return self.handle_for_loop_statement_error(self.position, start_pos);
        }
        self.position += 1;
        total_length += 1;
        let (valid_block, block_length) = self.has_block()?;
        if !valid_block {
            return self.handle_for_loop_statement_error(self.position, start_pos);
        }
        self.position = start_pos;
        total_length += block_length;
        return Ok((true, total_length));
    }

    fn parse_for_loop_statement(&mut self) -> ForLoopStatement {
        let (valid_loop, _) = self
            .has_for_loop_statement()
            .expect("should have called has_for_loop_statement previously");
        assert!(valid_loop);
        let for_keyword = self.parse_token().unwrap();
        let left = self.parse_token().unwrap();
        let loop_var = self.parse_identifier();
        let eq = self.parse_token().unwrap();
        let initial_val = self.parse_expression();
        let semi_1 = self.parse_token().unwrap();
        let loop_check = self.parse_expression();
        let semi_2 = self.parse_token().unwrap();
        let loop_update = self.parse_var_assignment();
        let right = self.parse_token().unwrap();
        let loop_body = self.parse_block();
        return ForLoopStatement {
            for_keyword,
            parens: (left, right),
            semis: (semi_1, semi_2),
            eq,
            loop_var,
            initial_val,
            loop_check,
            loop_update,
            loop_body,
        };
    }

    fn handle_while_loop_statement_error(
        &mut self,
        pos: usize,
        start_pos: usize,
    ) -> Result<(bool, usize), SyntaxError> {
        if pos >= self.source.len() {
            return Err(SyntaxError::EarlyEndOfFile(
                self.error_info_from_index(self.source.len() - 1),
            ));
        }
        self.position = start_pos;
        Err(SyntaxError::InvalidWhileLoop(
            self.error_info_from_index(pos),
        ))
    }

    fn has_while_loop_statement(&mut self) -> Result<(bool, usize), SyntaxError> {
        let Some(token) = self.peek() else {
            return Ok((false, 0));
        };
        if token.token_type != TokenType::While {
            return Ok((false, 0));
        }
        // locked into While
        let start_pos = self.position;
        self.position += 1;
        let mut total_length = 1;
        let Some(token) = self.peek() else {
            return self.handle_while_loop_statement_error(self.position, start_pos);
        };
        if token.token_type != TokenType::LeftParen {
            return self.handle_while_loop_statement_error(self.position, start_pos);
        }
        self.position += 1;
        total_length += 1;
        let (valid_expr, expr_length) = self.has_expression()?;
        if valid_expr == ExpressionType::Invalid {
            return self.handle_while_loop_statement_error(self.position, start_pos);
        }
        self.position += expr_length;
        total_length += expr_length;
        let Some(token) = self.peek() else {
            return self.handle_while_loop_statement_error(self.position, start_pos);
        };
        if token.token_type != TokenType::RightParen {
            return self.handle_while_loop_statement_error(self.position, start_pos);
        }
        self.position += 1;
        total_length += 1;
        let (valid_block, block_length) = self.has_block()?;
        if !valid_block {
            return self.handle_while_loop_statement_error(self.position, start_pos);
        }
        self.position = start_pos;
        total_length += block_length;
        return Ok((true, total_length));
    }

    fn parse_while_loop_statement(&mut self) -> WhileLoopStatement {
        let (valid_while, _) = self
            .has_while_loop_statement()
            .expect("should have called has_while_loop_statement previously");
        assert!(valid_while);
        let while_keyword = self.parse_token().unwrap();
        let left = self.parse_token().unwrap();
        let loop_check = self.parse_expression();
        let right = self.parse_token().unwrap();
        let loop_body = self.parse_block();
        return WhileLoopStatement {
            while_keyword,
            parens: (left, right),
            loop_check,
            loop_body,
        };
    }

    fn handle_return_statement_error(
        &mut self,
        pos: usize,
        start_pos: usize,
    ) -> Result<(bool, usize, bool), SyntaxError> {
        if pos >= self.source.len() {
            return Err(SyntaxError::EarlyEndOfFile(
                self.error_info_from_index(self.source.len() - 1),
            ));
        }
        self.position = start_pos;
        Err(SyntaxError::InvalidReturn(self.error_info_from_index(pos)))
    }

    // validity, length, has_expr
    fn has_return_statement(&mut self) -> Result<(bool, usize, bool), SyntaxError> {
        let Some(token) = self.peek() else {
            return Ok((false, 0, false));
        };
        if token.token_type != TokenType::Return {
            return Ok((false, 0, false));
        }
        // locked into return statement
        let start_pos = self.position;
        self.position += 1;
        let mut total_length = 1;
        let (expr_type, expr_length) = self.has_expression()?;
        if expr_type == ExpressionType::Invalid {
            // Just try to match the semicolon if we don't have an expression
            let Some(token) = self.peek() else {
                return self.handle_return_statement_error(self.position, start_pos);
            };
            if token.token_type != TokenType::Semicolon {
                return self.handle_return_statement_error(self.position, start_pos);
            } else {
                // Good! We're done.
                total_length += 1;
                self.position = start_pos;
                return Ok((true, total_length, false));
            }
        }
        self.position += expr_length;
        total_length += expr_length;
        // Last, try to match semicolon.
        let Some(token) = self.peek() else {
            return self.handle_return_statement_error(self.position, start_pos);
        };
        if token.token_type != TokenType::Semicolon {
            return self.handle_return_statement_error(self.position, start_pos);
        }
        self.position = start_pos;
        total_length += 1;
        // Success!
        return Ok((true, total_length, true));
    }

    fn parse_return_statement(&mut self) -> ReturnStatement {
        let (valid_return, _, has_return) = self
            .has_return_statement()
            .expect("should have called has_return_statement previously");
        assert!(valid_return);
        let return_keyword = self.parse_token().unwrap();
        let return_val = if has_return {
            Some(self.parse_expression())
        } else {
            None
        };
        let semicolon = self.parse_token().unwrap();
        return ReturnStatement {
            return_keyword,
            return_val,
            semicolon,
        };
    }

    fn handle_break_statement_error(
        &mut self,
        pos: usize,
        start_pos: usize,
    ) -> Result<(bool, usize), SyntaxError> {
        if pos >= self.source.len() {
            return Err(SyntaxError::EarlyEndOfFile(
                self.error_info_from_index(self.source.len() - 1),
            ));
        }
        self.position = start_pos;
        Err(SyntaxError::InvalidBreak(self.error_info_from_index(pos)))
    }

    fn has_break_statement(&mut self) -> Result<(bool, usize), SyntaxError> {
        let Some(token) = self.peek() else {
            return Ok((false, 0));
        };
        if token.token_type != TokenType::Break {
            return Ok((false, 0));
        }
        let start_pos = self.position;
        // locked into break statement
        self.position += 1;
        let Some(token) = self.peek() else {
            return self.handle_break_statement_error(self.position, start_pos);
        };
        if token.token_type != TokenType::Semicolon {
            return self.handle_break_statement_error(self.position, start_pos);
        }
        self.position -= 1;
        return Ok((true, 2));
    }

    fn parse_break_statement(&mut self) -> BreakStatement {
        let (break_valid, _) = self
            .has_break_statement()
            .expect("should have called parse_break_statement previously");
        assert!(break_valid);
        let break_keyword = self.parse_token().unwrap();
        let semicolon = self.parse_token().unwrap();
        return BreakStatement {
            break_keyword,
            semicolon,
        };
    }

    fn handle_continue_statement_error(
        &mut self,
        pos: usize,
        start_pos: usize,
    ) -> Result<(bool, usize), SyntaxError> {
        if pos >= self.source.len() {
            return Err(SyntaxError::EarlyEndOfFile(
                self.error_info_from_index(self.source.len() - 1),
            ));
        }
        self.position = start_pos;
        Err(SyntaxError::InvalidContinue(
            self.error_info_from_index(pos),
        ))
    }

    fn has_continue_statement(&mut self) -> Result<(bool, usize), SyntaxError> {
        let Some(token) = self.peek() else {
            return Ok((false, 0));
        };
        if token.token_type != TokenType::Continue {
            return Ok((false, 0));
        }
        let start_pos = self.position;
        // locked into continue statement
        self.position += 1;
        let Some(token) = self.peek() else {
            return self.handle_continue_statement_error(self.position, start_pos);
        };
        if token.token_type != TokenType::Semicolon {
            return self.handle_continue_statement_error(self.position, start_pos);
        }
        self.position -= 1;
        return Ok((true, 2));
    }

    fn parse_continue_statement(&mut self) -> ContinueStatement {
        let (continue_valid, _) = self
            .has_continue_statement()
            .expect("should have called has_continue_statement previously");
        assert!(continue_valid);
        let continue_keyword = self.parse_token().unwrap();
        let semicolon = self.parse_token().unwrap();
        return ContinueStatement {
            continue_keyword,
            semicolon,
        };
    }

    // Blocks

    fn handle_block_error(
        &mut self,
        pos: usize,
        start_pos: usize,
    ) -> Result<(bool, usize), SyntaxError> {
        if pos >= self.source.len() {
            return Err(SyntaxError::EarlyEndOfFile(
                self.error_info_from_index(self.source.len() - 1),
            ));
        }
        self.position = start_pos;
        Err(SyntaxError::InvalidBlock(self.error_info_from_index(pos)))
    }

    fn has_block(&mut self) -> Result<(bool, usize), SyntaxError> {
        let Some(token) = self.peek() else {
            return Ok((false, 0));
        };
        if token.token_type != TokenType::LeftCurlyBrace {
            return Ok((false, 0));
        }
        // locked into block
        let start_pos = self.position;
        self.position += 1;
        let mut total_length = 1;
        // match 0+ of field_decl
        loop {
            let (field_decl_valid, field_decl_length) = self.has_field_decl()?;
            if !field_decl_valid {
                break;
            }
            self.position += field_decl_length;
            total_length += field_decl_length;
        }
        // match 0+ of statement
        loop {
            let (statement_valid, statement_length) = self.has_statement()?;
            if statement_valid == StatementType::Invalid {
                break;
            }
            self.position += statement_length;
            total_length += statement_length;
        }
        let Some(token) = self.peek() else {
            return self.handle_block_error(self.position, start_pos);
        };
        if token.token_type != TokenType::RightCurlyBrace {
            return self.handle_block_error(self.position, start_pos);
        }
        self.position = start_pos;
        total_length += 1; // add right curly brace
        return Ok((true, total_length));
    }

    fn parse_block(&mut self) -> Block {
        let (valid_block, _) = self
            .has_block()
            .expect("shoud have called has_block previously");
        assert!(valid_block);
        let mut fields = Vec::new();
        let mut statements = Vec::new();
        let left = self.parse_token().unwrap();
        // match 0+ of field_decl
        loop {
            let (field_decl_valid, _) = self
                .has_field_decl()
                .expect("malformed field declarations should have been caught earlier");
            if !field_decl_valid {
                break;
            }
            fields.push(self.parse_field_decl());
        }
        // match 0+ of statement
        loop {
            let (statement_valid, _) = self
                .has_statement()
                .expect("malformed statements should have been caught earlier");
            if statement_valid == StatementType::Invalid {
                break;
            }
            statements.push(self.parse_statement());
        }
        let right = self.parse_token().unwrap();
        return Block {
            braces: (left, right),
            fields,
            statements,
        };
    }

    // Method declarations

    // Param def is type + id
    fn has_param_def(&mut self) -> Result<bool, SyntaxError> {
        if !self.has_type() {
            return Ok(false);
        }
        self.position += 1;
        // Need an identifier to follow!
        if !self.has_identifier() {
            if self.finished() {
                return Err(SyntaxError::EarlyEndOfFile(
                    self.error_info_from_index(self.position - 1),
                ));
            }
            return Err(SyntaxError::InvalidParamDef(
                self.error_info_from_index(self.position),
            ));
        };
        self.position -= 1;
        return Ok(true);
    }

    fn parse_param_def(&mut self) -> ParamDef {
        assert!(self
            .has_param_def()
            .expect("should have called has_param_def previously"));
        return ParamDef {
            typ: self.parse_type(),
            id: self.parse_identifier(),
        };
    }

    // Method declaration can be empty/no params

    fn handle_method_decl_error(
        &mut self,
        pos: usize,
        start_pos: usize,
    ) -> Result<bool, SyntaxError> {
        if pos >= self.source.len() {
            return Err(SyntaxError::EarlyEndOfFile(
                self.error_info_from_index(self.source.len() - 1),
            ));
        }
        self.position = start_pos;
        Err(SyntaxError::InvalidMethodDeclaration(
            self.error_info_from_index(pos),
        ))
    }

    fn has_method_decl(&mut self) -> Result<bool, SyntaxError> {
        if !self.has_return_type() {
            return Ok(false);
        }

        let start_pos = self.position;
        self.position += 1;
        if !self.has_identifier() {
            return self.handle_method_decl_error(self.position, start_pos);
        }
        self.position += 1;
        let Some(token) = self.peek() else {
            return self.handle_method_decl_error(self.position, start_pos);
        };
        if token.token_type != TokenType::LeftParen {
            return self.handle_method_decl_error(self.position, start_pos);
        }
        self.position += 1;
        // Case 1: empty parens
        let Some(token) = self.peek() else {
            return self.handle_method_decl_error(self.position, start_pos);
        };
        if token.token_type == TokenType::RightParen {
            self.position += 1;
            let (block_valid, _) = self.has_block()?;
            if !block_valid {
                return self.handle_method_decl_error(self.position, start_pos);
            }
            self.position = start_pos;
            return Ok(true);
        }

        // Otherwise, 1+ parameters
        if !self.has_param_def()? {
            // check for type on param def
            if !self.finished() && self.peek().unwrap().token_type == TokenType::Identifier {
                return Err(SyntaxError::UntypedIdentifier(
                    self.error_info_from_index(self.position),
                ));
            }
            return self.handle_method_decl_error(self.position, start_pos);
        }

        self.position += 2; // type and id
        loop {
            let Some(token) = self.peek() else {
                return self.handle_method_decl_error(self.position, start_pos);
            };
            match token.token_type {
                TokenType::RightParen => {
                    self.position += 1;
                    break;
                }
                TokenType::Comma => {
                    // Handle extra variables
                    self.position += 1;
                    if !self.has_param_def()? {
                        self.position = start_pos;
                        return self.handle_method_decl_error(self.position, start_pos);
                    } else {
                        self.position += 2;
                    }
                }
                _ => {
                    self.position = start_pos;
                    return self.handle_method_decl_error(self.position, start_pos);
                }
            }
        }
        let (block_valid, _) = self.has_block()?;
        if !block_valid {
            return self.handle_method_decl_error(self.position, start_pos);
        }
        self.position = start_pos;
        return Ok(true);
    }

    fn parse_method_decl(&mut self) -> MethodDecl {
        assert!(self
            .has_method_decl()
            .expect("should have called has_method_decl previously"));
        let return_type = self.parse_return_type();
        let method_name = self.parse_identifier();
        let left = self.parse_token().unwrap();
        let mut param_defs = Vec::new();
        let mut commas = Vec::new();
        // Empty param list
        if self.peek().unwrap().token_type == TokenType::RightParen {
            let right = self.parse_token().unwrap();
            let body = self.parse_block();
            return MethodDecl {
                return_type,
                method_name,
                parens: (left, right),
                param_list: None,
                body,
            };
        }

        // Get the first param
        let first_param = self.parse_param_def();
        param_defs.push(first_param);
        while self.peek().unwrap().token_type != TokenType::RightParen {
            commas.push(self.parse_token().unwrap());
            param_defs.push(self.parse_param_def());
        }

        let right = self.parse_token().unwrap();
        let body = self.parse_block();
        return MethodDecl {
            return_type,
            method_name,
            parens: (left, right),
            param_list: Some(ParamList { param_defs, commas }),
            body,
        };
    }

    fn handle_import_decl_error(
        &mut self,
        pos: usize,
        start_pos: usize,
    ) -> Result<bool, SyntaxError> {
        if pos >= self.source.len() {
            return Err(SyntaxError::EarlyEndOfFile(
                self.error_info_from_index(self.source.len() - 1),
            ));
        }
        self.position = start_pos;
        Err(SyntaxError::InvalidImportDeclaration(
            self.error_info_from_index(pos),
        ))
    }

    // Import declarations
    fn has_import_decl(&mut self) -> Result<bool, SyntaxError> {
        let Some(token) = self.peek() else {
            return Ok(false);
        };
        if token.token_type != TokenType::Import {
            return Ok(false);
        }
        // locked into import now
        let start_pos = self.position;
        self.position += 1;
        let Some(token) = self.peek() else {
            return self.handle_import_decl_error(self.position, start_pos);
        };
        if token.token_type != TokenType::Identifier {
            return self.handle_import_decl_error(self.position, start_pos);
        }
        self.position += 1;
        let Some(token) = self.peek() else {
            return self.handle_import_decl_error(self.position, start_pos);
        };
        if token.token_type != TokenType::Semicolon {
            return self.handle_import_decl_error(self.position, start_pos);
        }
        self.position = start_pos;
        return Ok(true);
    }

    fn parse_import_decl(&mut self) -> ImportDecl {
        assert!(self
            .has_import_decl()
            .expect("should have called has_import_decl previously"));
        let import_keyword = self.parse_token().unwrap();
        let id = self.parse_identifier();
        let semicolon = self.parse_token().unwrap();
        return ImportDecl {
            import_keyword,
            id,
            semicolon,
        };
    }

    pub fn parse_program(&mut self) -> Result<Program, SyntaxError> {
        let mut import_decl = Vec::new();
        while self.has_import_decl()? {
            import_decl.push(self.parse_import_decl());
        }
        let mut field_decl = Vec::new();
        loop {
            let (valid_field_decl, _) = self.has_field_decl()?;
            if !valid_field_decl {
                break;
            }
            field_decl.push(self.parse_field_decl());
        }
        let mut method_decl = Vec::new();
        loop {
            if !self.has_method_decl()? {
                break;
            }
            method_decl.push(self.parse_method_decl());
        }

        if !self.finished() {
            if self.peek().unwrap().token_type == TokenType::Identifier {
                return Err(SyntaxError::UntypedIdentifier(
                    self.error_info_from_index(self.position),
                ));
            }
            return Err(SyntaxError::ExtraneousTokens(
                self.error_info_from_index(self.position),
            ));
        }

        return Ok(Program {
            import_decl,
            field_decl,
            method_decl,
        });
    }

    pub fn parse_to_file(&mut self, mut writer: Box<dyn std::io::Write>) {
        match self.parse_program() {
            Ok(prog) => writeln!(writer, "{:#?}", prog).unwrap(),
            Err(e) => {
                writeln!(writer, "Error: {}", e).unwrap();
                std::process::exit(1);
            }
        }
    }
}
