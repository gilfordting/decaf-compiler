use std::collections::HashMap;

use crate::{
    codegen::types::instructions::Instruction, ir::types::IrComparisonOp,
    regalloc::types::SsaRegVariable,
};

use super::types::{
    instructions::{DirectiveInst, InstOpSize},
    locations::StackManager,
    program::{AssemblyProgram, CodeBlock, CodeSection, DataSection},
};

// Assemble operates on CfgIr types, turning them into useful datatypes that can be turned into x86 instructions.
pub trait Assemble {
    fn to_inst_sequence(
        &self,
        table: &mut StackManager,
        method_entries: HashMap<String, usize>,
        block_conditional: Option<(SsaRegVariable, Option<IrComparisonOp>)>,
    ) -> Vec<Instruction>;
}

pub trait AssembleGlobal {
    fn to_directive(&self, table: &mut StackManager) -> DirectiveInst;
}

pub trait AssembleBlock {
    fn to_code_block(
        &self,
        table: StackManager,
        node_index: usize,
        method_entries: HashMap<String, usize>,
    ) -> (CodeBlock, StackManager, bool, Option<String>);
}

pub trait AssembleProgram {
    fn gen_data_section(&self) -> (DataSection, StackManager);
    // returns the dropped methods
    fn gen_code_section(&self, table: StackManager) -> (CodeSection, Vec<String>);
    fn to_program(&self) -> AssemblyProgram;
}

// ToX86 operates on our codegen types; see generate.rs
pub trait ToX86 {
    fn to_x86(&self) -> String;
}

pub trait ToX86Suffixed {
    fn to_x86_suffixed(&self, suffix: InstOpSize) -> String;
}
