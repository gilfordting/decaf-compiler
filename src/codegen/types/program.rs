use super::{
    instructions::{DirectiveInst, Instruction},
    labels::Label,
};

pub struct Program {
    // .data, if not None
    pub data: Option<DataSection>, // Strings, arrays, and global variables
    // .text
    pub code: CodeSection, // Method bodies (with main at the end)
}

pub struct DataSection {
    pub defs: Vec<DirectiveInst>,
}

pub struct CodeSection {
    pub methods: Vec<MethodBody>,
    pub main: MethodBody,
}

pub struct MethodBody {
    pub label: Label,
    pub first_section: Vec<Instruction>, // pre-call ritual, moving registers to stack, variable allocation, callee-saved registers, as well as any other lines of code that come right after method name
    pub extra_blocks: Vec<CodeBlock>, // extra blocks with specific labels that need to be jumped to
    pub cleanup: Vec<Instruction>,    // return, post-call ritual, restore callee-saved registers
}

pub struct CodeBlock {
    pub label: Label,
    pub body: Vec<Instruction>,
}
