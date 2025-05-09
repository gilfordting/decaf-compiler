use crate::cfg_v2::types::CfgLiteral;
use crate::codegen::types::instructions::*;
use crate::codegen::types::locations::*;
use crate::regalloc::types::SsaRegValue;
use crate::regalloc::types::SsaRegVariable;

use super::types::immediates::Immediate;

impl SsaRegVariable {
    pub fn to_num_var_location(&self, table: &StackManager) -> Location {
        if let Some(id) = self.dest_reg {
            return Location::make_register(id);
        }
        table.get_num_var_location(self.ssa_var.clone())
    }
}

impl SsaRegValue {
    // Turns variables into Writables, and Literals into Immediates.
    pub fn to_inst_op_value(&self, table: &StackManager) -> InstOpValue {
        match self {
            SsaRegValue::Variable(var) => {
                if let Some(id) = var.dest_reg {
                    return InstOpValue::make_register(id);
                }
                let var = var.ssa_var.clone();
                InstOpValue::Writable({
                    if table.is_string(var.clone()) {
                        table.get_string_var_location(var.clone())
                    } else {
                        table.get_num_var_location(var.clone())
                    }
                })
            }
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
