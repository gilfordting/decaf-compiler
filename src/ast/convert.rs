use crate::ast::types::*;
use crate::parser::types::*;
use crate::scanner::tokens::*;

pub trait AstGeneration {
    type Output;
    fn to_ast(&self) -> Self::Output;
}

// Implementations

impl AstGeneration for Program {
    type Output = AstProgram;

    fn to_ast(&self) -> AstProgram {
        AstProgram {
            imports: self.import_decl.iter().map(|i| i.to_ast()).collect(),
            fields: self.field_decl.iter().map(|f| f.to_ast()).collect(),
            methods: self.method_decl.iter().map(|m| m.to_ast()).collect(),
        }
    }
}

impl AstGeneration for ImportDecl {
    type Output = AstImport;

    fn to_ast(&self) -> AstImport {
        AstImport {
            name: self.id.token.lexeme.clone(),
            location: SourceLocation {
                line: self.id.token.line,
                column: self.id.token.column,
            },
        }
    }
}

impl AstGeneration for FieldDecl {
    type Output = AstFieldDecl;

    fn to_ast(&self) -> AstFieldDecl {
        let type_name = match self.field_type.token.token_type {
            TokenType::Int => AstVarType::Int,
            TokenType::Long => AstVarType::Long,
            TokenType::Bool => AstVarType::Bool,
            _ => panic!("Invalid type"),
        };

        AstFieldDecl {
            type_name,
            vars: self.vars.iter().map(|v| v.to_ast()).collect(),
            location: SourceLocation {
                line: self.field_type.token.line,
                column: self.field_type.token.column,
            },
        }
    }
}

// TODO: fix int literal thing
impl AstGeneration for Variable {
    type Output = AstVariable;

    fn to_ast(&self) -> AstVariable {
        match self {
            Variable::Singular(id) => AstVariable {
                name: id.token.lexeme.clone(),
                array_size: None,
                location: SourceLocation {
                    line: id.token.line,
                    column: id.token.column,
                },
            },
            Variable::Array(array_field_decl) => AstVariable {
                name: array_field_decl.id.token.lexeme.clone(),
                array_size: Some(array_field_decl.size.to_ast()),
                location: SourceLocation {
                    line: array_field_decl.id.token.line,
                    column: array_field_decl.id.token.column,
                },
            },
        }
    }
}

impl AstGeneration for MethodDecl {
    type Output = AstMethodDef;

    fn to_ast(&self) -> AstMethodDef {
        AstMethodDef {
            name: self.method_name.token.lexeme.clone(),
            return_type: match &self.return_type {
                ReturnType::Value(t) => match t.token.token_type {
                    TokenType::Int => AstReturnType::Int,
                    TokenType::Long => AstReturnType::Long,
                    TokenType::Bool => AstReturnType::Bool,
                    _ => panic!("Invalid return type"),
                },
                ReturnType::Empty(_) => AstReturnType::Void,
            },
            params: self
                .param_list
                .as_ref()
                .map(|p| p.param_defs.iter().map(|pd| pd.to_ast()).collect())
                .unwrap_or_default(),
            body: Box::new(self.body.to_ast()),
            location: SourceLocation {
                line: self.method_name.token.line,
                column: self.method_name.token.column,
            },
        }
    }
}

impl AstGeneration for ParamDef {
    type Output = AstParam;

    fn to_ast(&self) -> AstParam {
        AstParam {
            typ: match self.typ.token.token_type {
                TokenType::Int => AstVarType::Int,
                TokenType::Long => AstVarType::Long,
                TokenType::Bool => AstVarType::Bool,
                _ => panic!("invalid Type in ParamDef"),
            },
            name: self.id.token.lexeme.clone(),
            location: SourceLocation {
                line: self.id.token.line,
                column: self.id.token.column,
            },
        }
    }
}

impl AstGeneration for Block {
    type Output = AstBlock;

    fn to_ast(&self) -> AstBlock {
        AstBlock {
            fields: self.fields.iter().map(|f| f.to_ast()).collect(),
            statements: self.statements.iter().map(|s| s.to_ast()).collect(),
            location: SourceLocation {
                line: self.braces.0.line,
                column: self.braces.0.column,
            },
        }
    }
}

