use crate::cfg::types::{CfgBlock, CfgBlockProcessed, CfgIrInstruction, CfgIrMethodInformation};
use crate::codegen::traits::{Assemble, AssembleGlobal};
use crate::codegen::types::instructions::{DataMoveInst, DirectiveInst, InstOpSize, InstOpValue, Instruction, JumpTarget, ProcCallInst};
use crate::codegen::types::labels::{BlockLabelMapping, Label};
use crate::codegen::types::locations::{AsmLookupTable, Location};
use crate::codegen::types::program::{CodeBlock, CodeSection, DataSection, MethodBody, Program};
use crate::codegen::types::registers::{Register, RegisterId, RegisterSize};
use std::collections::{HashMap, HashSet};

pub fn cfg_block_to_code_block(
    block: &CfgBlock,
    table: &AsmLookupTable,
    mapping: &BlockLabelMapping,
) -> CodeBlock {
    // Convert each instruction in the block to an Instruction except for alloc instructions
}

// Generates the method body from CFG blocks
pub fn generate_method_body(
    method_blocks: &[CfgBlock],
    method_info: &CfgIrMethodInformation,
    table: &AsmLookupTable,
    mapping: &BlockLabelMapping,
) -> MethodBody {
    // Iterate through all code blocks and count total number of allocs, add instruction that decrements stack pointer by that amount*8 aligned to 16 bytes
    // Then, iterate through all blocks and convert each to a CodeBlock
}

// Generates a CodeSection from a collection of method bodies
pub fn generate_code_section(
    blocks: &[CfgBlock],
    method_ordered_list: &[(String, usize)],
    table: &mut AsmLookupTable,
    mapping: &BlockLabelMapping,
) -> CodeSection {
    // Iterate through all method bodies and convert them to MethodBody
    // Create CodeSection with methods and main
}

// Generates a DataSection from global data
pub fn generate_data_section(block1: &CfgBlock, table: &mut AsmLookupTable, mapping: &BlockLabelMapping) -> DataSection {
    // Iterate through block1 and collect all string assignments
    // Create DataSection with directives
}

/// Generates a complete Program from CFG blocks
pub fn generate_program(
    pub blocks: BTreeMap<usize, CfgBlock>,
    pub processed_blocks: BTreeMap<usize, CfgBlockProcessed>,
    pub methods: HashMap<String, (usize, CfgIrMethodInformation)>,
    pub method_ordered_list: Vec<(String, usize)>,
) -> Program {
    // Make AsmLookupTable and BlockLabelMapping
    // Generate DataSection
    // Generate CodeSection
    // Create Program
}