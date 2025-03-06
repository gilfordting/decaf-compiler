use crate::scanner::tokens::Token;

#[derive(Debug, Clone, PartialEq)]
pub struct StringLiteral {
    pub token: Token,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CharLiteral {
    pub token: Token,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BoolLiteral {
    pub token: Token,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LongLiteral {
    pub token: Token,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IntLiteral {
    pub token: Token,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Identifier {
    pub token: Token,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Literal {
    Int(IntLiteral),
    Long(LongLiteral),
    Char(CharLiteral),
    Bool(BoolLiteral),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Type {
    pub token: Token, // must be Int, Long, Bool
}

#[derive(Debug, Clone, PartialEq)]
pub enum ReturnType {
    Value(Type),
    Empty(Token), // token should be void
}

#[derive(Debug, Clone, PartialEq)]
pub struct ArrayFieldDecl {
    pub id: Identifier,
    pub size: IntLiteral,
    pub square_braces: (Token, Token), // both square brace
}

#[derive(Debug, Clone, PartialEq)]
pub enum Variable {
    Singular(Identifier),
    Array(ArrayFieldDecl),
}

#[derive(Debug, Clone, PartialEq)]
pub struct FieldDecl {
    pub field_type: Type,
    pub vars: Vec<Variable>,
    pub commas: Vec<Token>,
    pub semicolon: Token,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    OrExpression(OrExpression),
}

// TODO: fix ExpressionType below
#[derive(Debug, Clone, PartialEq)]
pub enum ExpressionType {
    Or,
    Invalid,
}

#[derive(Debug, Clone, PartialEq)]
pub enum OrExpression {
    ConcreteOr(ConcreteOrExpression),
    AndExpression(AndExpression),
}

#[derive(Debug, Clone, PartialEq)]
pub enum OrExpressionType {
    ConcreteOr,
    AndExpression,
    Invalid,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConcreteOrExpression {
    pub left: AndExpression,
    pub op: Token,
    pub right: Box<OrExpression>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AndExpression {
    ConcreteAnd(ConcreteAndExpression),
    EqExpression(EqExpression),
}

#[derive(Debug, Clone, PartialEq)]
pub enum AndExpressionType {
    ConcreteAnd,
    EqExpression,
    Invalid,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConcreteAndExpression {
    pub left: EqExpression,
    pub op: Token,
    pub right: Box<AndExpression>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum EqExpression {
    ConcreteEq(ConcreteEqExpression),
    RelExpression(RelExpression),
}

#[derive(Debug, Clone, PartialEq)]
pub enum EqExpressionType {
    ConcreteEq,
    RelExpression,
    Invalid,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConcreteEqExpression {
    pub left: RelExpression,
    pub op: Token,
    pub right: Box<EqExpression>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RelExpression {
    ConcreteRel(ConcreteRelExpression),
    AddExpression(AddExpression),
}

#[derive(Debug, Clone, PartialEq)]
pub enum RelExpressionType {
    ConcreteRel,
    AddExpression,
    Invalid,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConcreteRelExpression {
    pub left: AddExpression,
    pub op: Token,
    pub right: Box<RelExpression>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AddExpression {
    ConcreteAdd(ConcreteAddExpression),
    MulExpression(MulExpression),
}

#[derive(Debug, Clone, PartialEq)]
pub enum AddExpressionType {
    ConcreteAdd,
    MulExpression,
    Invalid,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConcreteAddExpression {
    pub left: MulExpression,
    pub op: Token,
    pub right: Box<AddExpression>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum MulExpression {
    ConcreteMul(ConcreteMulExpression),
    CastExpression(CastExpression),
}

#[derive(Debug, Clone, PartialEq)]
pub enum MulExpressionType {
    ConcreteMul,
    CastExpression,
    Invalid,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConcreteMulExpression {
    pub left: CastExpression,
    pub op: Token,
    pub right: Box<MulExpression>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CastExpression {
    ConcreteCast(CastExpr),
    UnaryExpression(UnaryExpression),
}

#[derive(Debug, Clone, PartialEq)]
pub enum CastExpressionType {
    ConcreteCastInt,
    ConcreteCastLong,
    UnaryExpression,
    Invalid,
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnaryExpression {
    ConcreteNegation(NegationExpr),
    PrimaryExpression(PrimaryExpression),
}

#[derive(Debug, Clone, PartialEq)]
pub enum UnaryExpressionType {
    ConcreteNegationNumerical,
    ConcreteNegationLogical,
    PrimaryExpression,
    Invalid,
}

#[derive(Debug, Clone, PartialEq)]
pub enum PrimaryExpression {
    Location(Location),
    MethodCall(MethodCall),
    Literal(Literal),
    Length(LengthExpr),
    ParenthesizedExpr(ParenthesizedExpr),
}

#[derive(Debug, Clone, PartialEq)]
pub enum PrimaryExpressionType {
    Location,
    MethodCall,
    Literal,
    Length,
    ParenthesizedExpr,
    Invalid,
}

// // hacked grammar such that <expr> -> <expr'> binop <expr> | <expr'>
// #[derive(Debug, Clone, PartialEq)]
// pub enum Expression {
//     BinOp(BinOp),
//     Reg(ExpressionPrime),
// }

// #[derive(Debug, Clone, PartialEq)]
// pub enum ExpressionType {
//     BinOp,
//     Reg,
//     Invalid,
// }

// #[derive(Debug, Clone, PartialEq)]
// pub struct BinOp {
//     pub left: ExpressionPrime,
//     pub op: Token,
//     pub right: Box<Expression>,
// }

// // Expressions
// #[derive(Debug, Clone, PartialEq)]
// pub enum ExpressionPrime {
//     Location(Location),
//     MethodCall(MethodCall),
//     Literal(Literal),
//     CastExpr(CastExpr),
//     Length(LengthExpr),
//     Negation(NegationExpr),
//     ParenthesizedExpr(ParenthesizedExpr),
// }

// // This is for the has_location function in the parser
// #[derive(Debug, Clone, PartialEq)]
// pub enum ExpressionPrimeType {
//     Location,
//     MethodCall,
//     Literal,
//     IntCast,
//     LongCast,
//     Length,
//     NumericalNegate,
//     LogicalNegate,
//     ParenthesizedExpr,
//     Invalid,
// }

// Locations
#[derive(Debug, Clone, PartialEq)]
pub enum Location {
    RegVar(Identifier),
    Array(ArrLocation),
}

// This is for the has_location function
#[derive(Debug, Clone, PartialEq)]
pub enum LocationType {
    RegVar,
    Array,
    Invalid,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ArrLocation {
    pub arr_name: Identifier,
    pub square_braces: (Token, Token), // square brackets
    pub index: Box<Expression>,
}

// External arguments
#[derive(Debug, Clone, PartialEq)]
pub enum ExternArg {
    Expression(Expression),
    StrLiteral(StringLiteral),
}

// for has_extern_arg in parser
#[derive(Debug, Clone, PartialEq)]
pub enum ExternArgType {
    Expression,
    StrLiteral,
    Invalid,
}

// Method calls

#[derive(Debug, Clone, PartialEq)]
pub enum MethodCall {
    NoArgs(NoArgsMethodCall),
    Expressions(ExpressionMethodCall),
    ExternArgs(ExternArgMethodCall),
}

// for has_method_call function in parser
#[derive(Debug, Clone, PartialEq)]
pub enum MethodCallType {
    NoArgs,
    Expressions,
    ExternArgs,
    Invalid,
}

#[derive(Debug, Clone, PartialEq)]
pub struct NoArgsMethodCall {
    pub func_name: Identifier,
    pub parens: (Token, Token),
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExpressionMethodCall {
    pub func_name: Identifier,
    pub parens: (Token, Token),
    pub commas: Vec<Token>,
    pub args: Vec<Expression>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ExternArgMethodCall {
    pub func_name: Identifier,
    pub parens: (Token, Token),
    pub commas: Vec<Token>,
    pub args: Vec<ExternArg>,
}

// Casting expressions
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CastType {
    Int,
    Long,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CastExpr {
    Int(IntCastExpr),
    Long(LongCastExpr),
}

#[derive(Debug, Clone, PartialEq)]
pub struct IntCastExpr {
    pub int_keyword: Token,
    pub parens: (Token, Token),
    pub value: Box<CastExpression>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LongCastExpr {
    pub long_keyword: Token,
    pub parens: (Token, Token),
    pub value: Box<CastExpression>,
}

// Length operation
#[derive(Debug, Clone, PartialEq)]
pub struct LengthExpr {
    pub len_keyword: Token,
    pub parens: (Token, Token),
    pub id: Identifier,
}

// Casting expressions
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NegationType {
    Numerical,
    Logical,
}

#[derive(Debug, Clone, PartialEq)]
pub enum NegationExpr {
    Numerical(NumericalNegateExpr),
    Logical(LogicalNegateExpr),
}

// Negation
#[derive(Debug, Clone, PartialEq)]
pub struct NumericalNegateExpr {
    pub negation: Token,
    pub val: Box<UnaryExpression>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LogicalNegateExpr {
    pub negation: Token,
    pub val: Box<UnaryExpression>,
}

// Nested expression
#[derive(Debug, Clone, PartialEq)]
pub struct ParenthesizedExpr {
    pub parens: (Token, Token),
    pub val: Box<Expression>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AssignExpr {
    Assignment(RegAssignment),
    Increment(IncrAssignment),
}

#[derive(Debug, Clone, PartialEq)]
pub struct RegAssignment {
    pub assign_type: Token, // assign op
    pub value: Expression,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IncrAssignment {
    pub op: Token,
}

#[derive(Debug, Clone, PartialEq)]
pub struct VarAssignment {
    pub var: Location,
    pub assignment: AssignExpr,
}

// Statements

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Assignment(AssignStatement),
    MethodCall(MethodCallStatement),
    IfElse(IfElseStatement),
    ForLoop(ForLoopStatement),
    WhileLoop(WhileLoopStatement),
    Return(ReturnStatement),
    Break(BreakStatement),
    Continue(ContinueStatement),
}

#[derive(Debug, Clone, PartialEq)]
pub enum StatementType {
    Assignment,
    MethodCall,
    IfElse,
    ForLoop,
    WhileLoop,
    Return,
    Break,
    Continue,
    Invalid,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AssignStatement {
    pub var_assign: VarAssignment,
    pub semicolon: Token,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MethodCallStatement {
    pub call: MethodCall,
    pub semicolon: Token,
}

#[derive(Debug, Clone, PartialEq)]
pub struct IfElseStatement {
    pub if_keyword: Token,
    pub parens: (Token, Token),
    pub if_expr: Expression,
    pub if_body: Block,
    pub else_block: Option<ElseStatement>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ElseStatement {
    pub else_keyword: Token,
    pub else_body: Block,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ForLoopStatement {
    pub for_keyword: Token,
    pub parens: (Token, Token),
    pub semis: (Token, Token),
    pub eq: Token,
    pub loop_var: Identifier,
    pub initial_val: Expression,
    pub loop_check: Expression,
    pub loop_update: VarAssignment,
    pub loop_body: Block,
}

#[derive(Debug, Clone, PartialEq)]
pub struct WhileLoopStatement {
    pub while_keyword: Token,
    pub parens: (Token, Token),
    pub loop_check: Expression,
    pub loop_body: Block,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ReturnStatement {
    pub return_keyword: Token,
    pub return_val: Option<Expression>,
    pub semicolon: Token,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BreakStatement {
    pub break_keyword: Token,
    pub semicolon: Token,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ContinueStatement {
    pub continue_keyword: Token,
    pub semicolon: Token,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub braces: (Token, Token),
    pub fields: Vec<FieldDecl>,
    pub statements: Vec<Statement>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParamDef {
    pub typ: Type,
    pub id: Identifier,
}

// TODO: modify to use Option for parameter definitions
#[derive(Debug, Clone, PartialEq)]
pub struct MethodDecl {
    pub return_type: ReturnType,
    pub method_name: Identifier,
    pub parens: (Token, Token),
    pub param_list: Option<ParamList>,
    pub body: Block,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ParamList {
    pub param_defs: Vec<ParamDef>,
    pub commas: Vec<Token>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ImportDecl {
    pub import_keyword: Token, // must be Import
    pub id: Identifier,
    pub semicolon: Token, // must be Semicolon
}

#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub import_decl: Vec<ImportDecl>,
    pub field_decl: Vec<FieldDecl>,
    pub method_decl: Vec<MethodDecl>,
}
