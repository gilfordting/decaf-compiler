#[derive(Debug, Clone, PartialEq)]
pub struct SourceLocation {
    pub line: usize,
    pub column: usize,
    pub file: String,
}

impl std::fmt::Display for SourceLocation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "line {}, column {}", self.line, self.column)
    }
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
pub enum AstVarType {
    Int,
    Long,
    Bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AstFieldDecl {
    pub type_name: AstVarType,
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
    pub typ: AstVarType,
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
pub enum AstEqualAssignType {
    Equal,
    PlusEqual,
    MinusEqual,
    TimesEqual,
    DivideEqual,
    ModuloEqual,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AstIncrementType {
    Increment,
    Decrement,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AstAssignment {
    EqualAssign {
        var: AstLocation,
        op: AstEqualAssignType,
        value: Box<AstExpression>,
    },
    Increment {
        var: AstLocation,
        op: AstIncrementType,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum AstLocation {
    Variable {
        name: String,
        location: SourceLocation,
    },
    Array {
        name: String,
        index: Box<AstExpression>,
        location: SourceLocation,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum AstBinaryOperator {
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
pub enum AstCastType {
    Int,
    Long,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AstNegationType {
    Numerical,
    Logical,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AstExpression {
    BinaryOp {
        op: AstBinaryOperator,
        left: Box<AstExpression>,
        right: Box<AstExpression>,
        location: SourceLocation,
    },
    Negation {
        op: AstNegationType,
        expr: Box<AstExpression>,
        location: SourceLocation,
    },
    Literal(AstLiteral),
    Location(AstLocation),
    MethodCall(AstMethodCall),
    Length {
        id: String,
        location: SourceLocation,
    },
    Cast {
        type_name: AstCastType,
        expr: Box<AstExpression>,
        location: SourceLocation,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub enum AstBoolValue {
    True,
    False,
}

#[derive(Debug, Clone, PartialEq)]
pub enum AstLiteral {
    Int {
        raw_str: String,
        location: SourceLocation,
    },
    Long {
        raw_str: String,
        location: SourceLocation,
    },
    Char {
        raw_str: String,
        location: SourceLocation,
    },
    Bool {
        value: AstBoolValue,
        location: SourceLocation,
    },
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
    StringLiteral {
        raw_str: String,
        location: SourceLocation,
    },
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
    pub initial_val: Box<AstExpression>,
    pub loop_check: Box<AstExpression>,
    pub loop_update: Box<AstAssignment>,
    pub loop_body: Box<AstBlock>,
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
