use crate::regalloc::registers::SCRATCH_REGS;

use super::locations::Location;

// Static array of argument registers in the order they are used for function arguments
pub static ARGUMENT_REGISTERS: [RegisterId; 6] = [
    RegisterId::Rdi, // First argument, index for memory addressing
    RegisterId::Rsi, // Second argument
    RegisterId::Rdx, // Third argument
    RegisterId::Rcx, // Fourth argument
    RegisterId::R8,  // Fifth argument
    RegisterId::R9,  // Sixth argument
];

pub static CALLEE_SAVED_REGISTERS: [RegisterId; 5] = [
    RegisterId::Rbx, // base pointer for memory addressing
    // RegisterId::Rsp, // stack pointer; already saved and restored as part of function pre-call ritual
    // RegisterId::Rbp, // base pointer for stack frame
    RegisterId::R12, // general purpose
    RegisterId::R13, // general purpose
    RegisterId::R14, // general purpose
    RegisterId::R15, // general purpose
];

pub static CALLER_SAVED_REGISTERS: [RegisterId; 9] = [
    RegisterId::Rax, // accumulator
    RegisterId::Rdi, // destination index
    RegisterId::Rsi, // source index
    RegisterId::Rdx, // data
    RegisterId::Rcx, // counter
    RegisterId::R8,  // general purpose
    RegisterId::R9,  // general purpose
    RegisterId::R10, // general purpose
    RegisterId::R11, // general purpose
];

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum RegisterId {
    Rax, // accumulator: arith ops; func return value; caller-saved
    Rcx, // counter: loop counters and shifts; func arg 4; caller-saved
    Rdx, // data: i/o and extended precision; func arg 3; caller-saved
    Rbx, // base pointer for memory addressing; callee-saved
    Rsi, // func arg 2; caller-saved
    Rdi, // destination index: string and memory ops; func arg 1; caller-saved
    Rsp, // stack pointer, top of stack; caller-saved
    Rbp, // base pointer, for stack frame base addressing; callee-saved
    R8,  // func arg 5; caller-saved
    R9,  // func arg 6; caller-saved
    R10, // caller-saved
    R11, // caller-saved
    R12, // callee-saved
    R13, // callee-saved
    R14, // callee-saved
    R15, // callee-saved

    Rip, // instruction pointer register
}

impl RegisterId {
    pub fn is_caller_saved(&self) -> bool {
        CALLER_SAVED_REGISTERS.contains(self)
    }

    pub fn is_callee_saved(&self) -> bool {
        CALLEE_SAVED_REGISTERS.contains(self)
    }

    pub fn arg_index(&self) -> Option<usize> {
        for (i, id) in ARGUMENT_REGISTERS.iter().enumerate() {
            if self == id {
                return Some(i);
            }
        }
        None
    }
}

// caller-saved:
//  - when you call a function, put these on stack, as they might not be retained
//  - when you respond to a function call, you're free to overwrite these

// callee-saved:
//  - when you call a function, guaranteed to have these restored afterwards
//  - when you respond to a function call, you must restore these to previous state by the end

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RegisterSize {
    Byte,       // 8-bit  (e.g. al, bl)
    Word,       // 16-bit (e.g. ax, bx)
    DoubleWord, // 32-bit (e.g. eax, ebx)
    QuadWord,   // 64-bit (e.g. rax, rbx)
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Register {
    pub id: RegisterId,
    pub size: RegisterSize,
}

impl Register {
    pub fn make(id: RegisterId) -> Self {
        Register {
            id,
            size: RegisterSize::QuadWord, // adjust
        }
    }

    pub fn arg_index(&self) -> Option<usize> {
        self.id.arg_index()
    }

    pub fn make_scratch_1() -> Self {
        Register::make(SCRATCH_REGS[0])
    }

    pub fn make_scratch_2() -> Self {
        Register::make(SCRATCH_REGS[1])
    }

    pub fn make_scratch_3() -> Self {
        Register::make(SCRATCH_REGS[2])
    }

    pub fn make_rax() -> Self {
        Register::make(RegisterId::Rax)
    }

    pub fn make_rdx() -> Self {
        Register::make(RegisterId::Rdx)
    }

    pub fn make_eax() -> Self {
        Register {
            id: RegisterId::Rax,
            size: RegisterSize::DoubleWord,
        }
    }

    pub fn make_rbx() -> Self {
        Register::make(RegisterId::Rbx)
    }

    pub fn make_rcx() -> Self {
        Register::make(RegisterId::Rcx)
    }

    pub fn make_rdi() -> Self {
        Register::make(RegisterId::Rdi)
    }

    pub fn make_rsp() -> Self {
        Register::make(RegisterId::Rsp)
    }

    pub fn make_rbp() -> Self {
        Register::make(RegisterId::Rbp)
    }

    pub fn make_rip() -> Self {
        Register::make(RegisterId::Rip)
    }

    pub fn make_arg_reg(arg_num: usize) -> Self {
        assert!(arg_num < ARGUMENT_REGISTERS.len());
        Register::make(ARGUMENT_REGISTERS[arg_num])
    }

    pub fn is_callee_saved(&self) -> bool {
        self.id.is_callee_saved()
    }

    pub fn is_caller_saved(&self) -> bool {
        self.id.is_caller_saved()
    }

    pub fn make_quad(id: RegisterId) -> Register {
        Register {
            id,
            size: RegisterSize::QuadWord,
        }
    }

    pub fn to_location(&self) -> Location {
        Location::Register(*self)
    }
}
