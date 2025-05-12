use crate::cfg_v2::types::*;
use crate::ir::types::IrComparisonOp;
use petgraph::graph::DiGraph;
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct SsaProgram {
    pub graph: DiGraph<SsaBasicBlock, CfgEdgeType>,
    pub main_entry: usize,    // NodeIndex for `main` entry block
    pub globals_entry: usize, // NodeIndex for global variable definitions block, linked to main entrypoint
    pub method_entries: HashMap<String, usize>, // mapping method name to entry block's NodeIndex, for non-main methods
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct SsaBasicBlock {
    pub method_name: Option<String>,
    pub is_method_entry_block: bool,
    pub instructions: Vec<SsaInstruction>,
    pub conditional: Option<(SsaVariable, Option<IrComparisonOp>)>,
    pub loop_depth: usize,
    pub loop_header: usize,
}

// This type can represent many things, depending on CfgVarOrigin's variant.
// - String: a string from the .data section, which is identified with a *label*, format_str_x.
// - FalloffErrorMessage: a string from the .data section, which has a unique label, {method_name}_control_drop_fmt_str
// - Temp: fine to do register allocation on.
// - Canonical: fine to do register allocation on, ONLY IF not global and not an array. (The latter is handled when converting to ArrayRead and ArrayWrite instructions.)

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub struct SsaVariable {
    pub origin: CfgVarOrigin,
    pub id: usize,              // Original id from CFG, representing scope/context
    pub sequence_number: usize, // New sequence number for SSA form
    pub var_type: CfgVarType,
    pub is_global: bool,
}

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum SsaValue {
    Variable(SsaVariable),
    Literal(CfgLiteral),
}

// Reuse CfgLiteral directly since it doesn't need SSA-specific changes
pub use crate::cfg_v2::types::CfgLiteral;

#[derive(Debug, Clone, Hash, PartialEq, Eq)]
pub enum SsaInstruction {
    // --- variables.rs ---
    // Assemble
    Assign {
        dest: SsaVariable,
        source: SsaValue,
    },
    ArrayRead {
        dest: SsaVariable,
        arr: SsaVariable,
        index: SsaValue,
    },
    ArrayWrite {
        arr: SsaVariable,
        index: SsaValue,
        value: SsaValue,
    },
    // AssembleGlobal
    StringAssign {
        dest: SsaVariable,
        value: String,
    },
    VariableDef(SsaVariable),
    ArrayDef {
        arr: SsaVariable,
        size: usize,
    },
    ArgumentDef {
        var: SsaVariable,
        arg_index: usize,
    },
    // --- operations.rs ---
    BinaryOp {
        dest: SsaVariable,
        op: IrBinaryOperator,
        left: SsaValue,
        right: SsaValue,
    },
    Cast {
        dest: SsaVariable,
        source: SsaValue,
    },
    // --- functions.rs ---
    MethodCall {
        dest: Option<SsaVariable>,
        method_name: String,
        args: Vec<SsaValue>,
    },
    Return(Option<SsaValue>),
    // --- SSA form ---
    Phi {
        dest: SsaVariable,
        sources: Vec<(usize, SsaVariable)>, // Changed from HashMap to Vec of tuples
    },
    ControlDroppedError(String),
}

// Reuse IrBinaryOperator directly since it doesn't need SSA-specific changes
pub use crate::ir::types::IrBinaryOperator;

impl SsaInstruction {
    pub fn to_defined_var(&self) -> SsaVariable {
        match self {
            SsaInstruction::VariableDef(ssa_variable) => ssa_variable.clone(),
            SsaInstruction::ArrayDef { arr, .. } => arr.clone(),
            SsaInstruction::ArgumentDef { var, .. } => var.clone(),
            _ => panic!("to_defined_var called on an instruction that did not define a variable"),
        }
    }
}

impl SsaBasicBlock {
    pub fn filter_var_defs(
        &self,
    ) -> (
        Vec<SsaVariable>,          // arg defs
        Vec<SsaVariable>,          // var defs
        Vec<(SsaVariable, usize)>, // array defs
    ) {
        let mut args = Vec::<(SsaVariable, usize)>::new();
        let mut var_defs = Vec::<SsaVariable>::new();
        let mut array_defs = Vec::<(SsaVariable, usize)>::new();
        for inst in self.instructions.clone() {
            match inst {
                SsaInstruction::VariableDef(ssa_variable) => var_defs.push(ssa_variable),
                SsaInstruction::ArrayDef { arr, size } => array_defs.push((arr, size)),
                SsaInstruction::ArgumentDef { var, arg_index } => args.push((var, arg_index)),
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

impl SsaValue {
    pub fn get_type(&self) -> CfgVarType {
        match self {
            SsaValue::Variable(ssa_variable) => ssa_variable.var_type.clone(),
            SsaValue::Literal(cfg_literal) => cfg_literal.get_type(),
        }
    }
}
