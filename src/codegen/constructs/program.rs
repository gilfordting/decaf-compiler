use std::collections::HashSet;

use crate::cfg::builder::CfgBuilder;
use crate::cfg::types::{CfgBlockProcessed, CfgIrControlDroppedError, CfgIrInstruction};
use crate::codegen::traits::{Assemble, AssembleBlock, AssembleGlobal, AssembleProgram, ToX86};
use crate::codegen::types::instructions::{InstOpValue, Instruction};
use crate::codegen::types::labels::{BlockLabelMapping, Label};
use crate::codegen::types::locations::AsmLookupTable;
use crate::codegen::types::program::{CodeBlock, CodeSection, DataSection, Program};
use crate::codegen::types::registers::{ARGUMENT_REGISTERS, NUM_REG_VARS};

// TODO: fix this
impl Assemble for CfgIrControlDroppedError {
    fn to_inst_sequence(
        &self,
        table: &mut AsmLookupTable,
        mapping: &BlockLabelMapping,
    ) -> Vec<Instruction> {
        vec![]
    }
}

// TODO: handle control dropped error
// TODO: handle Exit instruction (is this only in Block 0?)
// Should only be called on blocks that are not global declarations or the exit block?
// returns a codeblock, the number of allocations in the prefix, and a new lookup table
impl AssembleBlock for CfgBlockProcessed {
    fn to_code_block(
        &self,
        table: &mut AsmLookupTable,
        mapping: &BlockLabelMapping,
        num_alloc_cumulative: usize,
    ) -> (CodeBlock, usize, AsmLookupTable, bool) {
        let mut table = table.clone();
        let mut instructions = Vec::new();
        let mut num_alloc = num_alloc_cumulative; // Keep track of number of allocations

        let is_func = self.block_index == self.method_index;

        println!("In block {}", self.block_index);

        if is_func {
            // println!("Block {} is apparently a function", self.block_index);
            // println!("Args: {:?}", self.args);
            // First, perform the pre-call ritual
            instructions.extend(Instruction::pre_call_ritual());
            // TODO: don't actually need?
            // instructions.push(Instruction::Comment(String::from(
            //     "Allocating dummy variable because pre call ritual changes stack",
            // )));
            // table.allocate_dummy_var();
            // TODO: callee-saved registers
        }
        // `args` is empty for blocks not at the top of the method declaration.
        // We need to allocate space on the stack for these as well, because they need to be moved from the registers into the stack.
        let args: Vec<String> = if !is_func {
            vec![]
        } else {
            let mut arg_slots: Vec<(usize, String)> = self
                .args
                .iter()
                .map(|arg| match arg {
                    CfgIrInstruction::AllocateArgument(alloc_arg) => {
                        (alloc_arg.arg_index, alloc_arg.dest.name.clone())
                    }
                    _ => panic!(
                        "Expected AllocateArgument in args section, instead found: {:?}",
                        arg
                    ),
                })
                .collect();

            // Sort by index to ensure correct order
            arg_slots.sort_by_key(|(idx, _)| *idx);

            arg_slots.into_iter().map(|(_, name)| name).collect()
        };

        // Collect variable and array allocations
        let mut local_vars = Vec::new();
        let mut local_arrays = Vec::new();
        for alloc in &self.variable_allocations {
            match alloc {
                CfgIrInstruction::AllocVariable(var_alloc) => {
                    let var_name = var_alloc.variable.name.clone();
                    if !table.has_var_binding(var_name.clone()) {
                        local_vars.push(var_name.clone());
                    }
                }
                CfgIrInstruction::AllocArray(array_alloc) => {
                    let array_name = array_alloc.array.name.clone();
                    if !table.has_var_binding(array_name.clone()) {
                        local_arrays.push((array_name.clone(), array_alloc.size));
                    }
                }
                _ => panic!("Expected allocation instruction, found: {:?}", alloc),
            }
        }

        println!("Args: {:?}", args);
        println!("Local vars: {:?}", local_vars);
        println!("Local arrays: {:?}", local_arrays);

        // Number of variables = #args, #local vars, #sum(array lengths)
        let mut num_vars = args.len()
            + local_vars.len()
            + local_arrays.iter().map(|(_, size)| *size).sum::<usize>();

        // If number of variables is odd, we need to tack on a dummy variable, to make sure the stack is 16-byte aligned
        if num_vars % 2 == 1 {
            instructions.push(Instruction::Comment(String::from(
                "one dummy variable needed for stack alignment",
            )));
            table.allocate_dummy_var();
            num_vars += 1;
            num_alloc += 1;
        }

        // Only bother with stack management if there are a nonzero number of variables
        if num_vars > 0 {
            // Allocate space on the stack, decrementing the stack pointer
            instructions.push(Instruction::Comment(format!(
                "make space on stack for {} variables: {:?}, {:?}, {:?}",
                num_vars, args, local_vars, local_arrays
            )));
            instructions.push(Instruction::alloc_stack_var_space(num_vars));

            // Modify the lookup table: first locations for args, then local vars, then arrays
            table.allocate_vars(args.clone());
            table.allocate_vars(local_vars.clone());
            num_alloc += 2;
            for (name, length) in local_arrays.clone() {
                table.allocate_array(name, length);
                num_alloc += 1;
            }

            // TODO: what if allocate_vars, and allocate_array arguments are empty lists?

            // All argument values must end up on the stack, so we need to explicitly move them
            for (i, arg_name) in args.iter().enumerate() {
                if i < ARGUMENT_REGISTERS.len() {
                    // Move arguments from the first 6 registers to their stack locations
                    instructions.extend(Instruction::move_sequence(
                        InstOpValue::make_register(ARGUMENT_REGISTERS[i]),
                        table.get_num_var_location(arg_name.clone()),
                    ));
                } else {
                    // Arguments beyond the 6th were pushed onto the stack, with the first one topmost; must read from *original* stack position and move to new allocated position
                    let num_stack_args = args.len() - NUM_REG_VARS;
                    let stack_arg_index = i - NUM_REG_VARS;

                    // TODO past Phase 3: get rid of 8
                    let base_offset_bytes = (num_vars * 8) as i32; // This is how much the stack pointer was decremented by, so we need to add this back to get to the base frame before stack space allocation
                    let arg_offset = (num_stack_args - 1) - stack_arg_index; // the 0th stack argument has the greatest offset, since the stack grows top down

                    // We add 3 to arg_offset because:
                    // the function args were passed in, and then `call` and pre-call ritual added another 16 bytes
                    // and then if there were an odd number of function arguments, we know we pushed another dummy variable on
                    let extra_offset = 2 + if args.len() % 2 == 1 { 1 } else { 0 };
                    let arg_offset_bytes = ((arg_offset + extra_offset) * 8) as i32;

                    let source =
                        InstOpValue::make_stack_variable(base_offset_bytes + arg_offset_bytes);
                    let dest = table.get_num_var_location(arg_name.clone());
                    instructions.extend(Instruction::move_sequence(source, dest));
                }
            }
            // For each variable, print out the location the table returns; do this for args, local_vars, local_arrays (base address)
            instructions.push(Instruction::Comment(format!(
                "variable locations: args={:?}, locals={:?}, arrays={:?}",
                args.iter()
                    .map(|arg| (arg, table.get_num_var_location(arg.clone()).to_x86()))
                    .collect::<Vec<_>>(),
                local_vars
                    .iter()
                    .map(|var| (var, table.get_num_var_location(var.clone()).to_x86()))
                    .collect::<Vec<_>>(),
                local_arrays
                    .iter()
                    .map(|(name, _)| (name, table.get_num_var_location(name.clone()).to_x86()))
                    .collect::<Vec<_>>()
            )));
        }

        // Now we iterate over all instructions and aggregate instructions!
        let mut return_found = false;
        let mut void_return = false;
        for inst in self.instructions.iter() {
            instructions.extend(match inst {
                // Variables
                CfgIrInstruction::Assign(assign) => assign.to_inst_sequence(&mut table, mapping),
                CfgIrInstruction::ArrayRead(array_read) => {
                    array_read.to_inst_sequence(&mut table, mapping)
                }
                CfgIrInstruction::ArrayWrite(array_write) => {
                    array_write.to_inst_sequence(&mut table, mapping)
                }
                // Operations
                CfgIrInstruction::BinaryOp(binary_op) => binary_op.to_inst_sequence(&mut table, mapping),
                CfgIrInstruction::Cast(cast) => cast.to_inst_sequence(&mut table, mapping),
                // Function calls
                CfgIrInstruction::Import(import) => import.to_inst_sequence(&mut table, mapping),
                CfgIrInstruction::Call(call) => call.to_inst_sequence(&mut table, mapping),
                //  Control flow
                CfgIrInstruction::Jump(jump) => jump.to_inst_sequence(&mut table, mapping),
                CfgIrInstruction::JumpConditional(jump_cond) => jump_cond.to_inst_sequence(&mut table, mapping),
                // Errors
                CfgIrInstruction::ControlDroppedError(error) => error.to_inst_sequence(&mut table, mapping),
                // Exit block
                // TODO: fix this?
                CfgIrInstruction::Exit => {
                    break;
                }
                CfgIrInstruction::StringAssign(_) => {
                    panic!("should not have a string allocation in `instructions` for a non-global block, disallowed")
                }
                CfgIrInstruction::AllocVariable(_) => {
                    panic!("should not have a variable allocation in `instructions` for a non-global block; separate into `variable_allocations`")
                }
                CfgIrInstruction::AllocArray(_) => {
                    panic!("should not have an array allocation in `instructions` for a non-global block; separate into `variable_allocations`")
                }
                CfgIrInstruction::AllocateArgument(_) => {
                    panic!("should not have an argument allocation in `instructions` for a non-global block; ; separate into `args`")
                }
                // Return is special
                CfgIrInstruction::Return(ret) => {
                    return_found = true;
                    void_return = ret.value.is_none();
                    ret.to_inst_sequence(&mut table, mapping)
                }
            });
            // Start cleanup
            if return_found {
                break;
            }
        }

        // TODO: what if we don't finish processing all but we hit a return statement?

        // If we're returning from a function, there are some extra steps
        if return_found {
            // Restore the stack pointer
            let mut total_num_vars = 0;
            for _ in 0..num_alloc {
                total_num_vars += table.deallocate_latest();
            }
            if total_num_vars > 0 {
                // Once all instructions have been processed, restore stack pointer
                instructions.push(Instruction::dealloc_stack_var_space(total_num_vars));
            }
            // void main() must store $0 in %rax, according to C convention
            // here, we also don't need to deallocate dummies because we were called by an external source; we need to deallocate the first one because of the precall ritual, but `call` was external and we did not see it
            if void_return && self.method_name == "main" {
                instructions.push(Instruction::Comment(String::from(
                    "C convention: main must return 0",
                )));
                instructions.push(Instruction::zero_rax());
            }
            // TODO: restore caller-saved
            instructions.extend(Instruction::post_call_ritual());
            instructions.push(Instruction::func_return());
            // TODO: is this right?
            // got rid of precall ritual one, so yeah
            // instructions.push(Instruction::Comment(String::from(
            //     "Deallocating one dummy variables because post call ritual changes stack",
            // )));
            // let num_dealloc_1 = table.deallocate_latest(); // deallocate when popq
            // instructions.push(Instruction::Comment(format!(
            //     "Deallocating one variable groups of size {}",
            //     num_dealloc_1
            // )));

            // TODO: we don't actually need to do this, because we got rid of the one for `call`
            // If not main method, we also deallocate another one
            // if !(void_return && self.method_name == "main") {
            //     instructions.push(Instruction::Comment(String::from(
            //         "Deallocating another dummy variable because of what `call` did to stack",
            //     )));
            //     let num_dealloc_2 = table.deallocate_latest(); // deallocate when ret
            //     instructions.push(Instruction::Comment(format!(
            //         "Deallocating another variable group of size {}",
            //         num_dealloc_2
            //     )));
            // }
        }
        (
            CodeBlock {
                // label: mapping.get_label(self.method_index),
                label: Label {
                    name: if self.block_index == self.method_index {
                        self.method_name.clone()
                    } else {
                        format!("{}_{}", self.method_name, self.block_index)
                    },
                },
                body: instructions,
            },
            num_alloc, // TODO: sussed out
            table,
            return_found, // TODO: this is a band-aid fix for return statements going to non-exit block
        )
    }
}

