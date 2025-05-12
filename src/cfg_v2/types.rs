use crate::ir::types::*;
use petgraph::graph::DiGraph;
use std::{collections::HashMap, hash::Hash};

// several ControlFlowGraph objects that need to be strung together, with variable definitions in global scope
#[derive(Debug, Clone)]
pub struct ControlFlowGraph {
    pub graph: DiGraph<CfgBasicBlock, CfgEdgeType>,
    pub main_entry: usize,    // NodeIndex for `main` entry block
    pub globals_entry: usize, // NodeIndex for global variable definitions block, linked to main entrypoint
    pub method_entries: HashMap<String, usize>, // mapping method name to entry block's NodeIndex, for non-main methods
}

// Because basic blocks are immutable and contain no references to other basic blocks, information about edges and conditional branches are stored in the edges of the graph, and not the nodes.
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum CfgEdgeType {
    Unconditional,
    True,
    False,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct CfgBasicBlock {
    pub method_name: Option<String>, // a single method gets split into multiple basic blocks, so all the contained CFG nodes should keep track of it as well. TODO: can we just use the thing in the overall CFG?
    // TODO: allocations for args and variables?
    // method name won't exist for the global scope block or the exit block
    pub is_method_entry_block: bool,
    pub instructions: Vec<CfgInstruction>,
    pub conditional: Option<(CfgVariable, Option<IrComparisonOp>)>, // if exists, tells us which variable to check for branch
                                                                    // Last instruction will contain branch info
                                                                    // Distinction between:
                                                                    // arguments
                                                                    // definition of regular variables
                                                                    // definition of arrays
                                                                    // definition in program --> allocation in assembly
    pub loop_depth: usize,
    pub loop_header: usize,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum CfgVarType {
    Int,
    Long,
    Bool,
    String,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum CfgVarOrigin {
    Canonical(String), // variables that have corresponding definitions in the originating source code; given a unique String name during linearization
    Temp, // temporary variables that pop out due to linearization -- binary expressions, compound assignments, array reads/writes, etc. Also associated with a sequence number
    String, // strings that get pulled into the .data section; associated with a sequence number
    FalloffErrorMessage(String),
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct CfgVariable {
    // pub name: String,
    // pub version: usize,
    pub origin: CfgVarOrigin,
    pub id: usize, // for Canonical variables, this tells us the scope it's in
    pub var_type: CfgVarType,
    pub is_global: bool,
}

// #[derive(Debug, Clone, Hash, PartialEq, Eq)]
// pub struct CfgArray {
//     pub array: CfgVariable, // origin should be Canonical
//                             // Size is irrelevant after we replace len() calls with constants
//                             // pub size: usize, // although this is technically unbounded as long as it's a positive integer?
// }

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
        arr: CfgVariable, // TODO: is this the best type to have here?
        index: CfgValue,
    },
    ArrayWrite {
        arr: CfgVariable,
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
    ArrayDef {
        arr: CfgVariable,
        size: usize,
    },
    ArgumentDef {
        var: CfgVariable,
        arg_index: usize,
    },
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
        // don't need target or source type: already encapsulated within dest and source
        // target_type: CfgVarType, // cannot be Bool
    },
    // length instruction gets replaced with constant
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
    // ArgumentDefs(Vec<CfgVariable>),
    // AllocateArgument(CfgIrAllocateArgument), // does not have trait directly, used for CfgBlockProcessed trait
    ControlDroppedError(String), // TODO: what to do with this in new structure? lowkey might be better to do this in IR conversion
                                 // if exit block without return statement in a non-void method, insert control dropped error?
}

impl CfgInstruction {
    // If a variable is defined (argument, var, array), convert to it; otherwise, throw an error
    pub fn to_defined_var(&self) -> CfgVariable {
        match self {
            CfgInstruction::VariableDef(cfg_variable) => cfg_variable.clone(),
            CfgInstruction::ArrayDef { arr, .. } => arr.clone(),
            CfgInstruction::ArgumentDef { var, .. } => var.clone(),
            _ => panic!("to_defined_var called on an instruction that did not define a variable"),
        }
    }
}

impl CfgBasicBlock {
    pub fn filter_var_defs(
        &self,
    ) -> (
        Vec<CfgVariable>,          // arg defs
        Vec<CfgVariable>,          // var defs
        Vec<(CfgVariable, usize)>, // array defs
    ) {
        let mut args = Vec::<(CfgVariable, usize)>::new();
        let mut var_defs = Vec::<CfgVariable>::new();
        let mut array_defs = Vec::<(CfgVariable, usize)>::new();
        for inst in self.instructions.clone() {
            match inst {
                CfgInstruction::VariableDef(cfg_variable) => var_defs.push(cfg_variable),
                CfgInstruction::ArrayDef { arr, size } => array_defs.push((arr, size)),
                CfgInstruction::ArgumentDef { var, arg_index } => args.push((var, arg_index)),
                _ => continue,
            }
        }

        args.sort_by_key(|(_, idx)| *idx);
        let arg_defs = args.into_iter().map(|(var, _)| var).collect();

        (arg_defs, var_defs, array_defs)
    }

    pub fn block_label(&self, node_index: usize) -> String {
        if let Some(name) = self.method_name.clone() {
            return format!("{}_{}", name, node_index);
        }
        format!("block_{}", node_index)
    }
}

impl CfgLiteral {
    pub fn get_type(&self) -> CfgVarType {
        match self {
            CfgLiteral::Int(_) => CfgVarType::Int,
            CfgLiteral::Long(_) => CfgVarType::Long,
            CfgLiteral::Bool(_) => CfgVarType::Bool,
            CfgLiteral::String(_) => CfgVarType::String,
        }
    }
}

impl CfgValue {
    pub fn get_type(&self) -> CfgVarType {
        match self {
            CfgValue::Variable(cfg_variable) => cfg_variable.var_type.clone(),
            CfgValue::Literal(cfg_literal) => cfg_literal.get_type(),
        }
    }
}
