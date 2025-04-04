use super::registers::Register;

// uses the displacement(base, index, scale) syntax
#[derive(Debug, Clone, PartialEq)]
pub struct MemoryLocation {
    pub offset: MemoryOffset, // Can also be an array address
    pub base: Option<Register>,
    pub index: Option<Register>,
    pub scale: Option<usize>, // 1, 2, 4, or 8
}

#[derive(Debug, Clone, PartialEq)]
pub enum MemoryOffset {
    Constant(usize),
    ArrayBase(String), // array name?
}
