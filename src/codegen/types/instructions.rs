use crate::codegen::types::registers::ARGUMENT_REGISTERS;
use crate::ir::types::IrComparisonOp;
use crate::regalloc::registers::SCRATCH_REGS;
use crate::ssa::types::SsaVariable;

use super::immediates::{Immediate, ImmediateSize};
use super::labels::Label;
use super::locations::{Location, StackManager};
use super::registers::{Register, RegisterId};

// Operand sizes affect instruction suffixes.
#[derive(Debug, Clone, PartialEq)]
pub enum InstOpSize {
    Byte,
    Word,
    DoubleWord,
    QuadWord,
}

// In x86, source can be a register, memory location, or immediate.
// dest can be register or memory location, but not an immediate.
// We also can't have both source and dest be memory locations, except for some special instructions like movsb.
// make_mov factory will implicitly pass things through registers if needed
#[derive(Debug, Clone, PartialEq)]
pub enum InstOpValue {
    Writable(Location),
    Constant(Immediate),
}

impl InstOpValue {
    pub fn make_location(location: Location) -> InstOpValue {
        InstOpValue::Writable(location)
    }

    pub fn make_int_immediate(value: i32) -> InstOpValue {
        InstOpValue::Constant(Immediate::make_int(value))
    }

    pub fn make_long_immediate(value: i64) -> InstOpValue {
        InstOpValue::Constant(Immediate::make_long(value))
    }

    pub fn make_register(id: RegisterId) -> InstOpValue {
        InstOpValue::Writable(Location::make_register(id))
    }

    pub fn make_arg_register(arg_num: usize) -> InstOpValue {
        if arg_num == usize::MAX {
            return Self::make_scratch1();
        }
        assert!(arg_num < ARGUMENT_REGISTERS.len());
        Self::make_register(ARGUMENT_REGISTERS[arg_num])
    }

    pub fn make_scratch1() -> InstOpValue {
        InstOpValue::Writable(Location::make_scratch1())
    }

    pub fn make_scratch2() -> InstOpValue {
        InstOpValue::Writable(Location::make_scratch2())
    }

    pub fn make_scratch3() -> InstOpValue {
        InstOpValue::Writable(Location::make_scratch3())
    }

    pub fn make_rdi() -> InstOpValue {
        InstOpValue::Writable(Location::make_rdi())
    }

    pub fn make_rax() -> InstOpValue {
        InstOpValue::Writable(Location::make_rax())
    }

    pub fn make_rdx() -> InstOpValue {
        InstOpValue::Writable(Location::make_rdx())
    }

    pub fn make_eax() -> InstOpValue {
        InstOpValue::Writable(Location::make_eax())
    }

    pub fn make_rcx() -> InstOpValue {
        InstOpValue::Writable(Location::make_rcx())
    }

    pub fn make_rsp() -> InstOpValue {
        InstOpValue::Writable(Location::make_rsp())
    }

    // global constants
    pub fn make_global_constant(var: SsaVariable, is_string: bool) -> InstOpValue {
        InstOpValue::Writable(Location::make_global_constant(var, is_string))
    }

    pub fn make_stack_variable(offset: i32, is_string: bool) -> InstOpValue {
        InstOpValue::Writable(Location::make_stack_variable(offset, is_string))
    }

    pub fn make_stack_base_variable(offset: i32, is_string: bool) -> InstOpValue {
        InstOpValue::Writable(Location::make_stack_base_variable(offset, is_string))
    }

    pub fn make_const_array_pos(arr: SsaVariable) -> InstOpValue {
        InstOpValue::Writable(Location::make_const_array_pos(arr))
    }

    // base in scratch1, index in scratch2
    pub fn make_local_array_pos() -> InstOpValue {
        InstOpValue::Writable(Location::make_local_array_pos())
    }

    // `name` is variable name referring to string literal in SSA
    pub fn make_string(var: SsaVariable) -> InstOpValue {
        InstOpValue::Writable(Location::make_string(var))
    }

