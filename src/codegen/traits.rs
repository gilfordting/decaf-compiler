use std::collections::HashMap;

use crate::codegen::types::instructions::Instruction;

use super::types::{
    instructions::{DirectiveInst, InstOpSize},
    locations::AsmLookupTable,
    program::{AssemblyProgram, CodeBlock, CodeSection, DataSection},
};

// Assemble operates on CfgIr types, turning them into useful datatypes that can be turned into x86 instructions.
pub trait Assemble {
    fn to_inst_sequence(
        &self,
        table: &mut AsmLookupTable,
        method_entries: HashMap<String, usize>,
    ) -> Vec<Instruction>;
}

pub trait AssembleGlobal {
    fn to_directive(&self, table: &mut AsmLookupTable) -> DirectiveInst;
}

pub trait AssembleBlock {
    fn to_code_block(
        &self,
        table: &mut AsmLookupTable,
        node_index: usize,
        method_entries: HashMap<String, usize>,
        num_alloc_cumulative: usize,
    ) -> (CodeBlock, usize, AsmLookupTable, bool, Option<String>);
}

pub trait AssembleProgram {
    fn gen_data_section(&self, table: &mut AsmLookupTable) -> DataSection;
    // returns the dropped methods
    fn gen_code_section(&self, table: &mut AsmLookupTable) -> (CodeSection, Vec<String>);
    fn de_ssa(&mut self);
    fn to_program(&mut self) -> AssemblyProgram;
}

// ToX86 operates on our codegen types; see generate.rs
pub trait ToX86 {
    fn to_x86(&self) -> String;
}

pub trait ToX86Suffixed {
    fn to_x86_suffixed(&self, suffix: InstOpSize) -> String;
}