impl AstGeneration for Statement {
    type Output = AstStatement;

    fn to_ast(&self) -> AstStatement {
        match self {
            Statement::Assignment(s) => AstStatement::Assignment(s.to_ast()),
            Statement::MethodCall(s) => AstStatement::MethodCall(s.to_ast()),
            Statement::IfElse(s) => AstStatement::IfElse(s.to_ast()),
            Statement::ForLoop(s) => AstStatement::ForLoop(s.to_ast()),
            Statement::WhileLoop(s) => AstStatement::WhileLoop(s.to_ast()),
            Statement::Return(s) => AstStatement::Return(s.to_ast()),
            Statement::Break(s) => AstStatement::Break(SourceLocation {
                line: s.break_keyword.line,
                column: s.break_keyword.column,
            }),
            Statement::Continue(s) => AstStatement::Continue(SourceLocation {
                line: s.continue_keyword.line,
                column: s.continue_keyword.column,
            }),
        }
    }
}

// TODO: fix
impl AstGeneration for AssignStatement {
    type Output = AstAssignment;

    fn to_ast(&self) -> AstAssignment {
        let (op, value) = match &self.var_assign.assignment {
            AssignExpr::Assignment(a) => {
                let op = match a.assign_type.lexeme.as_str() {
                    "=" => AstEqualAssignType::Equal,
                    "+=" => AstEqualAssignType::PlusEqual,
                    "-=" => AstEqualAssignType::MinusEqual,
                    "*=" => AstEqualAssignType::TimesEqual,
                    "/=" => AstEqualAssignType::DivideEqual,
                    "%=" => AstEqualAssignType::ModuloEqual,
                    _ => panic!("Invalid assignment operator"),
                };
                let value = a.value.to_ast();
                (op, Some(Box::new(value)))
            }
            AssignExpr::Increment(i) => {
                let op = match i.op.lexeme.as_str() {
                    "++" => AstIncrementType::Increment,
                    "--" => AstIncrementType::Decrement,
                    _ => panic!("Invalid assignment operator"),
                };
                let value = None;
                (op, value)
            }
        };
        AstAssignment {
            var: self.var_assign.var.to_ast(),
            op,
            value,
        }
    }
}

impl AstGeneration for MethodCallStatement {
    type Output = AstMethodCall;

    fn to_ast(&self) -> AstMethodCall {
        self.call.to_ast()
    }
}

impl AstGeneration for IfElseStatement {
    type Output = AstIfElse;

    fn to_ast(&self) -> AstIfElse {
        AstIfElse {
            condition: Box::new(self.if_expr.to_ast()),
            if_body: Box::new(self.if_body.to_ast()),
            else_body: self
                .else_block
                .as_ref()
                .map(|e| Box::new(e.else_body.to_ast())),
            location: SourceLocation {
                line: self.if_keyword.line,
                column: self.if_keyword.column,
            },
        }
    }
}

impl AstGeneration for ForLoopStatement {
    type Output = AstForLoop;

    fn to_ast(&self) -> AstForLoop {
        return AstForLoop {
            loop_var: self.loop_var.token.lexeme.clone(),
            initial_val: Box::new(self.initial_val.to_ast()),
            loop_check: Box::new(self.loop_check.to_ast()),
            loop_update: Box::new(self.loop_update.to_ast()),
            loop_body: Box::new(self.loop_body.to_ast()),
            location: SourceLocation {
                line: self.for_keyword.line,
                column: self.for_keyword.column,
            },
        };
    }
}

impl AstGeneration for WhileLoopStatement {
    type Output = AstWhileLoop;

    fn to_ast(&self) -> AstWhileLoop {
        AstWhileLoop {
            condition: Box::new(self.loop_check.to_ast()),
            body: Box::new(self.loop_body.to_ast()),
            location: SourceLocation {
                line: self.while_keyword.line,
                column: self.while_keyword.column,
            },
        }
    }
}

impl AstGeneration for ReturnStatement {
    type Output = AstReturn;