    pub fn is_string(&self) -> bool {
        match self {
            InstOpValue::Writable(location) => location.is_string(),
            InstOpValue::Constant(_) => false,
        }
    }
}

// TODO: validation that the suffix given matches the operands in the instruction
// TODO: optional suffix
#[derive(Debug, Clone, PartialEq)]
pub enum Instruction {
    DataMovement {
        // TODO: two suffixes?
        suffix: InstOpSize,
        inst: DataMoveInst,
    }, // data movement: mov, push, pop, etc.
    MoveLongImmediate {
        immediate_val: i64,
        dest: RegisterId,
    }, // movabs instruction; destination must be quad register
    ArithOp {
        suffix: InstOpSize,
        inst: ArithOpInst,
    }, // arithmetic operations: neg, sub, xor, shr, mulq, divq, etc.
    CompareTest {
        // [inst] S2, S1
        op: ComparisonOp,
        source_2: InstOpValue,
        source_1: InstOpValue,
    },
    Jump(JumpTarget),
    Conditional(CondInst), // accessing condition codes, as set by comparison/test instructions: setne, jmp, cmovs, etc.
    ProcCall(ProcCallInst), // procedure calls: call, leave, ret, etc.
    Directive(DirectiveInst), // directives: string allocation, array allocation, etc
    Comment(String),       // inline comments
    Label(String),         // for nested label stuff; conditionals use this
    Syscall,
}

impl Instruction {
    pub fn make_mov(source: InstOpValue, dest: Location) -> Instruction {
        Instruction::DataMovement {
            suffix: InstOpSize::QuadWord,
            inst: DataMoveInst::Move { source, dest },
        }
    }

    // Uses scratch1 as an intermediary.
    pub fn make_mov_long(source: InstOpValue, dest: Location) -> Vec<Instruction> {
        if let InstOpValue::Constant(Immediate {
            size: ImmediateSize::Long,
            value,
        }) = source
        {
            return vec![
                Instruction::MoveLongImmediate {
                    immediate_val: value,
                    dest: SCRATCH_REGS[0],
                },
                Instruction::make_mov(InstOpValue::make_scratch1(), dest),
            ];
        }

        panic!("movabs instruction requires long immediate");
    }

    pub fn make_cmov(code: CondCodeReq, source: InstOpValue, dest: Location) -> Instruction {
        Instruction::Conditional(CondInst::Move {
            req: code,
            source,
            dest,
        })
    }

    pub fn make_cmov_equal(source: InstOpValue, dest: Location) -> Instruction {
        Instruction::make_cmov(CondCodeReq::Equal, source, dest)
    }

    pub fn make_cmov_not_equal(source: InstOpValue, dest: Location) -> Instruction {
        Instruction::make_cmov(CondCodeReq::NotEqual, source, dest)
    }

    // Returns a sequence of instructions corresponding to moving source -> dest.
    // In most cases, this returns a single instruction. But if both are memory locations, passes the value through scratch3 first.
    pub fn move_sequence(source: InstOpValue, dest: Location) -> Vec<Instruction> {
        match (&source, &dest) {
            // If we are moving a long immediate, use movabs
            (
                InstOpValue::Constant(Immediate {
                    size: ImmediateSize::Long,
                    ..
                }),
                _,
            ) => Instruction::make_mov_long(source, dest),
            (InstOpValue::Writable(Location::Memory(_)), Location::Memory(_)) => {
                // If both source and dest are memory locations, need to go through a register
                vec![
                    Instruction::make_mov(source.clone(), Location::make_scratch3()),
                    Instruction::make_mov(InstOpValue::make_scratch3(), dest),
                ]
            }
            _ => {
                // Direct move is fine
                vec![Instruction::make_mov(source, dest)]
            }
        }
    }

