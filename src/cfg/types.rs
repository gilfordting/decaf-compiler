use crate::ir::types::*;

// done
#[derive(Debug, Clone)]
pub struct CfgBlock {
    // sequence of statements
    pub instructions: Vec<CfgIrInstruction>,
    pub true_parent_blocks: Vec<usize>,
    pub false_parent_blocks: Vec<usize>,
    pub method_name: String,
    pub method_index: usize,
    pub next_true_block_index: usize,
    pub next_false_block_index: Option<usize>,
    pub loop_depth: usize,
    pub loop_header: usize,
}

// done
pub struct CfgBlockProcessed {
    pub args: Vec<CfgIrInstruction>,
    pub variable_allocations: Vec<CfgIrInstruction>,
    pub instructions: Vec<CfgIrInstruction>,
    pub true_parent_blocks: Vec<usize>,
    pub false_parent_blocks: Vec<usize>,
    pub method_name: String,
    pub method_index: usize,
    pub next_true_block_index: usize,
    pub next_false_block_index: Option<usize>,
    pub block_index: usize,
    pub loop_depth: usize,
    pub loop_header: usize,
}

impl CfgBlock {
    pub fn new() -> Self {
        CfgBlock {
            // initialize with empty/default values
            instructions: Vec::new(),
            true_parent_blocks: Vec::new(),
            false_parent_blocks: Vec::new(),
            method_name: String::new(),
            method_index: 0,
            next_true_block_index: 0,
            next_false_block_index: None,
            loop_depth: 0,
            loop_header: 0,
        }
    }

    pub fn new_with_loop_info(loop_depth: usize, loop_header: usize) -> Self {
        CfgBlock {
            instructions: Vec::new(),
            true_parent_blocks: Vec::new(),
            false_parent_blocks: Vec::new(),
            method_name: String::new(),
            method_index: 0,
            next_true_block_index: 0,
            next_false_block_index: None,
            loop_depth: loop_depth,
            loop_header: loop_header,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CfgIrMethodInformation {
    pub name: String,
    pub args: Vec<CfgIrVariable>,
    pub result_type: IrReturnType,
}

// done
#[derive(Debug, Clone)]
pub struct CfgIrMethodCall {
    pub dest: Option<CfgIrVariable>,
    pub name: String,
    pub args: Vec<CfgIrValue>,
    pub result_type: IrReturnType,
}

// done
#[derive(Debug, Clone)]
pub struct CfgIrReturn {
    pub value: Option<CfgIrValue>,
    pub result_type: IrReturnType,
}

// done, impl
#[derive(Debug, Clone)]
pub struct CfgIrArrayRead {
    pub dest: CfgIrVariable,
    pub array: CfgIrVariable,
    pub index: CfgIrValue,
    pub result_type: IrVarType,
}

// done
#[derive(Debug, Clone)]
pub struct CfgIrArrayWrite {
    pub array: CfgIrVariable,
    pub index: CfgIrValue,
    pub value: CfgIrValue,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum CfgIrVarOrigin {
    Canonical(String),
    Temp,
    String,
}

// done, impl
#[derive(Debug, Clone, Hash, Eq, PartialEq)]
pub struct CfgIrVariable {
    pub origin: CfgIrVarOrigin,
    pub id: usize,
    pub var_type: IrVarType,
    pub is_global: bool,
}

impl std::fmt::Display for CfgIrVariable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.origin {
            CfgIrVarOrigin::Canonical(name) => write!(f, "{}_{}", name, self.id),
            CfgIrVarOrigin::Temp => write!(f, "temp{}", self.id),
            CfgIrVarOrigin::String => write!(f, "format_str_{}", self.id),
        }
    }
}

// done, impl
#[derive(Debug, Clone)]
pub struct CfgIrLiteral {
    pub value: IrValue,
    pub var_type: IrVarType,
}

// done, impl
#[derive(Debug, Clone)]
pub enum CfgIrValue {
    Variable(CfgIrVariable),
    Literal(CfgIrLiteral),
}

// done
#[derive(Debug, Clone)]
pub struct CfgIrJump {
    pub target: usize,
}
// done
#[derive(Debug, Clone)]
pub struct CfgIrJumpConditional {
    pub variable: CfgIrVariable,
    pub true_target: usize,
    pub false_target: usize,
}

// done
#[derive(Debug, Clone)]
pub enum CfgIrVarType {
    Int,
    Long,
    Bool,
    None, // Added for void method calls used in expressions
}

// done
#[derive(Debug, Clone)]
pub struct CfgIrBinaryOp {
    pub dest: CfgIrVariable,
    pub op: IrBinaryOperator,
    pub left: CfgIrValue,
    pub right: CfgIrValue,
    pub result_type: IrVarType,
}

// done, impl
#[derive(Debug, Clone)]
pub struct CfgIrAssign {
    pub dest: CfgIrVariable,
    pub source: CfgIrValue,
    pub result_type: IrVarType,
}
// done, def
#[derive(Debug, Clone)]
pub struct CfgIrAllocVariable {
    pub variable: CfgIrVariable,
    pub var_type: IrVarType,
}
// done, def
#[derive(Debug, Clone)]
pub struct CfgIrAllocArray {
    pub array: CfgIrVariable,
    pub var_type: IrVarType,
    pub size: usize,
}

// done
#[derive(Debug, Clone)]
pub struct CfgIrCast {
    pub dest: CfgIrVariable,
    pub source: CfgIrValue,
    pub source_type: IrVarType,
    pub target_type: IrVarType,
}

// done, under Assign
#[derive(Debug, Clone)]
pub struct CfgIrStringAssign {
    pub dest: CfgIrVariable,
    pub value: String,
}

// done, unneeded
#[derive(Debug, Clone)]
pub struct CfgIrImport {
    pub name: String,
}

// done
#[derive(Debug, Clone)]
pub struct CfgIrControlDroppedError {
    pub method_name: String,
}

// done
#[derive(Debug, Clone)]
pub struct CfgIrAllocateArgument {
    pub dest: CfgIrVariable,
    pub arg_index: usize,
    pub result_type: IrVarType,
}

#[derive(Debug, Clone)]
pub enum CfgIrInstruction {
    // --- variables.rs ---
    // Assemble
    Assign(CfgIrAssign),
    ArrayRead(CfgIrArrayRead),
    ArrayWrite(CfgIrArrayWrite),
    // AssembleGlobal
    StringAssign(CfgIrStringAssign),
    AllocVariable(CfgIrAllocVariable), // does not have trait directly, used for CfgBlockProcessed trait
    AllocArray(CfgIrAllocArray), // does not have trait directly, used for CfgBlockProcessed trait
    // --- operations.rs ---
    BinaryOp(CfgIrBinaryOp),
    Cast(CfgIrCast),
    // --- functions.rs ---
    Import(CfgIrImport),
    Call(CfgIrMethodCall),
    Return(CfgIrReturn),
    // --- control_flow.rs ---
    Jump(CfgIrJump),                       // conversion in control_flow.rs
    JumpConditional(CfgIrJumpConditional), // conversion in control_flow.rs
    // -- program.rs ---
    AllocateArgument(CfgIrAllocateArgument), // does not have trait directly, used for CfgBlockProcessed trait
    ControlDroppedError(CfgIrControlDroppedError),
    Exit,
}
