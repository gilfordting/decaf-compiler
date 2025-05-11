// New types are needed, because we need to insert spill instructions and tag variables with their destination register.

use std::collections::HashMap;

use petgraph::graph::DiGraph;

use crate::{
    cfg_v2::types::CfgEdgeType,
    codegen::types::registers::RegisterId,
    ir::types::{IrBinaryOperator, IrComparisonOp},
    ssa::types::{CfgLiteral, SsaVariable},
};

#[derive(Debug, Clone)]
pub struct SsaRegProgram {
    pub graph: DiGraph<SsaRegBasicBlock, CfgEdgeType>,
    pub main_entry: usize,
    pub globals_entry: usize,
    pub method_entries: HashMap<String, usize>,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct SsaRegBasicBlock {
    pub method_name: Option<String>,
    pub is_method_entry_block: bool,
    pub instructions: Vec<SsaRegInstruction>,
    pub conditional: Option<(SsaRegVariable, Option<IrComparisonOp>)>,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct SsaRegVariable {
    pub ssa_var: SsaVariable,
    pub dest_reg: Option<RegisterId>, // if None, that means it's assigned to a memory location
}

// When is `dest_reg` None? For the following cases:
// - The variable is a String/FalloffErrorMessage, and USED in a method call. (It should never be assigned to.)
// - Global variables. These can be read or written.
// Array variables *do not need to be handled separately*. This is embedded within the SsaRegInstruction type, in the ArrayRead and ArrayWrite variants.
#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum SsaRegValue {
    Variable(SsaRegVariable),
    Literal(CfgLiteral),
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum SsaRegInstruction {
    // New instructions for register allocation.
    // TODO: these instructions *must* have dest_reg as Some.
    Spill(SsaRegVariable),
    Reload(SsaRegVariable),
    // The rest of the instructions directly follow from the old ones.
    Assign {
        dest: SsaRegVariable,
        source: SsaRegValue,
    },
    ArrayRead {
        dest: SsaRegVariable,
        arr: SsaVariable, // Should never be tagged with a register
        index: SsaRegValue,
    },
    ArrayWrite {
        arr: SsaVariable, // Should never be tagged with a register
        index: SsaRegValue,
        value: SsaRegValue,
    },
    // These only show up in the global block. Thus, they should not be tagged with registers.
    StringAssign {
        dest: SsaVariable,
        value: String,
    },
    // Can be either. When we get here in codegen, we'll allocate stack space if it's not assigned a register and is not global; we'll no-op it if it has a register.
    VariableDef(SsaRegVariable),
    // Arrays shouldn't go into registers.
    ArrayDef {
        arr: SsaVariable,
        size: usize,
    },
    // Argument definitions should count as defs from the standpoint of SSA.
    // So they need to be tagged with a register as well.
    // Also, this automatically handles arguments that are *not* stored in registers.
    // Big question: how do we move from the argument registers to the assigned registers?
    // TODO:
    // - either we can adjust the color -> register mapping after graph coloring
    // - or we can use a temp variable?
    // - unclear how this would work
    // - maybe with the first option, we enforce that if arg_index < 6, it has to be tagged with the corresponding register
    // and then in codegen argument defs get turned into no-ops if arg_index < 6?
    // but a given color is *not guaranteed* to be the same position in the argument list across function calls,
    // and this would impose more constraints on graph coloring that we don't want.
    ArgumentDef {
        var: SsaRegVariable,
        arg_index: usize,
    },
    // --- operations.rs ---
    BinaryOp {
        dest: SsaRegVariable,
        op: IrBinaryOperator,
        left: SsaRegValue,
        right: SsaRegValue,
    },
    Cast {
        dest: SsaRegVariable,
        source: SsaRegValue,
    },
    // --- functions.rs ---
    MethodCall {
        dest: Option<SsaRegVariable>,
        method_name: String,
        args: Vec<SsaRegValue>,
    },
    Return(Option<SsaRegValue>),
    // We convert to this form after doing de-SSA, so we should not have any phi instructions.
    ControlDroppedError(String),
}

impl SsaRegBasicBlock {
    pub fn filter_var_defs(
        &self,
    ) -> (
        Vec<SsaRegVariable>,       // arg defs
        Vec<SsaRegVariable>,       // var defs
        Vec<(SsaVariable, usize)>, // array defs
    ) {
        let mut args = Vec::new();
        let mut var_defs = Vec::new();
        let mut array_defs = Vec::new();
        for inst in self.instructions.clone() {
            match inst {
                SsaRegInstruction::VariableDef(ssa_variable) => var_defs.push(ssa_variable),
                SsaRegInstruction::ArrayDef { arr, size } => array_defs.push((arr, size)),
                SsaRegInstruction::ArgumentDef { var, arg_index } => args.push((var, arg_index)),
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
