use crate::codegen::types::registers::{RegisterId, RegisterSize};

use super::{
    traits::{ToX86, ToX86Suffixed},
    types::program::*,
    types::{
        immediates::Immediate,
        instructions::*,
        labels::Label,
        locations::Location,
        memory::{MemoryLocation, MemoryOffset},
        registers::Register,
    },
};

// Top-level: after converting CFG to Program, call `to_x86()` on it to get the full assembly program in a String object.

impl ToX86 for AssemblyProgram {
    fn to_x86(&self) -> String {
        let data = self.data.to_x86();
        let code = self.code.to_x86();
        if data.is_empty() {
            return code;
        }
        format!("{}\n\n{}", data, code)
    }
}

impl ToX86 for DataSection {
    fn to_x86(&self) -> String {
        if self.defs.is_empty() {
            return String::from("");
        }
        let defs = self
            .defs
            .iter()
            .map(|d| d.to_x86())
            .collect::<Vec<String>>()
            .join("\n");
        format!(".data\n{}", defs)
    }
}

impl ToX86 for CodeSection {
    fn to_x86(&self) -> String {
        let blocks = self
            .blocks
            .iter()
            .map(|block| block.to_x86())
            .collect::<Vec<String>>()
            .join("\n\n");
        format!(".text\n.globl main\n\n{}", blocks)
    }
}

impl ToX86 for CodeBlock {
    fn to_x86(&self) -> String {
        let instructions = self
            .body
            .iter()
            .map(|inst| format!("\t{}", inst.to_x86()))
            .collect::<Vec<String>>()
            .join("\n");
        format!("{}:\n{}", self.label.name, instructions)
    }
}

impl ToX86 for Instruction {
    fn to_x86(&self) -> String {
        match self {
            Instruction::DataMovement { suffix, inst } => inst.to_x86_suffixed(suffix.clone()),
            Instruction::MoveLongImmediate {
                immediate_val,
                dest,
            } => format!(
                "movabs {}, {}",
                Immediate::make_long(*immediate_val).to_x86(),
                Register::make_quad(*dest).to_x86()
            ),
            Instruction::ArithOp { suffix, inst } => inst.to_x86_suffixed(suffix.clone()),
            Instruction::CompareTest {
                op,
                source_2,
                source_1,
            } => {
                let op_str = String::from(match op {
                    ComparisonOp::Compare => "cmp",
                    ComparisonOp::Test => "test",
                });
                let source_2_str = source_2.to_x86();
                let source_1_str = source_1.to_x86();
                format!("{} {}, {}", op_str, source_2_str, source_1_str)
            }
            Instruction::Jump(target) => {
                format!("jmp {}", target.to_x86())
            }
            Instruction::Conditional(inst) => inst.to_x86(),
            Instruction::ProcCall(inst) => inst.to_x86(),
            Instruction::Directive(inst) => inst.to_x86(),
            Instruction::Comment(s) => format!("# {}", s),
            Instruction::Label(name) => format!("{}:", name),
            Instruction::Syscall => "syscall".to_string(),
        }
    }
}

impl ToX86Suffixed for DataMoveInst {
    fn to_x86_suffixed(&self, suffix: InstOpSize) -> String {
        let suffix_str = suffix.to_x86();
        match self {
            DataMoveInst::Move { source, dest } => {
                format!("mov{} {}, {}", suffix_str, source.to_x86(), dest.to_x86())
            }
            DataMoveInst::PushOntoStack { source } => {
                format!("push{} {}", suffix_str, source.to_x86())
            }
            DataMoveInst::PopOffStack { dest } => {
                format!("pop{} {}", suffix_str, dest.to_x86())
            }
            DataMoveInst::ConvertWToD => String::from("cwtl"),
            DataMoveInst::ConvertDtoQ => String::from("cltq"),
            DataMoveInst::ConvertQtoO => String::from("cqto"),
        }
    }
}

