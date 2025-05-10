use crate::cfg_v2::types::CfgLiteral;
use crate::codegen::types::instructions::*;
use crate::codegen::types::locations::*;
use crate::regalloc::types::SsaRegValue;
use crate::regalloc::types::SsaRegVariable;

use super::types::immediates::Immediate;

impl SsaRegVariable {
    pub fn to_num_var_location(&self, table: &StackManager) -> Location {
        // If this has a register, but exists in the table, we assume that there's some clobbering and we need to read from the stack instead.
        let var = self.ssa_var.clone();
        if table.has_var_binding(var.clone()) {
            if table.is_string(var.clone()) {
                return table.get_string_var_location(var.clone());
            }
            return table.get_num_var_location(var.clone());
        }
        if let Some(id) = self.dest_reg {
            return Location::make_register(id);
        }
        panic!("Variable {} was not assigned a register, but reached a program point where it was not saved to the stack", var);

        // table.get_num_var_location(self.ssa_var.clone())
    }
}

impl SsaRegValue {
    // Turns variables into Writables, and Literals into Immediates.
    // If this value has a register but
    pub fn to_inst_op_value(&self, table: &StackManager) -> InstOpValue {
        match self {
            SsaRegValue::Variable(var) => InstOpValue::Writable(var.to_num_var_location(table)),
            SsaRegValue::Literal(literal) => InstOpValue::Constant(match literal {
                CfgLiteral::Int(val) => Immediate::make_int(*val),
                CfgLiteral::Long(val) => Immediate::make_long(*val),
                CfgLiteral::Bool(val) => Immediate::make_int(if *val { 1 } else { 0 }),
                CfgLiteral::String(_) => {
                    panic!("String literals should not be part of any operation present in the CFG")
                }
            }),
        }
    }
}