    // equivalent to cmov source -> dest, but with any locations allowed
    pub fn cmov_sequence(
        code: CondCodeReq,
        source: InstOpValue,
        dest: Location,
        label_name: String,
    ) -> Vec<Instruction> {
        // First, move source into a scratch register, regardless of what it is.
        let instructions = vec![
            Instruction::move_to_scratch1(source),
            // cmov{code} scratch1 into scratch2
            Instruction::cond_register_transfer(code, SCRATCH_REGS[0], SCRATCH_REGS[1]),
            // jump to skip over scratch2 move, if opposite
            Instruction::make_cond_jump(code.opposite(), label_name.clone()),
            Instruction::make_mov(InstOpValue::make_scratch2(), dest.clone()),
            // put label name down here
            Instruction::Label(label_name.clone()),
            // // move scratch2 into destination only if condition flags are not equal. so do
            // // jne skip_write
            // // move scratch2 into destination
            // // skip_write:
        ];

        // instructions.push(Instruction::make_mov(InstOpValue::make_rax(), dest));

        instructions
    }

    // Conditional move for moving source to destination
    // Source can only be registers or memory locations -- no immediates.
    // Destination can only be registers.
    pub fn cmovz_sequence(
        source: InstOpValue,
        dest: Location,
        label_name: String,
    ) -> Vec<Instruction> {
        // First, move source into scratch1, regardless of what it is.
        let instructions = vec![
            Instruction::move_to_scratch1(source),
            // cmovz scratch1 into scratch2
            Instruction::cond_zero_register_transfer(SCRATCH_REGS[0], SCRATCH_REGS[1]),
            // move scratch2 into destination only if condition flags are not equal. so do
            // je skip_write
            // move scratch2 into destination
            // skip_write:
            Instruction::make_mov(InstOpValue::make_scratch2(), dest.clone()),
            Instruction::make_je(label_name.clone()),
            Instruction::make_mov(InstOpValue::make_scratch2(), dest),
            Instruction::Label(label_name.clone()),
        ];

        instructions
    }

    pub fn cmovnz_sequence(
        source: InstOpValue,
        dest: Location,
        label_name: String,
    ) -> Vec<Instruction> {
        // First, move source into scratch1, regardless of what it is.
        let instructions = vec![
            Instruction::move_to_scratch1(source),
            // cmovnz scratch1 into scratch2
            Instruction::cond_not_zero_register_transfer(SCRATCH_REGS[0], SCRATCH_REGS[1]),
            // move scratch2 into destination only if condition flags are not equal. so do
            // je skip_write
            // move scratch2 into destination
            // skip_write:
            Instruction::make_mov(InstOpValue::make_scratch2(), dest.clone()),
            Instruction::make_je(label_name.clone()),
            Instruction::make_mov(InstOpValue::make_scratch2(), dest),
            Instruction::Label(label_name.clone()),
        ];

        instructions
    }

    pub fn make_cond_jump(code: CondCodeReq, label_name: String) -> Instruction {
        Instruction::Conditional(CondInst::Jump {
            req: code,
            label: Label { name: label_name },
        })
    }

    pub fn make_jne(label_name: String) -> Instruction {
        Instruction::make_cond_jump(CondCodeReq::NotEqual, label_name)
    }

    pub fn make_je(label_name: String) -> Instruction {
        Instruction::make_cond_jump(CondCodeReq::Equal, label_name)
    }

    pub fn move_arg(source: InstOpValue, arg_num: usize) -> Self {
        if arg_num < ARGUMENT_REGISTERS.len() {
            Self::move_to_arg_reg(source, arg_num)
        } else if arg_num == usize::MAX {
            Self::make_mov(source, Location::make_scratch1())
        } else {
            Self::stack_push(source)
        }
    }

    pub fn move_to_arg_reg(source: InstOpValue, arg_num: usize) -> Self {
        assert!(arg_num < ARGUMENT_REGISTERS.len());
        Self::make_mov(source, Location::make_arg_reg(arg_num))
    }

    pub fn move_to_reg(source: InstOpValue, id: RegisterId) -> Self {
        Self::make_mov(source, Location::make_register(id))
    }

