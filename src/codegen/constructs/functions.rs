use std::collections::HashMap;

use crate::codegen::types::labels::Label;
use crate::codegen::types::locations::{Location, StackManager};
use crate::codegen::types::registers::CALLER_SAVED_REGISTERS;
use crate::regalloc::types::{SsaRegValue, SsaRegVariable};

use super::super::types::instructions::{InstOpValue, Instruction};
use super::super::types::registers::ARGUMENT_REGISTERS;

pub fn assemble_method_call(
    table: &mut StackManager,
    dest: Option<SsaRegVariable>,
    method_name: String,
    method_index: Option<usize>, // None when method is `main`?
    args: Vec<SsaRegValue>,
) -> Vec<Instruction> {
    println!(" assembling method call! method_name: {}", method_name);
    let mut instructions = Vec::new();
    let func_label = Label {
        name: if let Some(idx) = method_index {
            format!("{}_{}", method_name, idx)
        } else {
            method_name
        },
    };

    // ------ Caller-saved registers ------
    // Just save all the registers to the stack, do the function call stuff, and restore all of them.
    instructions.push(Instruction::Comment(String::from(
        "save caller-saved registers to the stack",
    )));
    // There's an edge case here: what do we do if, for example, x needs to go in the first argument register, but it's clobbered by another argument register?
    // Specifically, x is the first argument. But right now, it's stored in %rcx or something.

    // As we go through and push our caller-saved registers to the stack, we also need to check if they interfere with any of our method's arguments.
    // The solution: for these variables, just load them from the stack into the necessary register.
    let mut arg_regs_in_use = HashMap::new();
    // We need to gather information that is usable when we actually push caller-saved registers to the stack.
    // We'll keep a mapping of register ID to variable name. So when we push to the stack, we can distinguish between just a regular push and a legitimate saving of a variable that's clobbered.
    for arg in args.clone() {
        match arg {
            SsaRegValue::Variable(var) => {
                if let Some(id) = var.dest_reg {
                    if id.is_caller_saved() {
                        arg_regs_in_use.insert(id, var.ssa_var);
                    }
                }
            }
            SsaRegValue::Literal(_) => {}
        }
    }
    // After calculating this, we push caller-saved registers to the stack.
    println!(
        " pushing caller-saved registers to the stack! arg_regs_in_use: {:?}",
        arg_regs_in_use
    );
    for id in CALLER_SAVED_REGISTERS {
        instructions.push(Instruction::stack_push_reg(id));
        if let Some(var) = arg_regs_in_use.get(&id) {
            table.allocate_var(var.clone()); // for looking up the location of the variable later
        } else {
            table.allocate_dummy_var();
        }
    }
    // There are 9 caller-saved registers.
    if CALLER_SAVED_REGISTERS.len() % 2 == 1 {
        instructions.push(Instruction::push_stack_dummy());
        table.allocate_dummy_var();
    }
    println!(" done pushing caller-saved registers to the stack!");
    // ------ Function arguments ------

    // Because all argument registers are caller-saved, our function arguments are *already* on the stack.
    // we can just retrieve them as we see fit.
    instructions.push(Instruction::Comment(String::from(
        "moving function arguments to registers",
    )));
    // If we are going to push to the stack an odd number of times, we should push a dummy variable first.
    // This maintains stack pointer alignment. We should do it first, not last.
    let mut num_stack_pushes = 0;
    if args.clone().len() % 2 == 1 && args.clone().len() > ARGUMENT_REGISTERS.len() {
        instructions.push(Instruction::push_stack_dummy());
        table.allocate_dummy_var();
        num_stack_pushes += 1;
    }

    for (arg_num, arg) in args.clone().iter().enumerate() {
        if arg_num < ARGUMENT_REGISTERS.len() {
            // Store in registers
            match arg {
                SsaRegValue::Variable(var) => {
                    // If this variable was moved to the stack because its register was caller-saved,
                    // load from the stack location instead of the register
                    if let Some(id) = var.dest_reg {
                        if CALLER_SAVED_REGISTERS.contains(&id) {
                            println!(" moving variable that was saved in caller-saved register to arg register! var: {:?}", var);
                            let stack_loc = table.get_num_var_location(var.ssa_var.clone());
                            instructions.push(Instruction::move_to_arg_reg(
                                InstOpValue::Writable(stack_loc),
                                arg_num,
                            ));
                        } else {
                            instructions.push(Instruction::move_to_arg_reg(
                                InstOpValue::make_register(id),
                                arg_num,
                            ));
                        }
                    } else {
                        // Check if this is a string variable
                        if table.is_string(var.ssa_var.clone()) {
                            println!(" moving string to arg register! var: {:?}", var);
                            let loc = table.get_string_var_location(var.ssa_var.clone());
                            instructions.push(Instruction::load_string_arg_reg(loc, arg_num));
                        } else {
                            println!(" moving variable to arg register! var: {:?}", var);
                            let loc = table.get_num_var_location(var.ssa_var.clone());
                            instructions.push(Instruction::move_to_arg_reg(
                                InstOpValue::Writable(loc),
                                arg_num,
                            ));
                        }
                    }
                }
                SsaRegValue::Literal(lit) => {
                    let imm = lit.to_immediate();
                    instructions.push(Instruction::move_to_arg_reg(
                        InstOpValue::Constant(imm),
                        arg_num,
                    ))
                }
            }
            continue;
        }
        // Store on the stack.
        match arg {
            SsaRegValue::Variable(var) => {
                // If this variable was moved to the stack because its register was caller-saved,
                // load from the stack location instead of the register
                if let Some(id) = var.dest_reg {
                    if CALLER_SAVED_REGISTERS.contains(&id) {
                        // Move stack location to scratch1, and push it to the stack
                        let stack_loc = table.get_num_var_location(var.ssa_var.clone());
                        instructions.push(Instruction::make_mov(
                            InstOpValue::Writable(stack_loc),
                            Location::make_scratch1(),
                        ));
                        instructions.push(Instruction::stack_push(InstOpValue::make_scratch1()));
                    } else {
                        // Otherwise, just push the register
                        instructions.push(Instruction::stack_push_reg(id));
                    }
                } else {
                    // Load either a string variable or numerical variable into scratch1
                    if table.is_string(var.ssa_var.clone()) {
                        let loc = table.get_string_var_location(var.ssa_var.clone());
                        instructions.push(Instruction::load_string(loc, Location::make_scratch1()));
                    } else {
                        let loc = table.get_num_var_location(var.ssa_var.clone());
                        instructions.push(Instruction::make_mov(
                            InstOpValue::Writable(loc),
                            Location::make_scratch1(),
                        ));
                    }
                    // Then push it to the stack
                    instructions.push(Instruction::stack_push(InstOpValue::make_scratch1()));
                }
            }
            SsaRegValue::Literal(lit) => {
                let imm = lit.to_immediate();
                instructions.push(Instruction::stack_push(InstOpValue::Constant(imm)));
            }
        }
        table.allocate_dummy_var(); // if pushed to stack, update table
        num_stack_pushes += 1;
    }

    // ----- Function calling -----
    // If we are using printf, we need to move 0 into %rax.
    if func_label.name.clone() == "printf" {
        instructions.push(Instruction::zero_rax())
    }
    // Call the function!
    instructions.push(Instruction::call_func(func_label.clone()));

    // ------ Cleaning up ------

    // The called function will reset the stack pointer to be what it was right before the `call` instruction. But before we do anything, we need to get rid of all of the stack space from pushing arguments onto the stack.
    instructions.push(Instruction::Comment(String::from(
        "restoring stack pointer to before pushing function arguments on stack",
    )));

    // And then update the stack pointer next
    instructions.push(Instruction::dealloc_stack_var_space(num_stack_pushes));
    // And update our table.
    for _ in 0..num_stack_pushes {
        table.deallocate_latest();
    }

    // Use the return value; move from %rax to destination location.
    // %rax will get overwritten if we just naively restore caller-saved registers first.
    // But this destination location might be a caller-saved register as well -- we should restore the caller-saved register and then overwrite it with our new value.
    // So in the interim, let's use a scratch register that isn't caller-saved.
    // This is scratch3.

    if dest.is_some() {
        instructions.push(Instruction::make_mov(
            InstOpValue::make_rax(),
            Location::make_scratch3(),
        ))
    }

    // ----- Restoring caller-saved registers -----
    instructions.push(Instruction::Comment(
        "restoring caller-saved registers".to_string(),
    ));
    // Pop in opposite order.
    for id in CALLER_SAVED_REGISTERS.iter().rev() {
        instructions.push(Instruction::stack_pop(Location::make_register(*id)));
        table.deallocate_latest();
    }

    // If we pushed an odd number of registers, we need to pop the dummy variable
    // to maintain stack alignment
    if CALLER_SAVED_REGISTERS.len() % 2 == 1 {
        instructions.push(Instruction::dealloc_stack_var_space(1));
        table.deallocate_latest();
    }

    // Now move scratch3 to the return location, if it exists.
    if let Some(var) = dest {
        if let Some(id) = var.dest_reg {
            instructions.push(Instruction::make_mov(
                InstOpValue::make_scratch3(),
                Location::make_register(id),
            ));
        } else {
            let loc = table.get_num_var_location(var.ssa_var);
            instructions.push(Instruction::make_mov(InstOpValue::make_scratch3(), loc))
        }
    }
    println!(" done assembling method call!");
    instructions
}

