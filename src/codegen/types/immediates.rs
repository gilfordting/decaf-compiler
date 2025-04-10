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

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ImmediateSize {
    Int,
    Long,
}
