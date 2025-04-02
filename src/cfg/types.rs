use crate::ir::types::*;

#[derive(Debug, Clone)]
pub struct CfgBlock {
    // sequence of statements
    pub instructions: Vec<CfgIrInstruction>,
    pub next_true_block_index: usize,
    pub next_false_block_index: Option<usize>,
}


impl CfgBlock {
    pub fn new() -> Self {
        CfgBlock {
            // initialize with empty/default values
            instructions: Vec::new(),
            next_true_block_index: 0,
            next_false_block_index: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct CfgIrMethodCall {
    pub dest: Option<CfgIrVariable>,
    pub name: String,
    pub args: Vec<CfgIrValue>,
    pub result_type: IrReturnType,
}

#[derive(Debug, Clone)]
pub struct CfgIrReturn {
    pub value: Option<CfgIrValue>,
    pub result_type: IrReturnType,
}

#[derive(Debug, Clone)]
pub struct CfgIrArrayRead {
    pub dest: CfgIrVariable,
    pub array_name: String,
    pub index: CfgIrValue,
    pub result_type: IrVarType,
}

#[derive(Debug, Clone)]
pub struct CfgIrArrayWrite {
    pub array_name: String,
    pub index: CfgIrValue,
    pub value: CfgIrValue,
}


#[derive(Debug, Clone)]
pub struct CfgIrVariable {
    pub name: String,
    pub var_type: IrVarType,
}

#[derive(Debug, Clone)]
pub struct CfgIrLiteral {
    pub value: IrValue,
    pub var_type: IrVarType,
}

#[derive(Debug, Clone)]
pub enum CfgIrValue {
    Variable(CfgIrVariable),
    Literal(CfgIrLiteral),
}

#[derive(Debug, Clone)]
pub struct CfgIrJump {
    pub target: usize,
}
#[derive(Debug, Clone)]
pub struct CfgIrJumpConditional {
    pub variable: String,
    pub true_target: usize,
    pub false_target: usize,
}
#[derive(Debug, Clone)]
pub struct CfgIrBinaryOp {
    pub dest: CfgIrVariable,
    pub op: IrBinaryOperator,
    pub left: CfgIrValue,
    pub right: CfgIrValue,
    pub result_type: IrVarType,
}
#[derive(Debug, Clone)]
pub struct CfgIrAssign {
    pub dest: CfgIrVariable,
    pub source: CfgIrValue,
    pub result_type: IrVarType,
}
#[derive(Debug, Clone)]
pub struct CfgIrAllocVariable {
    pub variable: CfgIrVariable,
    pub var_type: IrVarType,
}
#[derive(Debug, Clone)]
pub struct CfgIrAllocArray {
    pub array: CfgIrVariable,
    pub var_type: IrVarType,
    pub size: usize,
}

#[derive(Debug, Clone)]
pub struct CfgIrCast {
    pub dest: CfgIrVariable,
    pub source: CfgIrValue,
    pub source_type: IrVarType,
    pub target_type: IrVarType,
}

#[derive(Debug, Clone)]
pub enum CfgIrInstruction {
    Jump(CfgIrJump),
    JumpConditional(CfgIrJumpConditional),
    Call(CfgIrMethodCall),
    BinaryOp(CfgIrBinaryOp),
    Assign(CfgIrAssign),
    ArrayRead(CfgIrArrayRead),
    ArrayWrite(CfgIrArrayWrite),
    AllocVariable(CfgIrAllocVariable),
    AllocArray(CfgIrAllocArray),
    Return(CfgIrReturn),
    Cast(CfgIrCast),
    Exit,
}