    pub fn push_stack_dummy() -> Self {
        Self::stack_push(InstOpValue::make_int_immediate(0))
    }

    pub fn move_to_scratch1(source: InstOpValue) -> Instruction {
        Instruction::make_mov(source, Location::make_scratch1())
    }

    pub fn move_to_scratch2(source: InstOpValue) -> Instruction {
        Instruction::make_mov(source, Location::make_scratch2())
    }

    pub fn move_to_rax(source: InstOpValue) -> Instruction {
        Instruction::make_mov(source, Location::make_rax())
    }

    pub fn rax_sign_extend() -> Instruction {
        Instruction::DataMovement {
            suffix: InstOpSize::QuadWord,
            inst: DataMoveInst::ConvertQtoO,
        }
    }

    pub fn move_to_rdi(source: InstOpValue) -> Instruction {
        Instruction::make_mov(source, Location::make_rdi())
    }

    pub fn move_to_rbx(source: InstOpValue) -> Instruction {
        Instruction::make_mov(source, Location::make_rbx())
    }

    pub fn alloc_stack_var_space(num_vars: usize) -> Instruction {
        Instruction::ArithOp {
            suffix: InstOpSize::QuadWord,
            inst: ArithOpInst::alloc_stack_var_space(num_vars),
        }
    }

    pub fn dealloc_stack_var_space(num_vars: usize) -> Instruction {
        Instruction::ArithOp {
            suffix: InstOpSize::QuadWord,
            inst: ArithOpInst::dealloc_stack_var_space(num_vars),
        }
    }

    pub fn stack_push(source: InstOpValue) -> Instruction {
        Instruction::DataMovement {
            suffix: InstOpSize::QuadWord,
            inst: DataMoveInst::stack_push(source),
        }
    }

    pub fn stack_push_reg(id: RegisterId) -> Instruction {
        Instruction::stack_push(InstOpValue::make_register(id))
    }

    pub fn stack_pop_reg(id: RegisterId) -> Instruction {
        Instruction::stack_pop(Location::make_register(id))
    }

    pub fn stack_push_from_loc(source: Location) -> Instruction {
        Instruction::stack_push(InstOpValue::Writable(source))
    }

    pub fn stack_push_immediate(imm: Immediate) -> Instruction {
        Instruction::stack_push(InstOpValue::Constant(imm))
    }

    pub fn stack_pop(dest: Location) -> Instruction {
        Instruction::DataMovement {
            suffix: InstOpSize::QuadWord,
            inst: DataMoveInst::stack_pop(dest),
        }
    }

    pub fn register_transfer(source: RegisterId, dest: RegisterId) -> Instruction {
        Instruction::make_mov(
            InstOpValue::make_register(source),
            Location::make_register(dest),
        )
    }

    pub fn cond_register_transfer(
        code: CondCodeReq,
        source: RegisterId,
        dest: RegisterId,
    ) -> Instruction {
        Instruction::make_cmov(
            code,
            InstOpValue::make_register(source),
            Location::make_register(dest),
        )
    }

    pub fn cond_equal_register_transfer(source: RegisterId, dest: RegisterId) -> Instruction {
        Instruction::cond_register_transfer(CondCodeReq::Equal, source, dest)
    }

    pub fn cond_not_equal_register_transfer(source: RegisterId, dest: RegisterId) -> Instruction {
        Instruction::cond_register_transfer(CondCodeReq::NotEqual, source, dest)
    }

    pub fn cond_zero_register_transfer(source: RegisterId, dest: RegisterId) -> Instruction {
        Instruction::cond_register_transfer(CondCodeReq::Zero, source, dest)
    }

    pub fn cond_not_zero_register_transfer(source: RegisterId, dest: RegisterId) -> Instruction {
        Instruction::cond_register_transfer(CondCodeReq::NotZero, source, dest)
    }

    // movq $0, %rax
    // For functions returning 0 (like void main)
    pub fn zero_rax() -> Instruction {
        Instruction::make_mov(InstOpValue::make_int_immediate(0), Location::make_rax())
    }

