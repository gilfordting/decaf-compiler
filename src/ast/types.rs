#[derive(Debug, Clone, PartialEq)]
pub struct SourceLocation {
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AstProgram {
    pub imports: Vec<AstImport>,
    pub fields: Vec<AstFieldDecl>,
    pub methods: Vec<AstMethodDef>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AstImport {
    pub name: String,
    pub location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Type {
    Int,
    Long,
    Bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AstFieldDecl {
    pub type_name: Type,
    pub vars: Vec<AstVariable>,
    pub location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AstVariable {
    pub name: String,
    pub array_size: Option<AstLiteral>,
    pub location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AstReturnType {
    Int,
    Long,
    Bool,
    Void,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AstMethodDef {
    pub return_type: AstReturnType,
    pub name: String,
    pub params: Vec<AstParam>,
    pub body: Box<AstBlock>,
    pub location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AstParam {
    pub type_name: String,
    pub name: String,
    pub location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AstBlock {
    pub fields: Vec<AstFieldDecl>,
    pub statements: Vec<AstStatement>,
    pub location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AstStatement {
    Assignment(AstAssignment),
    MethodCall(AstMethodCall),
    IfElse(AstIfElse),
    ForLoop(AstForLoop),
    WhileLoop(AstWhileLoop),
    Return(AstReturn),
    Break(SourceLocation),
    Continue(SourceLocation),
}

#[derive(Debug, Clone, PartialEq)]
pub enum AssignmentType {
    Equal,
    PlusEqual,
    MinusEqual,
    TimesEqual,
    DivideEqual,
    ModuloEqual,
    Increment,
    Decrement,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AstAssignment {
    pub var: AstLocation,
    pub op: AssignmentType,
    pub value: Option<Box<AstExpression>>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AstLocation {
    Variable(String, SourceLocation),
    Array {
        name: String,
        index: Box<AstExpression>,
        location: SourceLocation,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum BinaryOperator {
    Plus,
    Minus,
    Multiply,
    Divide,
    Modulo,
    LessThan,
    LessThanEqualTo,
    GreaterThan,
    GreaterThanEqualTo,
    Equal,
    NotEqual,
    LogicalAnd,
    LogicalOr,
}

#[derive(Debug, Clone, PartialEq)]
pub enum NegationType {
    Logical,
    Numerical,
}

#[derive(Debug, Clone, PartialEq)]
pub enum CastType {
    Int,
    Long,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AstExpression {
    BinaryOp {
        op: BinaryOperator,
        left: Box<AstExpression>,
        right: Box<AstExpression>,
        location: SourceLocation,
    },
    Negation {
        op: NegationType,
        expr: Box<AstExpression>,
        location: SourceLocation,
    },
    Literal(AstLiteral),
    Location(AstLocation),
    MethodCall(AstMethodCall),
    Length(String, SourceLocation),
    Cast {
        type_name: CastType,
        expr: Box<AstExpression>,
        location: SourceLocation,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum AstLiteral {
    Int(String, SourceLocation),
    Long(String, SourceLocation),
    Char(String, SourceLocation),
    Bool(String, SourceLocation),
}

#[derive(Debug, Clone, PartialEq)]
pub struct AstMethodCall {
    pub name: String,
    pub args: Vec<AstArg>,
    pub location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AstArg {
    Expression(AstExpression),
    ExternArg(String),
}

#[derive(Debug, Clone, PartialEq)]
pub struct AstIfElse {
    pub condition: Box<AstExpression>,
    pub if_body: Box<AstBlock>,
    pub else_body: Option<Box<AstBlock>>,
    pub location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AstForLoop {
    pub loop_var: String,
    pub initial_value: Box<AstExpression>,
    pub condition: Box<AstExpression>,
    pub update: Box<AstAssignment>,
    pub body: Box<AstBlock>,
    pub location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AstWhileLoop {
    pub condition: Box<AstExpression>,
    pub body: Box<AstBlock>,
    pub location: SourceLocation,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AstReturn {
    pub value: Option<Box<AstExpression>>,
    pub location: SourceLocation,
}