    fn to_ast(&self) -> AstReturn {
        AstReturn {
            value: self.return_val.as_ref().map(|v| Box::new(v.to_ast())),
            location: SourceLocation {
                line: self.return_keyword.line,
                column: self.return_keyword.column,
            },
        }
    }
}

impl AstGeneration for VarAssignment {
    type Output = AstAssignment;

    fn to_ast(&self) -> AstAssignment {
        match &self.assignment {
            AssignExpr::Assignment(reg_assign) => {
                let op = match reg_assign.assign_type.token_type {
                    TokenType::Assign => AstEqualAssignType::Equal,
                    TokenType::PlusAssign => AstEqualAssignType::PlusEqual,
                    TokenType::MinusAssign => AstEqualAssignType::MinusEqual,
                    TokenType::MultiplyAssign => AstEqualAssignType::TimesEqual,
                    TokenType::DivideAssign => AstEqualAssignType::DivideEqual,
                    TokenType::ModuloAssign => AstEqualAssignType::ModuloEqual,
                    _ => panic!("Invalid assignment operator"),
                };
                AstAssignment::EqualAssign {
                    var: self.var.to_ast(),
                    op,
                    value: Box::new(reg_assign.value.to_ast()),
                }
            }
            AssignExpr::Increment(incr_assign) => {
                let op = match incr_assign.op.token_type {
                    TokenType::Increment => AstIncrementType::Increment,
                    TokenType::Decrement => AstIncrementType::Decrement,
                    _ => panic!("Invalid increment operator"),
                };
                AstAssignment::Increment {
                    var: self.var.to_ast(),
                    op,
                }
            }
        }
    }
}

// TODO: fix
impl AstGeneration for Location {
    type Output = AstLocation;

    fn to_ast(&self) -> AstLocation {
        match self {
            Location::RegVar(id) => AstLocation::Variable {
                name: id.token.lexeme.clone(),
                location: SourceLocation {
                    line: id.token.line,
                    column: id.token.column,
                },
            },
            Location::Array(arr) => AstLocation::Array {
                name: arr.arr_name.token.lexeme.clone(),
                index: Box::new(arr.index.to_ast()),
                location: SourceLocation {
                    line: arr.arr_name.token.line,
                    column: arr.arr_name.token.column,
                },
            },
        }
    }
}

impl AstGeneration for Expression {
    type Output = AstExpression;

    fn to_ast(&self) -> AstExpression {
        match self {
            Expression::OrExpression(e) => e.to_ast(),
        }
    }
}

impl AstGeneration for OrExpression {
    type Output = AstExpression;

    fn to_ast(&self) -> AstExpression {
        match self {
            OrExpression::ConcreteOr(e) => AstExpression::BinaryOp {
                op: AstBinaryOperator::LogicalOr,
                left: Box::new(e.left.to_ast()),
                right: Box::new(e.right.to_ast()),
                location: SourceLocation {
                    line: e.op.line,
                    column: e.op.column,
                },
            },
            OrExpression::AndExpression(e) => e.to_ast(),
        }
    }
}

impl AstGeneration for AndExpression {
    type Output = AstExpression;

    fn to_ast(&self) -> AstExpression {
        match self {
            AndExpression::ConcreteAnd(e) => AstExpression::BinaryOp {
                op: AstBinaryOperator::LogicalAnd,
                left: Box::new(e.left.to_ast()),
                right: Box::new(e.right.to_ast()),
                location: SourceLocation {
                    line: e.op.line,
                    column: e.op.column,
                },
            },
            AndExpression::EqExpression(e) => e.to_ast(),
        }
    }
}

impl AstGeneration for EqExpression {
    type Output = AstExpression;

    fn to_ast(&self) -> AstExpression {
        match self {
            EqExpression::ConcreteEq(e) => AstExpression::BinaryOp {
                op: match e.op.token_type {
                    TokenType::EqualCompare => AstBinaryOperator::Equal,
                    TokenType::NotEqualCompare => AstBinaryOperator::NotEqual,
                    _ => panic!("invalid op in EqExpression"),
                },
                left: Box::new(e.left.to_ast()),
                right: Box::new(e.right.to_ast()),
                location: SourceLocation {
                    line: e.op.line,
                    column: e.op.column,
                },
            },
            EqExpression::RelExpression(e) => e.to_ast(),
        }
    }
}

