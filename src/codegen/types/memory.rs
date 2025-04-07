use super::{labels::Label, registers::Register};

// uses the displacement(base, index, scale) syntax
#[derive(Debug, Clone, PartialEq)]
pub struct MemoryLocation {
    pub offset: MemoryOffset, // Can also be an array address. If 0, gets omitted.
    pub base: Option<Register>,
    pub index: Option<Register>,
    pub scale: Option<usize>, // 1, 2, 4, or 8
}

impl MemoryLocation {
    // strings, global vars, array base addresses
    pub fn make_global(name: String) -> MemoryLocation {
        MemoryLocation {
            offset: MemoryOffset::make_global_label(name),
            base: None,
            index: None,
            scale: None,
        }
    }

    // Assumes that the index is stored in %rdi
    pub fn make_const_array_indexed(arr_name: String) -> MemoryLocation {
        MemoryLocation {
            offset: MemoryOffset::make_global_label(arr_name),
            base: None,
            index: Some(Register::make_rdi()),
            scale: Some(8), // TODO: fix once not all 8 bytes
        }
    }

    // Assumes that the index is stored in %rdi, and the base address is stored in %rbx
    pub fn make_local_array_indexed(offset: i32) -> MemoryLocation {
        MemoryLocation {
            offset: MemoryOffset::Constant(offset), // TODO: adjust?
            base: Some(Register::make_rbx()),
            index: Some(Register::make_rdi()),
            scale: Some(8), // TODO: fix once not all 8 bytes
        }
    }

    // offset(%rsp)
    pub fn make_offset_stack(offset: i32) -> MemoryLocation {
        MemoryLocation {
            offset: MemoryOffset::Constant(offset),
            base: Some(Register::make_rsp()),
            index: None,
            scale: None,
        }
    }

    pub fn make_string(name: String) -> MemoryLocation {
        MemoryLocation {
            offset: MemoryOffset::GlobalLabel(Label { name }),
            base: Some(Register::make_rip()),
            index: None,
            scale: None,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum MemoryOffset {
    Constant(i32),      // like -4(%rsp)
    GlobalLabel(Label), // global arrays, strings, constants
}

impl MemoryOffset {
    pub fn make_constant(val: i32) -> MemoryOffset {
        MemoryOffset::Constant(val)
    }

    pub fn make_global_label(label_str: String) -> MemoryOffset {
        MemoryOffset::GlobalLabel(Label { name: label_str })
    }
}