impl ToX86Suffixed for ArithOpInst {
    fn to_x86_suffixed(&self, suffix: InstOpSize) -> String {
        let suffix_str = suffix.to_x86();
        match self {
            ArithOpInst::Unary { op, dest } => match op {
                UnaryOp::Increment => format!("inc{} {}", suffix_str, dest.to_x86()),
                UnaryOp::Decrement => format!("dec{} {}", suffix_str, dest.to_x86()),
                UnaryOp::ArithNeg => format!("neg{} {}", suffix_str, dest.to_x86()),
                UnaryOp::BitwiseNot => format!("not{} {}", suffix_str, dest.to_x86()),
            },
            ArithOpInst::Binary { op, source, dest } => match op {
                BinaryOp::LoadEffectiveAddr => {
                    format!("lea{} {}, {}", suffix_str, source.to_x86(), dest.to_x86())
                }
                BinaryOp::Add => {
                    // Special case for adding 0 - this is a no-op
                    if let InstOpValue::Constant(imm) = source {
                        if imm.value == 0 {
                            return format!("# add{} ${}, {} (optimized out - adding 0)", 
                                suffix_str, imm.value, dest.to_x86());
                        }
                    }
                    format!("add{} {}, {}", suffix_str, source.to_x86(), dest.to_x86())
                }
                BinaryOp::Subtract => {
                    // Special case for subtracting 0 - this is a no-op
                    if let InstOpValue::Constant(imm) = source {
                        if imm.value == 0 {
                            return format!("# sub{} ${}, {} (optimized out - subtracting 0)", 
                                suffix_str, imm.value, dest.to_x86());
                        }
                    }
                    format!("sub{} {}, {}", suffix_str, source.to_x86(), dest.to_x86())
                }
                BinaryOp::Multiply => {
                    // Special case for multiplying by 1 - this is a no-op
                    if let InstOpValue::Constant(imm) = source {
                        if imm.value == 1 {
                            return format!("# imul{} ${}, {} (optimized out - multiplying by 1)", 
                                suffix_str, imm.value, dest.to_x86());
                        }
                    }
                    format!("imul{} {}, {}", suffix_str, source.to_x86(), dest.to_x86())
                }
                BinaryOp::BitwiseXor => {
                    format!("xor{} {}, {}", suffix_str, source.to_x86(), dest.to_x86())
                }
                BinaryOp::BitwiseOr => {
                    format!("or{} {}, {}", suffix_str, source.to_x86(), dest.to_x86())
                }
                BinaryOp::BitwiseAnd => {
                    format!("and{} {}, {}", suffix_str, source.to_x86(), dest.to_x86())
                }
            },
            ArithOpInst::Shift { op, bits, dest } => match op {
                ShiftOp::ShiftLeft => format!("shl{} ${}, {}", suffix_str, bits, dest.to_x86()),
                ShiftOp::ShiftRightArith => {
                    format!("sar{} ${}, {}", suffix_str, bits, dest.to_x86())
                }
                ShiftOp::ShiftRightLogical => {
                    format!("shr{} ${}, {}", suffix_str, bits, dest.to_x86())
                }
            },
            ArithOpInst::Special { op, source } => match op {
                SpecialOp::Multiply => {
                    // Special case for multiplying by 1 - this is a no-op
                    if let InstOpValue::Constant(imm) = source {
                        if imm.value == 1 {
                            return format!("# imul (optimized out - multiplying by 1)");
                        }
                    }
                    format!("imul{} {}", suffix_str, source.to_x86())
                }
                SpecialOp::Divide => {
                    // Special case for dividing by 1 - this is a no-op
                    if let InstOpValue::Constant(imm) = source {
                        if imm.value == 1 {
                            return format!("# idiv (optimized out - dividing by 1)");
                        }
                    }
                    format!("idiv{} {}", suffix_str, source.to_x86())
                }
                SpecialOp::UnsignedMultiply => format!("mul{} {}", suffix_str, source.to_x86()),
            },
        }
    }
}

