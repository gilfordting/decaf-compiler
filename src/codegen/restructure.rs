use crate::cfg_v2::types::CfgLiteral;
use crate::codegen::types::instructions::*;
use crate::codegen::types::locations::*;
use crate::regalloc::types::SsaRegBasicBlock;
use crate::regalloc::types::SsaRegInstruction;
use crate::regalloc::types::SsaRegValue;
use crate::regalloc::types::SsaRegVariable;
use crate::ssa::types::SsaVariable;

use super::types::immediates::Immediate;

// Turn SsaRegVariable types into codegen types.

impl SsaRegVariable {
    // Returns the Location, and whether it is a numerical value (true) or a string (false).
    pub fn to_location(&self, table: &StackManager) -> (Location, bool) {
        // If this has a register, but exists in the table, we assume that there's some clobbering and we need to read from the stack instead.
        let var = self.ssa_var.clone();
        if table.has_var_binding(var.clone()) {
            if var.is_string(table) {
                return (table.get_string_var_location(var.clone()), false);
            }
            return (table.get_num_var_location(var.clone()), true);
        }
        if let Some(id) = self.dest_reg {
            return (Location::make_register(id), true);
        }
        panic!("Variable {} was not assigned a register, but reached a program point where it was not saved to the stack", var);
    }

    pub fn to_inst_op_value(&self, table: StackManager) -> InstOpValue {
        if let Some(id) = self.dest_reg {
            return InstOpValue::make_register(id);
        }
        let (location, is_numeric) = self.to_location(&table);
        location.to_inst_op_value()
    }

    // pub fn is_global(&self, table: &StackManager) -> bool {
    //     assert!(self.ssa_var.is_global);
    //     self.ssa_var.is_global(table)
    // }

    // pub fn is_string(&self, table: &StackManager) -> bool {
    //     self.ssa_var.is_string(table)
    // }
}

impl SsaRegValue {
    // Turns variables into Writables, and Literals into Immediates.
    // If this value has a register but
    pub fn to_inst_op_value(&self, table: StackManager) -> InstOpValue {
        match self {
            SsaRegValue::Variable(var) => var.to_inst_op_value(table),
            SsaRegValue::Literal(literal) => InstOpValue::Constant(match literal {
                CfgLiteral::Int(val) => Immediate::make_int(*val),
                CfgLiteral::Long(val) => Immediate::make_long(*val as u64),
                CfgLiteral::Bool(val) => Immediate::make_int(if *val { 1 } else { 0 }),
                CfgLiteral::String(_) => {
                    panic!("String literals should not be part of any operation present in the CFG")
                }
            }),
        }
    }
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
