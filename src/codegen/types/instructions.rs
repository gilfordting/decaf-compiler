use super::immediates::Immediate;
use super::labels::Label;
use super::locations::Location;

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
// We also can't have both source and dest be memory locations, except for some special instructions like movsb. TODO: make this enforceable?
#[derive(Debug, Clone, PartialEq)]
pub enum InstOpValue {
    Writable(Location),
    Constant(Immediate),
}

// TODO: validation that the suffix given matches the operands in the instruction
// TODO: for now, we set all suffixes as None, but will need to change in future.
#[derive(Debug, Clone, PartialEq)]
pub enum Instruction {
    DataMovement {
        // TODO: two suffixes?
        suffix: InstOpSize,
        inst: DataMoveInst,
    }, // data movement: mov, push, pop, etc.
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

#[derive(Debug, Clone, PartialEq)]
pub enum ProcCallInst {
    Call(JumpTarget), // call [Label/Operand]: push return address, jump to location
    Leave,            // leave: set %rsp to %rbp, pop top of stack into %rbp
    Ret,              // pop return address from stack, jump there
}

#[derive(Debug, Clone, PartialEq)]
pub enum DirectiveInst {
    StringAlloc { name: String, value: String },
    ArrayAlloc { name: String, length: usize },
    VarAlloc { name: String },
}

// impl Instruction {
//     pub fn stack_pointer_decr(offset: i32) -> Instruction {
//         Instruction::ArithOp {
//             suffix: InstOpSize::QuadWord,
//             inst: ArithOpInst::Binary {
//                 op: BinaryOp::Subtract,

//             }
//         }
//     }
// }