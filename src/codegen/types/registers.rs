#[derive(Debug, Clone, Copy, PartialEq)]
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
}

impl RegisterId {
    pub fn is_caller_saved(&self) -> bool {
        matches!(
            self,
            RegisterId::Rax
                | RegisterId::Rcx
                | RegisterId::Rdx
                | RegisterId::Rsi
                | RegisterId::Rdi
                | RegisterId::Rsp
                | RegisterId::R8
                | RegisterId::R9
                | RegisterId::R10
                | RegisterId::R11
        )
    }

    pub fn is_callee_saved(&self) -> bool {
        !self.is_caller_saved()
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
            size: RegisterSize::QuadWord,
        }
    }
}
