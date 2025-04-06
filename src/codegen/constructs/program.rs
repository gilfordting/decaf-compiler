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
    // Use AsmLookupTable to get the location of the instruction even for assigns
}

// Generates the method body from CFG blocks
pub fn generate_method_body(
    method_name: String
    processed_blocks: Vec<CfgBlockProcessed>,
    method_ordered_list: Vec<(String, usize)>,
    method_allocations: Vec<CfgInstruction>,
    mapping: &BlockLabelMapping,
    table: &mut AsmLookupTable,
) -> MethodBody {
    // Look at allocations and add to AsmLookupTable, also add instruction that decrements stack pointer by that amount*8 aligned to 16 bytes
    // Then, iterate through all blocks and convert each to a CodeBlock
    let mut mem_allocated = 0;
    for allocInstruction in method_allocations {
        match allocInstruction {
            CfgIrInstruction::AllocVariable(alloc) {
                variable_location = Location::make_variable(&mem_allocated);
                table.locations.insert(variable_location);
                mem_allocated += 8;
            },
            CfgIrInstruction::AllocArray(alloc) {
                variable_location = Location::make_variable(&mem_allocated);
                table.locations.insert(variable_location);
                mem_allocated += alloc.size * 8;
            },
            CfgIrInstruction::AllocateArgument(alloc) {
                variable_locaton = Location::make_variable(&mem_allocated);
                table.locations.insert(variable_location);
                mem_allocated += 8;
            }
        }
    }
    let mut first_section = Vec::new();
    // TODO: add instruction moving stack pointer down by mem_allocated...
    // then add it to first_section
    let decrement_stack_pointer_instruction = decrement_stack_pointer(mem_allocated);
    first_section.push(decrement_stack_pointer_instruction);
    for allocInstruction in method_allocations {
        match allocInstruction {
            CfgIrInstruction::AllocateArgument(alloc) {
                // based on the index of the argument, move from the right register (if argument 0-5), or from the
                // stack (argument 6+)
                if alloc.arg_index < 6 {
                    let load_instruction = Instruction::DataMovement{
                        suffix: InstOpSize::QuadWord,
                        inst: DataMoveInst{
                            
                        }
                    }
                } else {

                }
            },
            _ => {}
        }
    }
    

    // load variables from callee saved things to stack
    for 
    // pub struct MethodBody {
    //     pub label: Label,
    //     pub first_section: Vec<Instruction>, // pre-call ritual, moving registers to stack, variable allocation, callee-saved registers, as well as any other lines of code that come right after method name
    //     pub extra_blocks: Vec<CodeBlock>, // extra blocks with specific labels that need to be jumped to
    //     pub cleanup: Vec<Instruction>, // post-call ritual, restore callee-saved registers, return with `ret` (and put value in %rax, if needed)
    // }

    for processed_block in processed_blocks {
        
    }
    // Method structure:
    // 
}

// Generates a CodeSection from a collection of method bodies
pub fn generate_code_section(
    processed_blocks: BTreeMap<usize, CfgBlockProcessed>,
    method_ordered_list: Vec<(String, usize)>,
    mapping: &BlockLabelMapping,
) -> CodeSection {
    // Iterate through all blocks and convert them to MethodBody
    // Create CodeSection with methods and main
    let mut methods = Vec::new();
    let main_body = generate_method_body("main", processed_blocks, method_ordered_list, mapping, table);
    for (method_name, method_index) in method_ordered_list {
        if method_name == "main" {
            continue;
        }
        let method_body = generate_method_body(method_name, processed_blocks, method_ordered_list, mapping, table);
        methods.push(method_body);
    }
    CodeSection {
        methods: methods,
        main: main_body,
    }
}

// Generates a DataSection from global data
pub fn generate_data_section(block1: &CfgBlock, table: &mut AsmLookupTable) -> DataSection {
    // Iterate through block1 and collect all string assignments
    // Create DataSection with directives
    let mut directives = Vec::new();
    for instruction in &block1.instructions {
        instruction.to_directive(table);
    }
    DataSection {
        defs: directives,
    }
}

// Generates a complete Program from CFG blocks
pub fn generate_program(
    pub blocks: BTreeMap<usize, CfgBlock>,
    pub processed_blocks: BTreeMap<usize, CfgBlockProcessed>,
    pub methods: HashMap<String, (usize, CfgIrMethodInformation)>,
    pub method_ordered_list: Vec<(String, usize)>,
) -> Program {
    // Make BlockLabelMapping and AsmLookupTable
    // Generate DataSection
    // Generate CodeSectio
    // Create Program
    let mapping = BlockLabelMapping::new(&processed_blocks);
    let table = AsmLookupTable::new();
    let data_section = generate_data_section(&processed_blocks[1], &mut table);
    let code_section = generate_code_section(&processed_blocks, &method_ordered_list, &mapping, &mut table);
    Program {
        data: data_section,
        code: code_section,
    }
}

fn decrement_stack_pointer(mem_allocated: usize) -> Instruction {
    Instruction::ArithOp {
        suffix: InstOpSize::QuadWord,
        inst: ArithOpInst::Binary {
            op: BinaryOp::Subtract,
            source: InstOpValue::Constant(Immediate { value: mem_allocated as i32 }),
            dest: Location::Register(Register::make(RegisterId::Rsp)),
        },
    }
}

fn increment_stack_pointer(mem_allocated: usize) -> Instruction {
    Instruction::ArithOp {
        suffix: InstOpSize::QuadWord,
        inst: ArithOpInst::Binary {
            op: BinaryOp::Add,
            source: InstOpValue::Constant(Immediate { value: mem_allocated as i32 }),
            dest: Location::Register(Register::make(RegisterId::Rsp)),
        },
    }
}