impl AssembleProgram for CfgBuilder {
    fn gen_data_section(&self, table: &mut AsmLookupTable) -> DataSection {
        // println!("Generating data section");
        let first_block = &self.processed_blocks[&1];
        let mut defs = Vec::new();
        for instruction in &first_block.instructions {
            // println!("{:?}", instruction);
            defs.push(match instruction {
                CfgIrInstruction::StringAssign(assign) => assign.to_directive(table),
                CfgIrInstruction::AllocVariable(alloc) => alloc.to_directive(table),
                CfgIrInstruction::AllocArray(alloc) => alloc.to_directive(table),
                _ => continue,
            });
        }
        DataSection { defs }
    }

    fn gen_code_section(
        &self,
        table: &mut AsmLookupTable,
        mapping: &BlockLabelMapping,
    ) -> CodeSection {
        let mut blocks = Vec::new();
        // Print method names and traverse blocks in BFS order for each method
        for (method_name, start_block_index) in &self.method_ordered_list {
            // println!("Processing method: {}", method_name);

            // BFS queue starting from method's entry block
            let table_clone = table.clone();
            let mut queue: Vec<(usize, usize, AsmLookupTable)> =
                vec![(*start_block_index, 0, table_clone)];
            let mut visited = HashSet::new();

            while let Some((current_index, num_alloc_cumulative, table)) = queue.pop() {
                // Skip if already visited or if it's the exit block
                if !visited.insert(current_index) || current_index == 0 {
                    continue;
                }

                // Get current block and process it
                if let Some(block) = self.processed_blocks.get(&current_index) {
                    // println!(
                    //     "Got to block {} in method {} ({}), which has name {}",
                    //     current_index, method_name, block.method_index, block.method_name
                    // );
                    // println!("Bindings before to_code_block(): {:?}", table.all_vars());
                    let (current_block, num_alloc_next, next_table, done) =
                        block.to_code_block(&mut table.clone(), mapping, num_alloc_cumulative);
                    // println!("Bindings after: {:?}", table.all_vars());

                    blocks.push(current_block);
                    // Add next blocks to queue if they exist
                    if done {
                        continue;
                    }
                    queue.push((
                        block.next_true_block_index,
                        num_alloc_next,
                        next_table.clone(),
                    ));
                    if let Some(false_block) = block.next_false_block_index {
                        queue.push((false_block, num_alloc_next, next_table.clone()));
                    }
                }
            }
        }

        CodeSection { blocks }
    }

