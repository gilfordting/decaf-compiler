use crate::{
    cfg::types::CfgIrLiteral,
    ir::types::{IrValue, IrVarType},
};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Immediate {
    pub size: ImmediateSize,
    pub value: i64,
}

impl Immediate {
    pub fn make_int(value: i32) -> Immediate {
        Immediate {
            size: ImmediateSize::Int,
            value: value as i64,
        }
    }

    pub fn make_long(value: i64) -> Immediate {
        Immediate {
            size: ImmediateSize::Long,
            value,
        }
    }
}

impl CfgIrLiteral {
    // Only valid on Ints and Longs. Assumes that CfgIrLiteral is self-consistent.
    pub fn to_immediate(&self) -> Immediate {
        let value = match self.value {
            IrValue::Int(val) => val as i64,
            IrValue::Long(val) => val,
            IrValue::Bool(val) => {
                if val {
                    1
                } else {
                    0
                }
            }
            _ => panic!(
                "Only int and long literals can be converted to immediates, but got {:#?}",
                self
            ),
        };
        Immediate {
            size: match self.var_type {
                IrVarType::Int => ImmediateSize::Int,
                IrVarType::Long => ImmediateSize::Long,
                IrVarType::Bool => ImmediateSize::Int,
                _ => panic!(
                    "Only int and long literals can be converted to immediates, but got {:#?}",
                    self
                ),
            },
            value,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ImmediateSize {
    Int,
    Long,
}
