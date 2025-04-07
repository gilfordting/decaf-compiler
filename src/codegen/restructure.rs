use crate::cfg::types::*;
use crate::codegen::types::instructions::*;
use crate::codegen::types::locations::*;
use crate::ir::types::IrValue;

use super::types::immediates::Immediate;

impl CfgIrValue {
    // Turns variables into Writables, and Literals into Immediates.
    pub fn to_inst_op_value(&self, table: &AsmLookupTable) -> InstOpValue {
        match self {
            CfgIrValue::Variable(var) => {
                InstOpValue::Writable(table.get_var_location(var.name.clone()))
            }
            CfgIrValue::Literal(literal) => InstOpValue::Constant(Immediate {
                value: match literal.value {
                    IrValue::Int(val) => val,
                    IrValue::Long(val) => val as i32, // TODO: need to fix, handle long immediates
                    IrValue::Bool(val) => {
                        if val {
                            1
                        } else {
                            0
                        }
                    }
                    // String literals should not be any CfgIrValue. Instead, they are replaced by variable names that point to the right thing.
                    IrValue::String(_) => {
                        unreachable!()
                    }
                },
            }),
        }
    }
}