    fn to_program(&self) -> Program {
        let mut table = AsmLookupTable::new();
        let mapping = BlockLabelMapping::new(&self.processed_blocks);

        Program {
            data: self.gen_data_section(&mut table),
            code: self.gen_code_section(&mut table, &mapping),
        }
    }
}

// old code down here
// // Generates the method body from CFG blocks
// pub fn generate_method_body(
//     method_name: String,
//     processed_blocks: Vec<CfgBlockProcessed>,
//     method_ordered_list: Vec<(String, usize)>,
//     method_allocations: Vec<CfgInstruction>,
//     mapping: &BlockLabelMapping,
//     table: &mut AsmLookupTable,
// ) -> MethodBody {
//     // Look at allocations and add to AsmLookupTable, also add instruction that decrements stack pointer by that amount*8 aligned to 16 bytes
//     // Then, iterate through all blocks and convert each to a CodeBlock
//     let mut mem_allocated = 0;
//     for allocInstruction in method_allocations {
//         match allocInstruction {
//             CfgIrInstruction::AllocVariable(alloc) {
//                 variable_location = Location::make_variable(&mem_allocated);
//                 table.locations.insert(variable_location);
//                 mem_allocated += 8;
//             },
//             CfgIrInstruction::AllocArray(alloc) {
//                 variable_location = Location::make_variable(&mem_allocated);
//                 table.locations.insert(variable_location);
//                 mem_allocated += alloc.size * 8;
//             },
//             CfgIrInstruction::AllocateArgument(alloc) {
//                 variable_locaton = Location::make_variable(&mem_allocated);
//                 table.locations.insert(variable_location);
//                 mem_allocated += 8;
//             }
//         }
//     }
//     let mut first_section = Vec::new();
//     // TODO: add instruction moving stack pointer down by mem_allocated...
//     // then add it to first_section
//     let decrement_stack_pointer_instruction = decrement_stack_pointer(mem_allocated);
//     first_section.push(decrement_stack_pointer_instruction);
//     for allocInstruction in method_allocations {
//         match allocInstruction {
//             CfgIrInstruction::AllocateArgument(alloc) {
//                 // based on the index of the argument, move from the right register (if argument 0-5), or from the
//                 // stack (argument 6+)
//                 if alloc.arg_index < 6 {
//                     let load_instruction = Instruction::DataMovement{
//                         suffix: InstOpSize::QuadWord,
//                         inst: DataMoveInst{

