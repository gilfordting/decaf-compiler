use crate::ir::types::*;

pub struct CfgBasicBlock {
    // sequence of statements
    pub instructions: Vec<CfgIrInstruction>,
    pub next_true_block_index: usize,
    pub next_false_block_index: Option<usize>,
}


impl CfgBasicBlock {
    pub fn new() -> Self {
        CfgBasicBlock {
            // initialize with empty/default values
            instructions: Vec::new(),
            next_true_block_index: 0,
            next_false_block_index: 0,
        }
    }
}


pub struct CfgIrMethodCall {
    pub name: String,
    pub args: Vec<CfgIrExpression>,
}


pub enum CfgIrValue {
    Variable(String, IrVarType),
    ArrayElement(String, usize),
    Literal(usize, IrVarType),
}

pub struct CfgIrJump {
    pub target: usize,
}

pub struct CfgIrJumpConditional {
    pub variable: String,
    pub true_target: usize,
    pub false_target: usize,
}
pub struct CfgIrBinaryOp {
    pub op: IrBinaryOp,
    pub left: String,
    pub right: String,
    pub result_type: IrVarType,
}

pub enum CfgIrInstruction {
    Jump(CfgIrJump),
    JumpConditional(CfgIrJumpConditional),
    Call(CfgIrMethodCall),
    BinaryOp(CfgIrBinaryOp),
}

pub enum CfgBlock {
    // sequence of statements
    // can be: assignments, method calls, if else, for/while loops, returns, breaks, continues
    BasicBlock(CfgBasicBlock),
    MethodCall(CfgMethodCall),
    IfElse(CfgIfElse),
    ForLoop(CfgForLoop),
    WhileLoop(CfgWhileLoop),
}
