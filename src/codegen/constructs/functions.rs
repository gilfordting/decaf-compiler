use crate::codegen::types::immediates::Immediate;
use crate::codegen::types::labels::Label;
use crate::codegen::types::locations::{Location, StackManager};
use crate::codegen::types::registers::CALLER_SAVED_REGISTERS;
use crate::regalloc::types::{SsaRegValue, SsaRegVariable};

use super::super::types::instructions::{InstOpValue, Instruction};
use super::super::types::registers::ARGUMENT_REGISTERS;

#[derive(Debug, Clone)]
enum MethodCallArg {
    Variable(SsaRegVariable),
    Literal(Immediate),
}

pub fn assemble_method_call(
    table: &mut StackManager,
    dest: Option<SsaRegVariable>,
    method_name: String,
    method_index: Option<usize>, // None when method is `main`?
    args: Vec<SsaRegValue>,
) -> Vec<Instruction> {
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
    // TODO: change to not be so wasteful?
    instructions.push(Instruction::Comment(String::from(
        "save caller-saved registers",
    )));
    // All the caller-saved registers are also used for function arguments! and returns
    let mut clobbered_vars = Vec::new();
    for id in CALLER_SAVED_REGISTERS {
        instructions.push(Instruction::stack_push_reg(id));
        table.allocate_pushed_vars(1);
        // Also, if this id is used by any of the arguments -- like let's say variable x is in %rsi, but we have func(x) and x needs to go in %rdi.
        // Then we can just make sure that x's identifier goes in the table, and when we load in the args, we'll take the memory location from the table instead.
        for arg in args.clone() {
            if let SsaRegValue::Variable(var) = arg {
                if var.dest_reg == Some(id) {
                    // if one of the arguments clobbers this register
                    clobbered_vars.push(var.ssa_var);
                    break;
                }
            }
        }
    }
    table.allocate_vars(clobbered_vars.clone());
    table.allocate_dummy_vars(CALLER_SAVED_REGISTERS.len() - clobbered_vars.len());

    // ------ Function arguments ------
    // Store function arguments in registers, and on the stack.
    // If we end up storing on the stack, record how many times we pushed.
    let mut stack_pushes = Vec::new();
    for (i, arg) in args.clone().iter().enumerate() {
        if i < ARGUMENT_REGISTERS.len() {
            if i == 0 {
                instructions.push(Instruction::Comment(format!(
                    "storing {} function arguments in registers",
                    args.len().min(ARGUMENT_REGISTERS.len())
                )));
            }
            // Move variables into registers
            instructions.push(match arg {
                // If literal/immediate: embed in instruction and move
                SsaRegValue::Literal(cfg_literal) => {
                    let imm = cfg_literal.to_immediate();
                    Instruction::move_to_arg_reg(InstOpValue::Constant(imm), i)
                }
                // If variable: split into cases
                SsaRegValue::Variable(var) => {
                    // If there is an assigned register, use it
                    if let Some(id) = var.dest_reg {
                        // But if it's one of the caller-saved registers, we already moved it to the stack. So we should get it from there instead.
                        if CALLER_SAVED_REGISTERS.contains(&id) {
                            let arg_loc = table.get_num_var_location(var.ssa_var.clone());
                            Instruction::move_to_arg_reg(InstOpValue::Writable(arg_loc), i)
                        } else {
                            Instruction::move_to_arg_reg(InstOpValue::make_register(id), i)
                        }
                    } else {
                        // Otherwise, we go off of the SsaVariable and look it up.
                        let var = var.ssa_var.clone();
                        if table.is_string(var.clone()) {
                            Instruction::load_string_arg_reg(table.get_string_var_location(var), i)
                        } else {
                            let loc = table.get_num_var_location(var.clone());
                            Instruction::move_to_arg_reg(InstOpValue::Writable(loc), i)
                        }
                    }
                }
            });
            continue;
        }
        if i == args.len() - 1 {
            instructions.push(Instruction::Comment(format!(
                "storing {} function arguments on stack",
                args.len() - ARGUMENT_REGISTERS.len()
            )));
        }
        // If we have more than 6 arguments, we push them to the stack in REVERSE order.
        stack_pushes.push(arg.clone());
    }

    // Whenever we push onto the stack, we need to allocate a dummy var in the table; this keeps our memory locations consistent with the stack pointer changes from `push` instructions.

    // If we have an odd number of extra stack pushes, we need to push 0 for stack pointer alignment reasons. We need to do this *first* (the called function accesses arguments from the top of the stack going down).
    let mut num_stack_pushes = stack_pushes.len();
    if stack_pushes.len() % 2 == 1 {
        instructions.push(Instruction::push_stack_dummy());
        num_stack_pushes += 1;
    }

    for arg in stack_pushes.iter().rev() {
        instructions.extend(match arg {
            SsaRegValue::Literal(lit) => vec![Instruction::stack_push(InstOpValue::Constant(
                lit.to_immediate(),
            ))],
            // Similar to before.
            SsaRegValue::Variable(var) => {
                // If there is an assigned register, use it
                if let Some(id) = var.dest_reg {
                    // But if it's one of the caller-saved registers, we already moved it to the stack. So we should get it from there instead.
                    if CALLER_SAVED_REGISTERS.contains(&id) {
                        let arg_loc = table.get_num_var_location(var.ssa_var.clone());
                        vec![Instruction::stack_push_from_loc(arg_loc)]
                    } else {
                        vec![Instruction::stack_push_reg(id)]
                    }
                } else {
                    // Otherwise, we go off of the SsaVariable and look it up.
                    let var = var.ssa_var.clone();
                    if table.is_string(var.clone()) {
                        Instruction::push_string_stack(table.get_string_var_location(var))
                    } else {
                        let loc = table.get_num_var_location(var);
                        vec![Instruction::stack_push_from_loc(loc)]
                    }
                }
            }
        });
    }
    table.allocate_dummy_vars(num_stack_pushes);

    // ----- Function calling -----

    // If we are using printf, we need to move 0 into %rax.
    if func_label.name.clone() == "printf" {
        instructions.push(Instruction::zero_rax())
    }
    // Call the function!
    instructions.push(Instruction::call_func(func_label.clone()));

    // Cleaning up

    // The called function will reset the stack pointer to be what it was right before the `call` instruction. But before we do anything, we need to get rid of all of the stack space from pushing arguments onto the stack.
    instructions.push(Instruction::Comment(String::from(
        "restoring stack pointer to before pushing function arguments on stack",
    )));
    table.deallocate_latest(); // corresponds to table.allocate_dummy_vars call; line 151

    // And then update the stack pointer next
    instructions.push(Instruction::dealloc_stack_var_space(num_stack_pushes));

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
    }
    // lines 55 and 56 have table.allocate calls
    table.deallocate_latest();
    table.deallocate_latest();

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
