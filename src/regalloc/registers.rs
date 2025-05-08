use crate::codegen::types::registers::RegisterId;

// Defines which registers are available for register allocation.
// We reserve 1-2 scratch registers that are always available.
// Don't use rsp or rbp: these are important.
// Also don't use rax or rcx: these are clobbered by idiv.
// And don't use rip -- that's the instruction pointer register.
// Everything else is fair game. We'll just save the register with `pop` and `push` if we need to do any of the following:
// - use idiv
// - comparisons
// - callee, caller-saved registers
// - function calls

pub static SCRATCH_REGS: [RegisterId; 2] = [RegisterId::R8, RegisterId::R9];

pub static REGALLOC_REGS: [RegisterId; 12] = [
    RegisterId::Rax,
    RegisterId::Rcx,
    RegisterId::Rdx,
    RegisterId::Rbx,
    RegisterId::Rsi,
    RegisterId::Rdi,
    RegisterId::R10,
    RegisterId::R11,
    RegisterId::R12,
    RegisterId::R13,
    RegisterId::R14,
    RegisterId::R15,
];
