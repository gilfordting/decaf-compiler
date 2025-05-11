use crate::ir::environment::*;

// Symbol table entries for variables and methods
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub enum IrVarType {
    Int,
    Long,
    Bool,
    None, // Added for void method calls used in expressions
}

#[derive(Debug, Clone, PartialEq)]
pub enum IrReturnType {
    Int,
    Long,
    Bool,
    Void,
}

impl IrReturnType {
    /// Converts an IrVarType to the corresponding IrReturnType
    pub fn from_var_type(var_type: &IrVarType) -> Self {
        match var_type {
            IrVarType::Int => IrReturnType::Int,
            IrVarType::Long => IrReturnType::Long,
            IrVarType::Bool => IrReturnType::Bool,
            IrVarType::None => IrReturnType::Void,
        }
    }

    /// Converts an IrReturnType to the corresponding IrVarType
    pub fn to_var_type(&self) -> IrVarType {
        match self {
            IrReturnType::Int => IrVarType::Int,
            IrReturnType::Long => IrVarType::Long,
            IrReturnType::Bool => IrVarType::Bool,
            IrReturnType::Void => IrVarType::None,
        }
    }
}

// IR nodes that correspond to AST nodes but with additional semantic information
#[derive(Debug, Clone)]
pub struct IrProgram {
    pub global_symbols: SymbolTable,
    pub methods: Vec<IrMethodDef>,
}

#[derive(Debug, Clone)]
pub struct IrMethodDef {
    pub name: String,
    pub descriptor: MethodDescriptor,
    pub local_symbols: SymbolTable,
    pub body: Box<IrBlock>,
}

#[derive(Debug, Clone)]
pub struct IrBlock {
    pub local_symbols: SymbolTable,
    pub statements: Vec<IrStatement>,
}

#[derive(Debug, Clone)]
pub enum IrStatement {
    Assignment(IrAssignment),
    MethodCall(IrMethodCall),
    IfElse(IrIfElse),
    ForLoop(IrForLoop),
    WhileLoop(IrWhileLoop),
    Return(IrReturn),
    Break,
    Continue,
}

#[derive(Debug, Clone)]
pub enum IrAssignment {
    EqualAssignment(IrEqualAssignment),
    AugmentedAssignment(IrAugmentedAssignment),
}

#[derive(Debug, Clone)]
pub struct IrEqualAssignment {
    pub target: IrLocation,
    pub value: Box<IrExpression>,
    pub resolved_type: IrVarType,
}

#[derive(Debug, Clone)]
pub struct IrAugmentedAssignment {
    pub target: IrLocation,
    pub value: Box<IrExpression>,
    pub operation: IrBinaryOperator,
    pub resolved_type: IrVarType,
}

#[derive(Debug, Clone)]
pub enum IrLocation {
    Variable {
        name: String,
        id: usize,
        // unique_name: String,
        descriptor: VariableDescriptor,
    },
    Array {
        name: String,
        id: usize,
        // unique_name: String,
        index: Box<IrExpression>,
        descriptor: VariableDescriptor,
    },
}

#[derive(Debug, Clone)]
pub struct IrMethodCall {
    pub name: String,
    pub args: Vec<IrExpression>,
    pub descriptor: MethodDescriptor,
    pub resolved_type: IrReturnType,
}

#[derive(Debug, Clone)]
pub enum IrExpression {
    BinaryOp {
        op: IrBinaryOperator,
        left: Box<IrExpression>,
        right: Box<IrExpression>,
        resolved_type: IrVarType,
    },
    Literal(IrLiteral),
    Location(IrLocation),
    MethodCall(IrMethodCall),
    Length {
        array_name: String,
        descriptor: VariableDescriptor,
    },
    Cast {
        expr: Box<IrExpression>,
        from_type: IrVarType,
        to_type: IrVarType,
    },
}

#[derive(Debug, Hash, Clone, PartialEq, Eq)]
pub enum IrBinaryOperator {
    Arithmetic(IrArithmeticOp),
    Comparison(IrComparisonOp),
    Logical(IrLogicalOp),
}

#[derive(Debug, Hash, Clone, PartialEq, Eq)]
pub enum IrArithmeticOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
}

#[derive(Debug, Hash, Clone, PartialEq, Eq)]
pub enum IrComparisonOp {
    LessThan,
    LessThanEqual,
    GreaterThan,
    GreaterThanEqual,
    Equal,
    NotEqual,
}

#[derive(Debug, Hash, Clone, PartialEq, Eq)]
pub enum IrLogicalOp {
    And,
    Or,
}

#[derive(Debug, Clone)]
pub struct IrLiteral {
    pub value: IrValue,
    pub resolved_type: IrVarType,
}

#[derive(Debug, Clone)]
pub enum IrValue {
    Int(i32),
    Long(i64),
    Bool(bool),
    String(String),
}

#[derive(Debug, Clone)]
pub struct IrIfElse {
    pub condition: Box<IrExpression>,
    pub if_block: Box<IrBlock>,
    pub else_block: Option<Box<IrBlock>>,
}

#[derive(Debug, Clone)]
pub struct IrForLoop {
    pub loop_var: IrLocation,
    pub initial_val: Box<IrExpression>,
    pub condition: Box<IrExpression>,
    pub update: Box<IrAssignment>,
    pub body: Box<IrBlock>,
}

#[derive(Debug, Clone)]
pub struct IrWhileLoop {
    pub condition: Box<IrExpression>,
    pub body: Box<IrBlock>,
}

#[derive(Debug, Clone)]
pub struct IrReturn {
    pub value: Option<Box<IrExpression>>,
    pub resolved_type: IrReturnType,
}
