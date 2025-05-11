use crate::cfg_v2::types::CfgLiteral;

use super::instructions::InstOpValue;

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

    pub fn to_inst_op_value(&self) -> InstOpValue {
        InstOpValue::Constant(*self)
    }
}

impl CfgLiteral {
    // Only valid on Ints and Longs. Assumes that CfgIrLiteral is self-consistent.
    pub fn to_immediate(&self) -> Immediate {
        let (value, size) = match self {
            CfgLiteral::Int(val) => (*val as i64, ImmediateSize::Int),
            CfgLiteral::Long(val) => (*val, ImmediateSize::Long),
            CfgLiteral::Bool(val) => (if *val { 1 } else { 0 }, ImmediateSize::Int),
            _ => panic!(
                "Only int and long literals can be converted to immediates, but got {:#?}",
                self
            ),
        };
        Immediate { size, value }
    }

    pub fn to_value(&self) -> InstOpValue {
        InstOpValue::Constant(self.to_immediate())
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ImmediateSize {
    Int,
    Long,
}
