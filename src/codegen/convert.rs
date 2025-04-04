use super::{
    restructure::{CfgMethodBlock, CfgProgram},
    traits::AssembleGlobal,
    types::{
        labels::BlockLabelMapping, locations::AsmLookupTable, program::{CodeSection, DataSection, MethodBody, Program}
    },
};

// This is the initial attempt at turning the new CfgProgram type into the Program type that we want.

// Convert our CfgProgram into a Program.
impl CfgProgram {
    pub fn to_asm_program(&self) -> Program {
        // This location table is used to look up variable locations. Will throw an error if a variable name was already used (i.e. duplicate variable names are disallowed).
        let location_table = AsmLookupTable::new();

        // Collect all global declarations into directives for the data section
        let mut data_directives = Vec::new();

        // Convert global arrays
        for array in &self.global_arrays {
            data_directives.push(array.to_directive(&mut location_table));
        }
        // Convert global variables
        for var in &self.global_vars {
            data_directives.push(var.to_directive(&mut location_table));
        }
        // Convert global strings
        for string in &self.global_strings {
            data_directives.push(string.to_directive(&mut location_table));
        }

        // Create data section if we have any directives
        let data_section = if !data_directives.is_empty() {
            Some(DataSection {
                defs: data_directives,
            })
        } else {
            None
        };

        // Next is the code section. We have

        let code_section = CodeSection {
            methods,
            main,
        }

        Program {
            data: data_section,
            code: code_section
        }
    }
}

// Program
// DataSection
// CodeSection
// MethodBody
// CodeBlock

impl CfgMethodBlock {
    pub fn to_method_body(&self, table: &mut AsmLookupTable, mappings: &BlockLabelMapping) -> MethodBody {
        mappings.get_label(block_num)
    }
}

// pub struct CfgMethodBlock {
//     pub block_num: usize,
//     pub vars: Vec<CfgIrAllocVariable>,
//     pub arrays: Vec<CfgIrAllocArray>,
//     pub instructions: Vec<CfgIrInstruction>,
// }

// MethodBody:
// pub label: Label,
//     pub first_section: Vec<Instruction>, // pre-call ritual, moving registers to stack, variable allocation, callee-saved registers, as well as any other lines of code that come right after method name
//     pub extra_blocks: Vec<CodeBlock>, // extra blocks with specific labels that need to be jumped to
//     pub cleanup: Vec<Instruction>,    // return, post-call ritual, restore callee-saved registers