impl AstGeneration for RelExpression {
    type Output = AstExpression;

    fn to_ast(&self) -> AstExpression {
        match self {
            RelExpression::ConcreteRel(e) => AstExpression::BinaryOp {
                op: match e.op.token_type {
                    TokenType::LessThan => AstBinaryOperator::LessThan,
                    TokenType::LessThanEqualTo => AstBinaryOperator::LessThanEqualTo,
                    TokenType::GreaterThan => AstBinaryOperator::GreaterThan,
                    TokenType::GreaterThanEqualTo => AstBinaryOperator::GreaterThanEqualTo,
                    _ => panic!("invalid op in RelExpression"),
                },
                left: Box::new(e.left.to_ast()),
                right: Box::new(e.right.to_ast()),
                location: SourceLocation {
                    line: e.op.line,
                    column: e.op.column,
                },
            },
            RelExpression::AddExpression(e) => e.to_ast(),
        }
    }
}

impl AstGeneration for AddExpression {
    type Output = AstExpression;

    fn to_ast(&self) -> AstExpression {
        match self {
            AddExpression::ConcreteAdd(e) => AstExpression::BinaryOp {
                op: match e.op.token_type {
                    TokenType::Plus => AstBinaryOperator::Plus,
                    TokenType::Minus => AstBinaryOperator::Minus,
                    _ => panic!("invalid op in AddExpression"),
                },
                left: Box::new(e.left.to_ast()),
                right: Box::new(e.right.to_ast()),
                location: SourceLocation {
                    line: e.op.line,
                    column: e.op.column,
                },
            },
            AddExpression::MulExpression(e) => e.to_ast(),
        }
    }
}

impl AstGeneration for MulExpression {
    type Output = AstExpression;

    fn to_ast(&self) -> AstExpression {
        match self {
            MulExpression::ConcreteMul(e) => AstExpression::BinaryOp {
                op: match e.op.token_type {
                    TokenType::Multiply => AstBinaryOperator::Multiply,
                    TokenType::Divide => AstBinaryOperator::Divide,
                    TokenType::Modulo => AstBinaryOperator::Modulo,
                    _ => panic!("invalid op in RelExpression"),
                },
                left: Box::new(e.left.to_ast()),
                right: Box::new(e.right.to_ast()),
                location: SourceLocation {
                    line: e.op.line,
                    column: e.op.column,
                },
            },
            MulExpression::CastExpression(e) => e.to_ast(),
        }
    }
}

impl AstGeneration for CastExpression {
    type Output = AstExpression;

    fn to_ast(&self) -> AstExpression {
        match self {
            CastExpression::ConcreteCast(e) => e.to_ast(),
            CastExpression::UnaryExpression(e) => e.to_ast(),
        }
    }
}

impl AstGeneration for CastExpr {
    type Output = AstExpression;

    fn to_ast(&self) -> AstExpression {
        match self {
            CastExpr::Int(e) => AstExpression::Cast {
                type_name: AstCastType::Int,
                expr: Box::new(e.value.to_ast()),
                location: SourceLocation {
                    line: e.int_keyword.line,
                    column: e.int_keyword.column,
                },
            },
            CastExpr::Long(e) => AstExpression::Cast {
                type_name: AstCastType::Long,
                expr: Box::new(e.value.to_ast()),
                location: SourceLocation {
                    line: e.long_keyword.line,
                    column: e.long_keyword.column,
                },
            },
        }
    }
}

impl AstGeneration for UnaryExpression {
    type Output = AstExpression;

    fn to_ast(&self) -> AstExpression {
        match self {
            UnaryExpression::ConcreteNegation(e) => e.to_ast(),
            UnaryExpression::PrimaryExpression(e) => e.to_ast(),
        }
    }
}

impl AstGeneration for NegationExpr {
    type Output = AstExpression;

