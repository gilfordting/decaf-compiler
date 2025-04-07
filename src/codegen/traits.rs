use crate::codegen::types::instructions::Instruction;

use super::types::{
    instructions::{DirectiveInst, InstOpSize},
    labels::BlockLabelMapping,
    locations::AsmLookupTable,
    program::{CodeBlock, CodeSection, DataSection, Program},
};

// Assemble operates on CfgIr types, turning them into useful datatypes that can be turned into x86 instructions.
pub trait Assemble {
    fn to_inst_sequence(
        &self,
        table: &mut AsmLookupTable,
        mapping: &BlockLabelMapping,
    ) -> Vec<Instruction>;
}

pub trait AssembleGlobal {
    fn to_directive(&self, table: &mut AsmLookupTable) -> DirectiveInst;
}

pub trait AssembleBlock {
    fn to_code_block(
        &self,
        table: &mut AsmLookupTable,
        mapping: &BlockLabelMapping,
        num_alloc_cumulative: usize,
    ) -> (CodeBlock, usize, AsmLookupTable, bool);
}

pub trait AssembleProgram {
    fn gen_data_section(&self, table: &mut AsmLookupTable) -> DataSection;
    fn gen_code_section(
        &self,
        table: &mut AsmLookupTable,
        mapping: &BlockLabelMapping,
    ) -> CodeSection;
    fn to_program(&self) -> Program;
}

// ToX86 operates on our codegen types; see generate.rs
pub trait ToX86 {
    fn to_x86(&self) -> String;
}

pub trait ToX86Suffixed {
    fn to_x86_suffixed(&self, suffix: InstOpSize) -> String;
}
