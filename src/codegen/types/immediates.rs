use crate::cfg_v2::types::CfgLiteral;

use super::instructions::InstOpValue;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Immediate {
    pub size: ImmediateSize,
    pub value: i64,
    pub unsigned_value: Option<u64>, // For long values that need to be unsigned
}

impl Immediate {
    pub fn make_int(value: i32) -> Immediate {
        Immediate {
            size: ImmediateSize::Int,
            value: value as i64,
            unsigned_value: None,
        }
    }

    pub fn make_long(value: u64) -> Immediate {
        Immediate {
            size: ImmediateSize::Long,
            value: 0, // Not used for long values
            unsigned_value: Some(value),
        }
    }
}

impl CfgLiteral {
    // Only valid on Ints and Longs. Assumes that CfgIrLiteral is self-consistent.
    pub fn to_immediate(&self) -> Immediate {
        let (value, size, unsigned_value) = match self {
            CfgLiteral::Int(val) => (*val as i64, ImmediateSize::Int, None),
            CfgLiteral::Long(val) => (0, ImmediateSize::Long, Some(*val as u64)),
            CfgLiteral::Bool(val) => (if *val { 1 } else { 0 }, ImmediateSize::Int, None),
            _ => panic!(
                "Only int and long literals can be converted to immediates, but got {:#?}",
                self
            ),
        };
        Immediate { size, value, unsigned_value }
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