    pub fn call_func(label: Label) -> Instruction {
        Instruction::ProcCall(ProcCallInst::call_label(label))
    }

    pub fn pre_call_ritual() -> Vec<Instruction> {
        // pushq $0 for stack alignment
        // pushq %rbp
        // movq  %rsp, %rbp
        vec![
            Instruction::Comment(String::from("pre-call ritual")),
            // Instruction::push_stack_dummy(),
            Instruction::stack_push(InstOpValue::make_register(RegisterId::Rbp)),
            Instruction::register_transfer(RegisterId::Rsp, RegisterId::Rbp),
        ]
    }

    pub fn post_call_ritual() -> Vec<Instruction> {
        // movq %rbp, %rsp
        // popq %rbp
        // popq but ignore result; equivalent to addq $8, %rsp
        vec![
            Instruction::Comment(String::from("post-call ritual")),
            Instruction::register_transfer(RegisterId::Rbp, RegisterId::Rsp),
            Instruction::stack_pop(Location::make_register(RegisterId::Rbp)),
            // Instruction::dealloc_stack_var_space(1),
        ]
    }

    pub fn func_return() -> Instruction {
        Instruction::ProcCall(ProcCallInst::Ret)
    }

    pub fn jump_to_label(label: Label) -> Instruction {
        Instruction::Jump(JumpTarget::Label(label))
    }

    pub fn jump_if_zero(label: Label) -> Instruction {
        Instruction::Conditional(CondInst::jump_if_zero(label))
    }

    pub fn reg_to_location(id: RegisterId, location: Location) -> Instruction {
        Instruction::make_mov(InstOpValue::make_register(id), location)
    }

    pub fn idivide(source: InstOpValue) -> Instruction {
        Instruction::ArithOp {
            suffix: InstOpSize::QuadWord,
            inst: ArithOpInst::Special {
                op: SpecialOp::Divide,
                source,
            },
        }
    }

    fn take_div_result(dest: Location, is_quotient: bool) -> Instruction {
        let id = if is_quotient {
            RegisterId::Rax
        } else {
            RegisterId::Rdx
        };
        Instruction::DataMovement {
            suffix: InstOpSize::QuadWord,
            inst: DataMoveInst::Move {
                source: InstOpValue::make_register(id),
                dest,
            },
        }
    }

    pub fn take_quotient(dest: Location) -> Instruction {
        Self::take_div_result(dest, true)
    }

    pub fn take_remainder(dest: Location) -> Instruction {
        Self::take_div_result(dest, false)
    }

    pub fn test_scratch1() -> Instruction {
        Instruction::CompareTest {
            op: ComparisonOp::Test,
            source_2: InstOpValue::make_scratch1(),
            source_1: InstOpValue::make_scratch1(),
        }
    }

    pub fn test_scratch1_scratch2() -> Instruction {
        Instruction::CompareTest {
            op: ComparisonOp::Test,
            source_2: InstOpValue::make_scratch1(),
            source_1: InstOpValue::make_scratch2(),
        }
    }

    pub fn cmp_scratch2_scratch1() -> Instruction {
        Instruction::CompareTest {
            op: ComparisonOp::Compare,
            source_2: InstOpValue::make_scratch2(),
            source_1: InstOpValue::make_scratch1(),
        }
    }

    pub fn compare(source_2: InstOpValue, source_1: InstOpValue) -> Instruction {
        Instruction::CompareTest {
            op: ComparisonOp::Compare,
            source_2,
            source_1,
        }
    }

    pub fn load_to_reg(source: Location, reg: Register) -> Instruction {
        Instruction::ArithOp {
            suffix: InstOpSize::QuadWord,
            inst: ArithOpInst::Binary {
                op: BinaryOp::LoadEffectiveAddr,
                source: source.to_inst_op_value(),
                dest: reg.to_location(),
            },
        }
    }