// Generates a sequence of x86 instructions that correspond to a function call.
// Places the first 6 integer/pointer parameters in registers %rdi, %rsi, %rdx, %rcx, %r8, %r9; other parameters are pushed onto the stack.
// Will save and restore the registers specified in `regs_to_save`. These must all be caller-saved registers.
// Moves the return value to `dest_location`.

// Before this function, the stack pointer must be 16-byte aligned. Guaranteed to return back to the original stack pointer after this.

// // TODO: figure out how to deal with moving one list of registers to the next
// // Function calls: all we have to do is move the arguments in the right place and call the function.
// fn function_caller_sequence(
//     table: &mut StackManager,
//     func_label: Label,
//     dest: Option<SsaRegVariable>,
//     args: Vec<MethodCallArg>,
// ) -> Vec<Instruction> {
//     let mut instructions = Vec::new();
//     // Move arguments into their respective places (registers or stack).
//     // TODO past phase 3: check if already in the right place (i.e. don't move %rax to %rax)
//     // this can be done with peephole?

//     // Function call needs to use ARGUMENT_REGISTERS.
//     // So take our current ones, and just put them onto the stack.
//     for id in ARGUMENT_REGISTERS {}

//     // Store function arguments in registers and stack
//     // If we store stuff on the stack, record how many times we pushed.
//     let mut stack_pushes = Vec::new();
//     for (i, arg) in args.iter().enumerate() {
//         if i < ARGUMENT_REGISTERS.len() {
//             if i == 0 {
//                 instructions.push(Instruction::Comment(format!(
//                     "storing {} function arguments in registers",
//                     args.len().min(ARGUMENT_REGISTERS.len())
//                 )));
//             }
//             // Move variables/immediates into argument registers
//             instructions.push(match arg {
//                 MethodCallArg::Literal(imm) => {
//                     Instruction::move_to_arg_reg(InstOpValue::Constant(*imm), i)
//                 }
//                 MethodCallArg::Variable(var) => {
//                     if table.is_string(var.clone()) {
//                         let string_loc = table.get_string_var_location(var.clone());
//                         Instruction::load_string_arg_reg(string_loc, i)
//                     } else {
//                         let var_loc = table.get_num_var_location(var.clone());
//                         Instruction::move_to_arg_reg(InstOpValue::Writable(var_loc.clone()), i)
//                     }
//                 }
//             });
//             continue;
//         }
//         if i == args.len() - 1 {
//             instructions.push(Instruction::Comment(format!(
//                 "storing {} function arguments on stack",
//                 args.len() - ARGUMENT_REGISTERS.len()
//             )));
//         }
//         // If we have more than 6 arguments, we push them to the stack in REVERSE order.
//         stack_pushes.push(arg.clone());
//     }