impl ToX86 for JumpTarget {
    fn to_x86(&self) -> String {
        match self {
            JumpTarget::Label(label) => label.to_x86(),
            JumpTarget::Operand(loc) => loc.to_x86(),
        }
    }
}

impl ToX86 for CondInst {
    fn to_x86(&self) -> String {
        match self {
            CondInst::Set { req, dest } => {
                format!("set{} {}", req.to_x86(), dest.to_x86())
            }
            CondInst::Jump { req, label } => {
                format!("j{} {}", req.to_x86(), label.to_x86())
            }
            CondInst::Move { req, source, dest } => {
                format!(
                    "cmov{} {}, {}",
                    req.to_x86(),
                    source.to_x86(),
                    dest.to_x86()
                )
            }
        }
    }
}

impl ToX86 for ProcCallInst {
    fn to_x86(&self) -> String {
        match self {
            ProcCallInst::Call(target) => format!("call {}", target.to_x86()),
            ProcCallInst::Leave => "leave".to_string(),
            ProcCallInst::Ret => "ret".to_string(),
        }
    }
}

impl ToX86 for DirectiveInst {
    fn to_x86(&self) -> String {
        match self {
            DirectiveInst::StringAlloc { var, value } => {
                format!("{}:\n\t.string {}\n\t.align 4", var, value)
            }
            DirectiveInst::ArrayAlloc { var, length } => {
                format!("{}:\n\t.zero {}\n\t.align 4", var, length * 8) // 8 bytes per array element
            }
            DirectiveInst::VarAlloc { var } => {
                format!("{}: .quad 0", var)
            }
        }
    }
}

impl ToX86 for InstOpValue {
    fn to_x86(&self) -> String {
        match self {
            InstOpValue::Writable(loc) => loc.to_x86(),
            InstOpValue::Constant(imm) => imm.to_x86(),
        }
    }
}

impl ToX86 for InstOpSize {
    fn to_x86(&self) -> String {
        match self {
            InstOpSize::Byte => "b",
            InstOpSize::Word => "w",
            InstOpSize::DoubleWord => "l",
            InstOpSize::QuadWord => "q",
        }
        .to_string()
    }
}

impl ToX86 for Location {
    fn to_x86(&self) -> String {
        match self {
            Location::Register(reg) => reg.to_x86(),
            Location::Memory(mem) => mem.to_x86(),
        }
    }
}

impl ToX86 for Immediate {
    fn to_x86(&self) -> String {
        if let Some(unsigned_value) = self.unsigned_value {
            format!("${}", unsigned_value)
        } else {
            format!("${}", self.value)
        }
    }
}

impl ToX86 for Label {
    fn to_x86(&self) -> String {
        self.name.clone()
    }
}

impl ToX86 for CondCodeReq {
    fn to_x86(&self) -> String {
        match self {
            CondCodeReq::Equal => "e",
            CondCodeReq::Zero => "z",
            CondCodeReq::NotEqual => "ne",
            CondCodeReq::NotZero => "nz",
            CondCodeReq::Negative => "s",
            CondCodeReq::Nonnegative => "ns",
            CondCodeReq::Greater => "g",
            CondCodeReq::NotLessEqual => "nle",
            CondCodeReq::GreaterEqual => "ge",
            CondCodeReq::NotLess => "nl",
            CondCodeReq::Less => "l",
            CondCodeReq::NotGreaterEqual => "nge",
            CondCodeReq::LessEqual => "le",
            CondCodeReq::NotGreater => "ng",
            CondCodeReq::Above => "a",
            CondCodeReq::NotBelowEqual => "nbe",
            CondCodeReq::AboveEqual => "ae",
            CondCodeReq::NotBelow => "nb",
            CondCodeReq::Below => "b",
            CondCodeReq::NotAboveEqual => "nae",
            CondCodeReq::BelowEqual => "be",
            CondCodeReq::NotAbove => "na",
        }
        .to_string()
    }
}