    pub fn load_to_arg_reg(source: Location, arg_num: usize) -> Self {
        assert!(arg_num < ARGUMENT_REGISTERS.len());
        Self::load_to_reg(source, Register::make(ARGUMENT_REGISTERS[arg_num]))
    }

    // Passes through scratch1 if needed.
    // Can only load values from memory.
    pub fn load_to_stack(source: Location) -> Vec<Self> {
        match source {
            Location::Register(reg) => vec![Self::load_to_reg(source, reg)],
            Location::Memory(mem_loc) => vec![
                Self::load_to_reg(mem_loc.to_location(), Register::make_scratch_1()),
                Self::stack_push(InstOpValue::make_scratch1()),
            ],
        }
    }

    pub fn load_arg(source: Location, arg_num: usize) -> Vec<Self> {
        if arg_num < ARGUMENT_REGISTERS.len() {
            vec![Self::load_to_arg_reg(source, arg_num)]
        } else {
            Self::load_to_stack(source)
        }
    }

    // pub fn load_string_arg_reg(source: Location, arg_num: usize) -> Instruction {
    //     Self::load_to_arg_reg(source, arg_num)
    // }

    // pass through scratch1
    // pub fn push_string_stack(source: Location) -> Vec<Instruction> {
    //     // load string into scratch1, push onto stack
    //     vec![
    //         Self::load_string(source, Location::make_scratch1()),
    //         Instruction::stack_push(InstOpValue::make_scratch1()),
    //     ]
    // }