    fn to_ast(&self) -> AstExpression {
        match self {
            NegationExpr::Numerical(e) => AstExpression::Negation {
                op: AstNegationType::Numerical,
                expr: Box::new(e.val.to_ast()),
                location: SourceLocation {
                    line: e.negation.line,
                    column: e.negation.column,
                },
            },
            NegationExpr::Logical(e) => AstExpression::Negation {
                op: AstNegationType::Logical,
                expr: Box::new(e.val.to_ast()),
                location: SourceLocation {
                    line: e.negation.line,
                    column: e.negation.column,
                },
            },
        }
    }
}

impl AstGeneration for PrimaryExpression {
    type Output = AstExpression;

    fn to_ast(&self) -> AstExpression {
        match self {
            PrimaryExpression::Location(l) => AstExpression::Location(l.to_ast()),
            PrimaryExpression::MethodCall(m) => AstExpression::MethodCall(m.to_ast()),
            PrimaryExpression::Literal(l) => AstExpression::Literal(l.to_ast()),
            PrimaryExpression::Length(e) => AstExpression::Length {
                id: e.id.token.lexeme.clone(),
                location: SourceLocation {
                    line: e.len_keyword.line,
                    column: e.len_keyword.column,
                },
            },
            PrimaryExpression::ParenthesizedExpr(e) => e.val.to_ast(),
        }
    }
}

impl AstGeneration for Literal {
    type Output = AstLiteral;

    fn to_ast(&self) -> AstLiteral {
        match self {
            Literal::Int(l) => AstLiteral::Int {
                raw_str: l.token.lexeme.parse().unwrap(),
                location: SourceLocation {
                    line: l.token.line,
                    column: l.token.column,
                },
            },
            Literal::Long(l) => AstLiteral::Long {
                raw_str: l.token.lexeme.parse().unwrap(),
                location: SourceLocation {
                    line: l.token.line,
                    column: l.token.column,
                },
            },
            Literal::Char(l) => AstLiteral::Char {
                raw_str: l.token.lexeme.clone(),
                location: SourceLocation {
                    line: l.token.line,
                    column: l.token.column,
                },
            },
            Literal::Bool(l) => AstLiteral::Bool {
                value: match l.token.token_type {
                    TokenType::True => AstBoolValue::True,
                    TokenType::False => AstBoolValue::False,
                    _ => panic!("BoolLiteral had invalid token type"),
                },
                location: SourceLocation {
                    line: l.token.line,
                    column: l.token.column,
                },
            },
        }
    }
}

impl AstGeneration for MethodCall {
    type Output = AstMethodCall;

    fn to_ast(&self) -> AstMethodCall {
        match self {
            MethodCall::NoArgs(call) => AstMethodCall {
                name: call.func_name.token.lexeme.clone(),
                args: vec![],
                location: SourceLocation {
                    line: call.func_name.token.line,
                    column: call.func_name.token.column,
                },
            },
            MethodCall::Expressions(call) => AstMethodCall {
                name: call.func_name.token.lexeme.clone(),
                args: call
                    .args
                    .iter()
                    .map(|a| AstArg::Expression(a.to_ast()))
                    .collect(),
                location: SourceLocation {
                    line: call.func_name.token.line,
                    column: call.func_name.token.column,
                },
            },
            MethodCall::ExternArgs(call) => AstMethodCall {
                name: call.func_name.token.lexeme.clone(),
                args: call
                    .args
                    .iter()
                    .map(|a| match a {
                        ExternArg::Expression(e) => AstArg::Expression(e.to_ast()),
                        ExternArg::StrLiteral(s) => AstArg::StringLiteral {
                            raw_str: s.token.lexeme.clone(),
                            location: SourceLocation {
                                line: s.token.line,
                                column: s.token.column,
                            },
                        },
                    })
                    .collect(),
                location: SourceLocation {
                    line: call.func_name.token.line,
                    column: call.func_name.token.column,
                },
            },
        }
    }
}

impl AstGeneration for ParenthesizedExpr {
    type Output = AstExpression;

    fn to_ast(&self) -> AstExpression {
        self.val.to_ast()
    }
}
