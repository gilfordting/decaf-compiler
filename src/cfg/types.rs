use crate::ir::types::*;
use petgraph::graph::DiGraph;
use std::hash::Hash;

// The overall *program* is several ControlFlowGraph objects that need to be strung together, with variable definitions in global scope
#[derive(Debug, Clone)]
pub struct CfgProgram {
    // no imports needed
    pub main: ControlFlowGraph,
    pub methods: Vec<ControlFlowGraph>,
    pub global_vars: Vec<CfgInstruction>, // TODO: ehhh idk
}

#[derive(Debug, Clone)]
pub struct ControlFlowGraph {
    pub graph: DiGraph<CfgBasicBlock, CfgEdgeType>,
    pub entry_block: usize,
    pub method_name: String,
}

// Because basic blocks are immutable and contain references to other basic blocks, information about edges and conditional branches are stored in the edges of the graph, and not the nodes.
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum CfgEdgeType {
    Unconditional,
    True,
    False,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct CfgBasicBlock {
    pub method_name: String, // a single method gets split into multiple basic blocks, so all the contained CFG nodes should keep track of it as well. TODO: can we just use the thing in the overall CFG?
    pub instructions: Vec<CfgInstruction>,
    // Distinction between:
    // arguments
    // definition of regular variables
    // definition of arrays
    // definition in program --> allocation in assembly
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum CfgVarType {
    Int,
    Long,
    Bool,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum CfgVarOrigin {
    Canonical, // variables that have corresponding definitions in the originating source code
    Temp, // temporary variables that pop out due to linearization -- binary expressions, compound assignments, array reads/writes, etc.
    String, // strings that get pulled into the .data section
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum CfgVarScope {
    Local,  // within a method
    Global, // in global scope
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct CfgVariable {
    pub name: String,
    pub version: usize,
    pub var_type: CfgVarType,
    pub origin: CfgVarOrigin,
    pub scope: CfgVarScope,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct CfgArray {
    pub array: CfgVariable, // origin should be Canonical
    pub size: usize, // although this is technically unbounded as long as it's a positive integer?
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum CfgValue {
    Variable(CfgVariable),
    Literal(CfgLiteral),
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum CfgLiteral {
    Int(i32),
    Long(i64),
    Bool(bool),
    String(String),
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum CfgInstruction {
    // --- variables.rs ---
    // Assemble
    Assign {
        // assignment of regular variables -- this encompasses a = b, a = temp1, a = 3, etc.
        dest: CfgVariable,
        source: CfgValue,
    },
    ArrayRead {
        // dest = array read at index
        dest: CfgVariable,
        arr_name: String, // TODO: is this the best type to have here?
        index: CfgValue,
    },
    ArrayWrite {
        arr_name: String,
        index: CfgValue,
        value: CfgValue,
    },
    // AssembleGlobal
    StringAssign {
        // All strings get pulled out of their blocks into the global scope; basic blocks now just use temp vars that map to memory locations
        dest: CfgVariable, // will end up as a variable with String scope; should be named like fstring_0
        value: String,
    },
    VariableDef(CfgVariable),
    ArrayDef(CfgArray),
    // --- operations.rs ---
    BinaryOp {
        dest: CfgVariable,
        op: IrBinaryOperator, // TODO: should this be changed to be a Cfg type
        // can only be literal or variable, after linearizing
        left: CfgValue,
        right: CfgValue,
    },
    Cast {
        dest: CfgVariable,
        source: CfgValue,
        target_type: CfgVarType, // cannot be Bool
    },
    // --- functions.rs ---
    // we don't need imports -- we just assume that the linker will find the correct name for us
    // Import(CfgIrImport),
    MethodCall {
        dest: Option<CfgVariable>,
        method_name: String,
        args: Vec<CfgValue>,
    },
    Return(Option<CfgValue>),
    // --- control_flow.rs ---
    // Now unneeded due to petgraph structure -- done on another level
    // Jump(CfgIrJump),                       // conversion in control_flow.rs
    // JumpConditional(CfgIrJumpConditional), // conversion in control_flow.rs
    // -- program.rs ---
    ArgumentDefs(Vec<CfgVariable>),
    // AllocateArgument(CfgIrAllocateArgument), // does not have trait directly, used for CfgBlockProcessed trait
    ControlDroppedError, // TODO: what to do with this in new structure?
    // if exit block without return statement in a non-void method, insert control dropped error?
    Exit,
}