    pub fn load_arr_base(source: Location, dest: Location) -> Instruction {
        Instruction::ArithOp {
            suffix: InstOpSize::QuadWord,
            inst: ArithOpInst::Binary {
                op: BinaryOp::LoadEffectiveAddr,
                source: InstOpValue::Writable(source),
                dest,
            },
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum DataMoveInst {
    Move { source: InstOpValue, dest: Location }, // mov S, D: move source to destination
    PushOntoStack { source: InstOpValue },        // push S: push source onto stack
    PopOffStack { dest: Location },               // pop D: pop top of stack into destination
    // TODO: I think the next two might be wrong (https://cs.brown.edu/courses/cs033/docs/guides/x64_cheatsheet.pdf)
    // MoveToWordSignExt { source: InstOpValue, dest: Location }, // mov S, D
    // MoveToWordZeroExt { source: InstOpSize },                  // push S
    // these are fine
    ConvertWToD, // cwtl: convert word to doubleword (sign extend), %ax -> %eax
    ConvertDtoQ, // cltq: convert doubleword to quadword (sign extend), %eax -> %rax
    ConvertQtoO, // cqto: convert quadword to octoword, %rdx:%rax (TODO: is this sign extended? yes i think)
}

impl DataMoveInst {
    fn stack_push(source: InstOpValue) -> DataMoveInst {
        DataMoveInst::PushOntoStack { source }
    }

    fn stack_pop(dest: Location) -> DataMoveInst {
        DataMoveInst::PopOffStack { dest }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ArithOpInst {
    Unary {
        op: UnaryOp,
        dest: Location,
    },
    Binary {
        op: BinaryOp,
        source: InstOpValue,
        dest: Location,
    },
    Shift {
        op: ShiftOp,
        bits: usize,
        dest: Location,
    },
    Special {
        op: SpecialOp,
        source: InstOpValue,
    },
}

impl ArithOpInst {
    pub fn alloc_stack_var_space(num_vars: usize) -> ArithOpInst {
        let num_bytes = 8 * num_vars; // all 8-byte numbers
        ArithOpInst::Binary {
            op: BinaryOp::Subtract,
            source: InstOpValue::make_int_immediate(num_bytes as i32),
            dest: Location::make_rsp(),
        }
    }

    pub fn dealloc_stack_var_space(num_vars: usize) -> ArithOpInst {
        let num_bytes = 8 * num_vars; // all 8-byte numbers
        ArithOpInst::Binary {
            op: BinaryOp::Add,
            source: InstOpValue::make_int_immediate(num_bytes as i32),
            dest: Location::make_rsp(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum UnaryOp {
    Increment,  // inc D: increment by 1
    Decrement,  // dec D: decrement by 1
    ArithNeg,   // neg D: arithmetic negation
    BitwiseNot, // not D: bitwise complement
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BinaryOp {
    LoadEffectiveAddr, // leaq S, D: load effective address of source into destination
    Add,               // add S, D: add source to destination
    Subtract,          // sub S, D: subtract source from destination
    Multiply,          // imul S, D: multiply destination by source
    BitwiseXor,        // xor S, D: bitwise XOR destination by source
    BitwiseOr,         // or S, D: bitwise OR destination by source
    BitwiseAnd,        // and S, D: bitwise AND destination by source
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ShiftOp {
    ShiftLeft,         // sal/shl k, D: left shift destination by k bits (sal/shl are synonyms)
    ShiftRightArith,   // sar K, D: arithmetic right shift destination by k bits
    ShiftRightLogical, // shr K, D: logical right shift destination by k bits
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SpecialOp {
    Multiply, // imulq S: signed full multiply of %rax by S; result stored in %rdx:%rax
    // MultiplyUnsigned, // mulq S: unsigned full multiply of %rax by S; result stored in %rdx:%rax
    Divide, // idivq S: signed divide %rdx:%rax by S; quotient stored in %rax; remainder stored in %rdx
            // DivideUnsigned, // divq S: unsigned divide %rdx:%rax by S; quotient stored in %rax; remainder stored in %rdx
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ComparisonOp {
    Compare, // cmp S2, S1: set condition codes according to S1 - S2
    Test,    // test S2, S1: set condition codes according to S1 & S2
}

#[derive(Debug, Clone, PartialEq)]
pub enum JumpTarget {
    Label(Label),
    Operand(Location),
}

#[derive(Debug, Clone, PartialEq)]
pub enum CondInst {
    Set {
        // set[suffix] D: set destination if condition satisfied
        req: CondCodeReq,
        dest: Location,
    },
    Jump {
        // j[suffix] L: jump to label
        req: CondCodeReq,
        label: Label,
    },
    Move {
        // cmov[suffix] S, D: move from source to dest if condition satisfied
        // Source and dest operands must have same size
        req: CondCodeReq,
        source: InstOpValue,
        dest: Location,
    },
}

impl CondInst {
    pub fn jump_if_zero(label: Label) -> CondInst {
        CondInst::Jump {
            req: CondCodeReq::Zero,
            label,
        }
    }
}

// Here, we don't need to make a distinction between signed and unsigned, because Decaf doesn't have signed numeric types
// Used for set, jump, and move instructions.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum CondCodeReq {
    Equal,           // suffix e: do inst if equal/zero
    Zero,            // suffix z: do inst if equal/zero (synonym with above)
    NotEqual,        // suffix ne: do inst if not equal/zero
    NotZero,         // suffix nz: do inst if not equal/zero (synonym with above)
    Negative,        // suffix s: do inst if negative
    Nonnegative,     // suffix ns: do inst if nonnegative
    Greater,         // suffix g: do inst if greater, signed
    NotLessEqual, // suffix nle: do inst if not less than or equal to, signed (synonym with above)
    GreaterEqual, // suffix ge: do inst if greater, signed
    NotLess,      // suffix nl: do inst if not less, signed (synonym with above)
    Less,         // suffix l: do inst if less, signed
    NotGreaterEqual, // suffix nge: do inst if not greater or equal, signed (synonym with above)
    LessEqual,    // suffix le: do inst if less or equal, signed
    NotGreater,   // suffix ng: do inst if not greater, signed (synonym with above)
    Above,        // suffix a: do inst if above, unsigned
    NotBelowEqual, // suffix nbe: do inst if not below or equal, unsigned (synonym with above)
    AboveEqual,   // suffix ae: do inst if above or equal, unsigned
    NotBelow,     // suffix nb: do inst if not below, unsigned (synonym with above)
    Below,        // suffix b: do inst if below, unsigned
    NotAboveEqual, // suffix nae: do inst if not above or equal, unsigned (synonym with above)
    BelowEqual,   // suffix be: do inst if below or equal, unsigned
    NotAbove,     // suffix na: do inst if not above, unsigned (synonym with above)
}

impl IrComparisonOp {
    pub fn to_cond_code(&self) -> CondCodeReq {
        match self {
            IrComparisonOp::LessThan => CondCodeReq::Less,
            IrComparisonOp::LessThanEqual => CondCodeReq::LessEqual,
            IrComparisonOp::GreaterThan => CondCodeReq::Greater,
            IrComparisonOp::GreaterThanEqual => CondCodeReq::GreaterEqual,
            IrComparisonOp::Equal => CondCodeReq::Equal,
            IrComparisonOp::NotEqual => CondCodeReq::NotEqual,
        }
    }
}

impl CondCodeReq {
    pub fn opposite(&self) -> CondCodeReq {
        match self {
            CondCodeReq::Equal => CondCodeReq::NotEqual,
            CondCodeReq::NotEqual => CondCodeReq::Equal,

            CondCodeReq::Zero => CondCodeReq::NotZero,
            CondCodeReq::NotZero => CondCodeReq::Zero,

            CondCodeReq::Negative => CondCodeReq::Nonnegative,
            CondCodeReq::Nonnegative => CondCodeReq::Negative,

            CondCodeReq::Greater => CondCodeReq::LessEqual,
            CondCodeReq::NotLessEqual => CondCodeReq::LessEqual,
            CondCodeReq::LessEqual => CondCodeReq::Greater,
            CondCodeReq::NotGreater => CondCodeReq::Greater,

            CondCodeReq::Less => CondCodeReq::GreaterEqual,
            CondCodeReq::NotGreaterEqual => CondCodeReq::GreaterEqual,
            CondCodeReq::GreaterEqual => CondCodeReq::Less,
            CondCodeReq::NotLess => CondCodeReq::Less,

            CondCodeReq::Above => CondCodeReq::BelowEqual,
            CondCodeReq::NotBelowEqual => CondCodeReq::BelowEqual,
            CondCodeReq::BelowEqual => CondCodeReq::Above,
            CondCodeReq::NotAbove => CondCodeReq::Above,

            CondCodeReq::Below => CondCodeReq::AboveEqual,
            CondCodeReq::NotAboveEqual => CondCodeReq::AboveEqual,
            CondCodeReq::AboveEqual => CondCodeReq::Below,
            CondCodeReq::NotBelow => CondCodeReq::Below,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum ProcCallInst {
    Call(JumpTarget), // call [Label/Operand]: push return address, jump to location
    Leave,            // leave: set %rsp to %rbp, pop top of stack into %rbp
    Ret,              // pop return address from stack, jump there
}

impl ProcCallInst {
    pub fn call_label(label: Label) -> ProcCallInst {
        ProcCallInst::Call(JumpTarget::Label(label))
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum DirectiveInst {
    StringAlloc { var: SsaVariable, value: String },
    ArrayAlloc { var: SsaVariable, length: usize },
    VarAlloc { var: SsaVariable },
}

impl DirectiveInst {
    pub fn from_variable_def(table: &mut StackManager, var: SsaVariable) -> DirectiveInst {
        table.save_constant_val(var.clone());
        DirectiveInst::VarAlloc { var }
    }

    pub fn from_array_def(
        table: &mut StackManager,
        arr: SsaVariable,
        size: usize,
    ) -> DirectiveInst {
        table.save_constant_val(arr.clone());
        DirectiveInst::ArrayAlloc {
            var: arr,
            length: size,
        }
    }

    pub fn from_string_assign(
        table: &mut StackManager,
        var: SsaVariable,
        value: String,
    ) -> DirectiveInst {
        table.save_constant_string(var.clone());
        DirectiveInst::StringAlloc { var, value }
    }
}