impl ToX86 for Register {
    fn to_x86(&self) -> String {
        let prefix = match self.size {
            RegisterSize::Byte | RegisterSize::Word => "", // Base name used
            RegisterSize::DoubleWord => "e",
            RegisterSize::QuadWord => "r",
        };

        let base = match self.id {
            RegisterId::Rax => "a",
            RegisterId::Rcx => "c",
            RegisterId::Rdx => "d",
            RegisterId::Rbx => "b",
            RegisterId::Rsi => "si",
            RegisterId::Rdi => "di",
            RegisterId::Rsp => "sp",
            RegisterId::Rbp => "bp",
            RegisterId::R8 => "8",
            RegisterId::R9 => "9",
            RegisterId::R10 => "10",
            RegisterId::R11 => "11",
            RegisterId::R12 => "12",
            RegisterId::R13 => "13",
            RegisterId::R14 => "14",
            RegisterId::R15 => "15",
            RegisterId::Rip => "ip",
        };

        let suffix = match self.size {
            RegisterSize::Byte => match self.id {
                RegisterId::Rax
                | RegisterId::Rcx
                | RegisterId::Rdx
                | RegisterId::Rbx
                | RegisterId::Rsi
                | RegisterId::Rdi
                | RegisterId::Rsp
                | RegisterId::Rbp => "l",
                RegisterId::Rip => "",
                _ => "b",
            },
            RegisterSize::Word => match self.id {
                RegisterId::Rax | RegisterId::Rcx | RegisterId::Rdx | RegisterId::Rbx => "x",
                RegisterId::Rsi | RegisterId::Rdi | RegisterId::Rsp | RegisterId::Rbp => "",
                RegisterId::R8
                | RegisterId::R9
                | RegisterId::R10
                | RegisterId::R11
                | RegisterId::R12
                | RegisterId::R13
                | RegisterId::R14
                | RegisterId::R15 => "w",
                RegisterId::Rip => "",
            },
            RegisterSize::DoubleWord => match self.id {
                RegisterId::Rax | RegisterId::Rcx | RegisterId::Rdx | RegisterId::Rbx => "x",
                RegisterId::Rsi | RegisterId::Rdi | RegisterId::Rsp | RegisterId::Rbp => "",
                RegisterId::R8
                | RegisterId::R9
                | RegisterId::R10
                | RegisterId::R11
                | RegisterId::R12
                | RegisterId::R13
                | RegisterId::R14
                | RegisterId::R15 => "d",
                RegisterId::Rip => "",
            },
            RegisterSize::QuadWord => match self.id {
                RegisterId::Rax | RegisterId::Rcx | RegisterId::Rdx | RegisterId::Rbx => "x",
                _ => "",
            },
        };

        format!("%{}{}{}", prefix, base, suffix)
    }
}

impl ToX86 for MemoryLocation {
    fn to_x86(&self) -> String {
        let displacement = match self.offset.clone() {
            MemoryOffset::Constant(val) => {
                if val == 0 {
                    "".to_string()
                } else {
                    val.to_string()
                }
            }
            MemoryOffset::GlobalLabel(var) => var.to_string(),
        };
        let base_index_scale = match (self.base, self.index, self.scale) {
            (None, None, None) => "".to_string(),
            (Some(base), None, None) => format!("({})", base.to_x86()),
            (base, index, scale) => {
                let base_str = base.map_or(String::from(""), |r| r.to_x86());
                let index_str = index.map_or(String::from(""), |r| r.to_x86());
                let scale_str = scale.map_or(String::from(""), |s| s.to_string());
                format!("({},{},{})", base_str, index_str, scale_str)
            }
        };

        format!("{}{}", displacement, base_index_scale)
    }
}
