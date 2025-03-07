use std::collections::HashMap;
use crate::ast::types::{AstVarType, AstReturnType, SourceLocation};

// Symbol table entries for variables and methods
#[derive(Debug, Clone, PartialEq)]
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

#[derive(Debug, Clone)]
pub struct VariableDescriptor {
    pub var_type: IrVarType,
    pub is_array: bool,
    pub array_size: Option<usize>,  // Resolved array size
    pub location: SourceLocation,
}

#[derive(Debug, Clone)]
pub struct MethodDescriptor {
    pub return_type: IrReturnType,
    pub params: Vec<(String, IrVarType)>,  // (param_name, param_type)
    pub location: SourceLocation,
}

// First, define the Symbol enum
#[derive(Debug, Clone)]
pub enum Symbol {
    Variable(VariableDescriptor),
    Method(MethodDescriptor),
    Import(SourceLocation),
}

// Then modify SymbolTable to use a single HashMap
#[derive(Debug, Clone)]
pub struct SymbolTable {
    pub symbols: HashMap<String, Symbol>,
    pub parent: Option<Box<SymbolTable>>,
}

// Update the SymbolTable implementation
impl SymbolTable {
    pub fn new() -> Self {
        Self {
            symbols: HashMap::new(),
            parent: None,
        }
    }
    
    pub fn lookup_variable_nonrecursive(&self, name: &str) -> Option<&VariableDescriptor> {
        match self.lookup_symbol(name) {
            Some(Symbol::Variable(desc)) => Some(desc),
            _ => None,
        }
    }

    pub fn lookup_method(&self, name: &str) -> Option<&MethodDescriptor> {
        match self.lookup_symbol(name) {
            Some(Symbol::Method(desc)) => Some(desc),
            _ => None,
        }
    }

    pub fn lookup_import(&self, name: &str) -> Option<&SourceLocation> {
        match self.lookup_symbol(name) {
            Some(Symbol::Import(loc)) => Some(loc),
            _ => None,
        }
    }
    /*
    fn lookup_symbol(&self, name: &str) -> Option<&Symbol> {
        // First check current scope
        if let Some(symbol) = self.symbols.get(name) {
            return Some(symbol);
        }
        
        // Then check parent scopes
        if let Some(parent) = &self.parent {
            return parent.lookup_symbol(name);
        }
        
        None
    }
    */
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
pub struct IrAssignment {
    pub target: IrLocation,
    pub value: Box<IrExpression>,
    pub resolved_type: IrVarType,
}

#[derive(Debug, Clone)]
pub enum IrLocation {
    Variable {
        name: String,
        descriptor: VariableDescriptor,
    },
    Array {
        name: String,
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

#[derive(Debug, Clone)]
pub enum IrBinaryOperator {
    Arithmetic(IrArithmeticOp),
    Comparison(IrComparisonOp),
    Logical(IrLogicalOp),
    Equal(IrEqualOp),
}

#[derive(Debug, Clone)]
pub enum IrArithmeticOp {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulo,
}

#[derive(Debug, Clone)]
pub enum IrComparisonOp {
    LessThan,
    LessThanEqual,
    GreaterThan,
    GreaterThanEqual,
}

#[derive(Debug, Clone)]
pub enum IrEqualOp {
    Equal,
    NotEqual,
}

#[derive(Debug, Clone)]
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