//     // Whenever we push onto the stack, we need to allocate a dummy var in the table; this keeps our memory locations consistent with the stack pointer changes from `push` instructions.

//     // If we have an odd number of extra stack pushes, we need to push 0 for stack pointer alignment reasons. We need to do this *first* (the called function accesses arguments from the top of the stack going down).
//     let mut num_stack_pushes = stack_pushes.len();
//     if stack_pushes.len() % 2 == 1 {
//         instructions.push(Instruction::push_stack_dummy());
//         table.allocate_dummy_var();
//         num_stack_pushes += 1;
//     }
//     for arg in stack_pushes.iter().rev() {
//         instructions.extend(match arg {
//             MethodCallArg::Literal(imm) => {
//                 vec![Instruction::stack_push(InstOpValue::Constant(*imm))]
//             }
//             MethodCallArg::Variable(var_name) => {
//                 if table.is_string(var_name.clone()) {
//                     let string_loc = table.get_string_var_location(var_name.clone());
//                     Instruction::push_string_stack(string_loc)
//                 } else {
//                     let var_loc = table.get_num_var_location(var_name.clone());
//                     vec![Instruction::stack_push_from_loc(var_loc)]
//                 }
//             }
//         });
//         table.allocate_dummy_var();
//     }

//     // If we are using printf, we need to move 0 into %rax.
//     if func_label.name.clone() == "printf" {
//         instructions.push(Instruction::zero_rax())
//     }

//     // Call the function!
//     instructions.push(Instruction::call_func(func_label.clone()));

//     // The called function will reset the stack pointer to be what it was right before the `call` instruction. But before we do anything, we need to get rid of all of the stack space from pushing arguments onto the stack.
//     // TODO: extra instruction when num_stack_pushes = 0
//     instructions.push(Instruction::Comment(String::from(
//         "restoring stack pointer to before pushing function arguments on stack",
//     )));
//     // Update the table
//     for _ in 0..num_stack_pushes {
//         table.deallocate_latest();
//     }
//     // And then update the stack pointer
//     instructions.push(Instruction::dealloc_stack_var_space(num_stack_pushes));

//     // Use the return value; move from %rax to destination location
//     if let Some(loc) = dest_location {
//         instructions.push(Instruction::reg_to_location(RegisterId::Rax, loc));
//     }

//     // Restore our caller-saved registers. We need to pop in *opposite* order.
//     for reg_id in regs_to_save.iter().rev() {
//         instructions.push(Instruction::stack_pop(Location::make_register(*reg_id)));
//     }

//     instructions
// }