//                         }
//                     }
//                 } else {

//                 }
//             },
//             _ => {}
//         }
//     }

//     // load variables from callee saved things to stack
//     for
//     // pub struct MethodBody {
//     //     pub label: Label,
//     //     pub first_section: Vec<Instruction>, // pre-call ritual, moving registers to stack, variable allocation, callee-saved registers, as well as any other lines of code that come right after method name
//     //     pub extra_blocks: Vec<CodeBlock>, // extra blocks with specific labels that need to be jumped to
//     //     pub cleanup: Vec<Instruction>, // post-call ritual, restore callee-saved registers, return with `ret` (and put value in %rax, if needed)
//     // }

//     for processed_block in processed_blocks {

//     }
//     // Method structure:
//     //
// }

// // Generates a CodeSection from a collection of method bodies
// pub fn generate_code_section(
//     processed_blocks: BTreeMap<usize, CfgBlockProcessed>,
//     method_ordered_list: Vec<(String, usize)>,
//     mapping: &BlockLabelMapping,
// ) -> CodeSection {
//     // Iterate through all blocks and convert them to MethodBody
//     // Create CodeSection with methods and main
//     let mut methods = Vec::new();
//     let main_body = generate_method_body("main", processed_blocks, method_ordered_list, mapping, table);
//     for (method_name, method_index) in method_ordered_list {
//         if method_name == "main" {
//             continue;
//         }
//         let method_body = generate_method_body(method_name, processed_blocks, method_ordered_list, mapping, table);
//         methods.push(method_body);
//     }
//     CodeSection {
//         methods: methods,
//         main: main_body,
//     }
// }
