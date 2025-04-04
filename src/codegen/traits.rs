use crate::codegen::types::instructions::Instruction;

use super::types::{
    instructions::{DirectiveInst, InstOpSize},
    labels::BlockLabelMapping,
    locations::AsmLookupTable,
};

// Assemble operates on CfgIr types, turning them into useful datatypes that can be turned into x86 instructions.
pub trait Assemble {
    fn to_inst_sequence(
        &self,
        table: &AsmLookupTable,
        mapping: &BlockLabelMapping,
    ) -> Vec<Instruction>;
}

pub trait AssembleGlobal {
    fn to_directive(&self, table: &mut AsmLookupTable) -> DirectiveInst;
}

// pub trait AssembleSections {
//     fn to_inst_sections(
//         &self,
//         table: &AsmLookupTable,
//         mapping: &BlockLabelMapping,
//     ) -> Vec<CodeSection>;
// }

// ToX86 operates on our codegen types; see generate.rs
pub trait ToX86 {
    fn to_x86(&self) -> String;
}

pub trait ToX86Suffixed {
    fn to_x86_suffixed(&self, suffix: InstOpSize) -> String;
}
