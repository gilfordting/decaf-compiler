use crate::cfg_v2::types::CfgLiteral;
use crate::cfg_v2::types::CfgValue;
use crate::codegen::types::instructions::*;
use crate::codegen::types::locations::*;

use super::types::immediates::Immediate;

impl CfgValue {
    // Turns variables into Writables, and Literals into Immediates.
    pub fn to_inst_op_value(&self, table: &AsmLookupTable) -> InstOpValue {
        match self {
            CfgValue::Variable(var) => InstOpValue::Writable({
                if table.is_string(var.clone()) {
                    table.get_string_var_location(var.clone())
                } else {
                    table.get_num_var_location(var.clone())
                }
            }),
            CfgValue::Literal(literal) => InstOpValue::Constant(match literal {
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
