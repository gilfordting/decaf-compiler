use crate::cfg::types::*;
use crate::codegen::types::instructions::*;
use crate::codegen::types::locations::*;
use crate::ir::types::IrValue;

use super::types::immediates::Immediate;

impl CfgIrValue {
    // Turns variables into Writables, and Literals into Immediates.
    pub fn to_inst_op_value(&self, table: &AsmLookupTable) -> InstOpValue {
        match self {
            CfgIrValue::Variable(var) => InstOpValue::Writable({
                let str_name = var.name.clone();
                if table.is_string(str_name.clone()) {
                    table.get_string_var_location(str_name)
                } else {
                    table.get_num_var_location(var.name.clone())
                }
            }),
            CfgIrValue::Literal(literal) => InstOpValue::Constant(match literal.value {
                IrValue::Int(val) => Immediate::make_int(val),
                IrValue::Long(val) => Immediate::make_long(val),
                IrValue::Bool(val) => Immediate::make_int(if val { 1 } else { 0 }),
                IrValue::String(_) => unreachable!(),
            }),
        }
    }
}
