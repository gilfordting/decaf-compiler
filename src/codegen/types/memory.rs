use crate::ssa::types::SsaVariable;

use super::{instructions::InstOpValue, locations::Location, registers::Register};

// uses the displacement(base, index, scale) syntax
#[derive(Debug, Clone, PartialEq)]
pub struct MemoryLocation {
    pub offset: MemoryOffset, // Can also be an array address. If 0, gets omitted.
    pub base: Option<Register>,
    pub index: Option<Register>,
    pub scale: Option<usize>, // 1, 2, 4, or 8
    pub is_string: bool,
}

impl MemoryLocation {
    // strings, global vars, array base addresses
    pub fn make_global(name: SsaVariable, is_string: bool) -> MemoryLocation {
        MemoryLocation {
            offset: MemoryOffset::make_global_label(name),
            base: None,
            index: None,
            scale: None,
            is_string,
        }
    }

    // Assumes that the index is stored in scratch2
    pub fn make_const_array_indexed(arr: SsaVariable) -> MemoryLocation {
        MemoryLocation {
            offset: MemoryOffset::make_global_label(arr),
            base: None,
            index: Some(Register::make_scratch_2()),
            scale: Some(8), // TODO: fix once not all 8 bytes
            is_string: false,
        }
    }

    // Assumes that the index is stored in scratch2, and the base address is stored in scratch1
    pub fn make_local_array_indexed() -> MemoryLocation {
        MemoryLocation {
            offset: MemoryOffset::make_none(), // TODO: adjust?
            base: Some(Register::make_scratch_1()),
            index: Some(Register::make_scratch_2()),
            scale: Some(8), // TODO: fix once not all 8 bytes
            is_string: false,
        }
    }

    // offset(%rsp)
    pub fn make_offset_stack(offset: i32, is_string: bool) -> MemoryLocation {
        MemoryLocation {
            offset: MemoryOffset::Constant(offset),
            base: Some(Register::make_rsp()),
            index: None,
            scale: None,
            is_string,
        }
    }

    pub fn make_offset_stack_base(offset: i32, is_string: bool) -> MemoryLocation {
        MemoryLocation {
            offset: MemoryOffset::Constant(offset),
            base: Some(Register::make_rbp()),
            index: None,
            scale: None,
            is_string,
        }
    }

    pub fn make_string(var: SsaVariable) -> MemoryLocation {
        MemoryLocation {
            offset: MemoryOffset::make_global_label(var),
            base: Some(Register::make_rip()),
            index: None,
            scale: None,
            is_string: true,
        }
    }

    pub fn to_location(&self) -> Location {
        Location::Memory(self.clone())
    }

    pub fn to_inst_op_value(&self) -> InstOpValue {
        InstOpValue::Writable(self.to_location())
    }

    pub fn shift_stack_var(&self, offset: i32) -> MemoryLocation {
        assert!(self.index.is_none());
        assert!(self.scale.is_none());
        MemoryLocation {
            offset: self.offset.shift(offset),
            base: Some(Register::make_rsp()),
            index: None,
            scale: None,
            is_string: self.is_string,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MemoryOffset {
    Constant(i32),            // like -4(%rsp)
    GlobalLabel(SsaVariable), // global arrays, strings, constants
}

impl MemoryOffset {
    pub fn make_constant(val: i32) -> MemoryOffset {
        MemoryOffset::Constant(val)
    }

    pub fn make_global_label(var: SsaVariable) -> MemoryOffset {
        MemoryOffset::GlobalLabel(var)
    }

    pub fn make_none() -> MemoryOffset {
        MemoryOffset::Constant(0)
    }

    pub fn shift(&self, offset: i32) -> MemoryOffset {
        match self {
            MemoryOffset::Constant(val) => MemoryOffset::Constant(val + offset),
            MemoryOffset::GlobalLabel(_) => panic!("tried to shift a global label"),
        }
    }
}
