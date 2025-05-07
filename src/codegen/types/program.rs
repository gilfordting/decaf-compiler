use super::{
    instructions::{DirectiveInst, Instruction},
    labels::Label,
};

pub struct AssemblyProgram {
    // .data, if not None
    pub data: DataSection, // Strings, arrays, and global variables; might be none, in which case .data will be omitted
    // .text
    pub code: CodeSection, // Method bodies (with main at the end)
}

pub struct DataSection {
    pub defs: Vec<DirectiveInst>,
}

pub struct CodeSection {
    pub blocks: Vec<CodeBlock>, // TODO: make the distinction here for method bodies
                                // pub methods: Vec<MethodBody>,
                                // pub main: MethodBody,
}

// TODO: bring this back later
// pub struct MethodBody {
//     pub label: Label,
//     pub first_section: Vec<Instruction>, // pre-call ritual, moving registers to stack, variable allocation, callee-saved registers, as well as any other lines of code that come right after method name
//     pub extra_blocks: Vec<CodeBlock>, // extra blocks with specific labels that need to be jumped to
//     pub cleanup: Vec<Instruction>, // post-call ritual, restore callee-saved registers, return with `ret` (and put value in %rax, if needed)
// }

pub struct CodeBlock {
    pub label: Label,
    pub body: Vec<Instruction>,
}

impl CodeBlock {
    pub fn append_instructions(&self, rest: Vec<Instruction>) -> Self {
        CodeBlock {
            label: self.label.clone(),
            body: self
                .body
                .iter()
                .chain(rest.iter())
                .cloned()
                .collect::<Vec<Instruction>>(),
        }
    }
}
