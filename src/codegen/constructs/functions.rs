use std::collections::HashMap;

use crate::codegen::types::labels::Label;
use crate::codegen::types::locations::{Location, StackManager};
use crate::codegen::types::registers::{Register, CALLEE_SAVED_REGISTERS, CALLER_SAVED_REGISTERS};
use crate::regalloc::types::{SsaRegValue, SsaRegVariable};
use crate::ssa::types::SsaVariable;

use super::super::types::instructions::{InstOpValue, Instruction};
use super::super::types::registers::ARGUMENT_REGISTERS;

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
    // If we have an odd number of caller-saved registers, push the dummy one *first*.
    if CALLER_SAVED_REGISTERS.len() % 2 == 1 {
        instructions.push(Instruction::push_stack_dummy());
        table.allocate_dummy_var();
    }
    // After calculating this, we push caller-saved registers to the stack.
    for id in CALLER_SAVED_REGISTERS {
        instructions.push(Instruction::stack_push_reg(id));
        if let Some(var) = arg_regs_in_use.get(&id) {
            table.allocate_var(var.clone()); // for looking up the location of the variable later
        } else {
            table.allocate_dummy_var();
        }
    }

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

    let mut handle_arg = |arg: &SsaRegValue, arg_num: usize| -> Vec<Instruction> {
        let mut instructions = Vec::new();
        match arg {
            SsaRegValue::Variable(var) => {
                let (source, is_numeric) = var.to_location(table);
                if is_numeric {
                    instructions.push(Instruction::move_arg(source.to_inst_op_value(), arg_num));
                } else {
                    instructions.extend(Instruction::load_arg(source, arg_num));
                }
            }
            SsaRegValue::Literal(lit) => {
                let imm_val = lit.to_value();
                instructions.push(Instruction::move_arg(imm_val, arg_num));
            }
        };
        if arg_num >= ARGUMENT_REGISTERS.len() {
            table.allocate_dummy_var(); // if pushed to stack, update table
            num_stack_pushes += 1;
        }

        instructions
    };

    // TODO: what about strings, they need to be loaded in first
    // Now pass arguments into the function.
    // Be careful -- if it's a string, we load it in. We don't `mov` it.
    // First handle the first 6 arguments that go in registers
    for (arg_num, arg) in args
        .clone()
        .iter()
        .enumerate()
        .take(ARGUMENT_REGISTERS.len())
    {
        instructions.extend(handle_arg(arg, arg_num));
    }

    // Then handle any remaining arguments in reverse order for stack
    for (arg_num, arg) in args
        .clone()
        .iter()
        .enumerate()
        .skip(ARGUMENT_REGISTERS.len())
        .rev()
    {
        instructions.extend(handle_arg(arg, arg_num));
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
        instructions.push(Instruction::Comment(String::from(
            "moving return value to scratch3",
        )));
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
        instructions.push(Instruction::Comment(
            "also handle the dummy variable that was pushed".to_string(),
        ));
        instructions.push(Instruction::dealloc_stack_var_space(1));
        table.deallocate_latest();
    }

    // Now move scratch3 to the return location, if it exists.
    if let Some(var) = dest {
        if let Some(id) = var.dest_reg {
            instructions.push(Instruction::Comment(
                "now move the return value from scratch3 to its assigned register".to_string(),
            ));
            instructions.push(Instruction::make_mov(
                InstOpValue::make_scratch3(),
                Location::make_register(id),
            ));
        } else {
            let loc = table.get_num_var_location(var.ssa_var);
            instructions.push(Instruction::make_mov(InstOpValue::make_scratch3(), loc))
        }
    }
    instructions.push(Instruction::Comment("done with method call".to_string()));
    instructions
}

pub fn assemble_function_body_setup(
    table: &mut StackManager,
    all_args: Vec<SsaRegVariable>, // in the same order they were passed in
    all_vars: Vec<SsaRegVariable>,
    arrays: Vec<(SsaVariable, usize)>,
) -> Vec<Instruction> {
    let mut instructions = Vec::new();

    // First, perform the pre-call ritual
    instructions.extend(Instruction::pre_call_ritual());
    // This will realign the stack pointer, since `call` already made it an odd offset (by pushing return address)

    // ------ Allocating space on the stack for variables ------
    // We can have arguments, regular variables, and arrays.
    // Arguments come in the argument registers, and then the rest come from the top down in the stack.
    // Arrays always get allocated on the stack.
    // And we also need to deal with callee-saved registers.

    // So how do we ensure that everything gets to the right location?
    // In particular, the argument registers might be assigned to some of these variables, so like x needs to go in %rdi.
    // But we can't just naively move things from register to register -- this might destroy a register's value before we need it.
    // An example: x, y are local variables that need to be allocated. x got assigned to register %rsi, while y got assigned to register %rdi.
    // But the value of x comes from %rdi (first argument); the value of y comes from %rsi (second argument).
    // Naive register movement will destroy one value before the other one can be read.
    // To solve this issue, we push all argument registers to the stack. Then, when we need to move these values to their destination locations (regs or memory locations), we just read from there.
    // But what if some of the argument *variables* get put on the stack? like func(int a, int b), and inside the body of `func` the mapping of `a` is to a memory location.

    // So the order of doing things is:
    // push all the callee-saved registers.
    // find out all the argument variables that need to put on the stack, and push those first.
    // Then push all the argument registers.
    // This means stack from top down is:
    // arg_1 (reg)
    // arg_2 (reg)
    // ...
    // arg_x (x being at most 6)
    // ---- arg_vars have explicit names, so any ordering is fine bc we can look up the locations with the name (arg num actually irrelevant)
    // arg_stack_var_x
    // ...
    // arg_stack_var_1
    // ----- callee-saved registers
    // callee_saved_1
    // callee_saved_2
    // ...
    // callee_saved_x
    // ----- this last section does not exist if the number of arguments used is <= 6.
    // arg_7
    // arg_8
    // ...

    // First: save callee-saved registers
    instructions.push(Instruction::Comment(
        "saving callee-saved registers to the stack".to_string(),
    ));
    for id in CALLEE_SAVED_REGISTERS {
        instructions.push(Instruction::stack_push_reg(id));
    }
    // Allocating space for callee-saved registers
    table.allocate_pushed_vars(CALLEE_SAVED_REGISTERS.len());
    // If there is an odd number of callee-saved registers, we need to push a dummy variable to maintain stack pointer alignment.
    if CALLEE_SAVED_REGISTERS.len() % 2 == 1 {
        instructions.push(Instruction::push_stack_dummy());
        table.allocate_dummy_var();
    }

    // Filter down to arg values whose destination is the stack, and make space for them.
    let arg_stack_dests: Vec<SsaVariable> = all_args
        .iter()
        .filter(|arg| arg.dest_reg.is_none())
        .map(|arg| arg.ssa_var.clone())
        .collect();

    table.allocate_vars(arg_stack_dests.clone());
    let num_vars = arg_stack_dests.len();
    instructions.push(Instruction::Comment(format!(
        "Allocating space for {} local variables",
        num_vars
    )));
    instructions.push(Instruction::alloc_stack_var_space(num_vars));
    // Deal with dummy variables
    if arg_stack_dests.len() % 2 == 1 {
        table.allocate_dummy_var();
        instructions.push(Instruction::push_stack_dummy());
    }

    // Next, push all the argument values to the stack if they came from registers (reverse order).
    instructions.push(Instruction::Comment(
        "Pushing values of argument registers to the stack".to_string(),
    ));

    // Dummy variable for stack pointer alignment.
    let num_arg_vals_from_regs = ARGUMENT_REGISTERS.len().min(all_args.len());
    let dummy_needed_arg_val = num_arg_vals_from_regs % 2 == 1;
    let mut arg_reg_val_section_size = num_arg_vals_from_regs;
    if dummy_needed_arg_val {
        instructions.push(Instruction::push_stack_dummy());
        table.allocate_dummy_var();
        arg_reg_val_section_size += 1;
    }
    for id in ARGUMENT_REGISTERS.iter().take(num_arg_vals_from_regs).rev() {
        instructions.push(Instruction::stack_push_reg(*id));
    }
    table.allocate_pushed_vars(num_arg_vals_from_regs);

    // Helper function to calculate base offset for arg vars pushed to the stack
    let get_arg_stack_base_offset = |arg_idx: usize| {
        assert!(arg_idx >= ARGUMENT_REGISTERS.len());
        16 + ((arg_idx - ARGUMENT_REGISTERS.len()) as i32) * 8
    };

    instructions.push(Instruction::Comment(format!(
        "Register section size: {}",
        arg_reg_val_section_size
    )));
    instructions.push(Instruction::Comment(format!(
        "Stack dest section size: {}",
        arg_stack_dests.len(),
    )));
    instructions.push(Instruction::Comment(format!(
        "Callee saved section size: {}",
        CALLEE_SAVED_REGISTERS.len(),
    )));

    instructions.push(Instruction::Comment(
        "function call prep: move values to arg registers".to_string(),
    ));

    // Then we move values into the proper locations.
    for (arg_idx, arg) in all_args.iter().enumerate() {
        if arg_idx == ARGUMENT_REGISTERS.len() {
            instructions.push(Instruction::Comment(
                "function call prep: move values to stack".to_string(),
            ));
        }
        let source = if arg_idx < ARGUMENT_REGISTERS.len() {
            InstOpValue::make_stack_variable((arg_idx * 8) as i32)
        } else {
            InstOpValue::make_stack_base_variable(get_arg_stack_base_offset(arg_idx))
        };
        // let source = InstOpValue::make_stack_variable(get_arg_stack_offset(arg_idx));
        let dest = if let Some(id) = arg.dest_reg {
            Location::make_register(id)
        } else {
            // println!("{} needs to go on the stack", arg.ssa_var);
            table.get_num_var_location(arg.ssa_var.clone())
        };
        instructions.extend(Instruction::move_sequence(source, dest));
    }

    // Remove the argument registers from the stack.
    // instructions.push(Instruction::Comment(
    //     "Deallocate the space that was used for argument values".to_string(),
    // ));
    table.deallocate_latest();
    if dummy_needed_arg_val {
        table.deallocate_latest();
    }
    instructions.push(Instruction::dealloc_stack_var_space(
        arg_reg_val_section_size,
    ));

    // Only down here do we allocate space for variables and arrays, once all our arg registers have the right values.
    // First, we allocate space for variables.
    // Regular variables are allocated on the stack if they don't have a destination register.
    let stack_vars: Vec<SsaVariable> = all_vars
        .iter()
        .filter(|var| var.dest_reg.is_none())
        .map(|var| var.ssa_var.clone())
        .collect();
    table.allocate_vars(stack_vars.clone());
    // for var in stack_vars.clone() {
    //     println!("{}  needs to go on the stack", var);
    // }
    // for var in table.var_bindings() {
    //     println!("{}  has been allocated on the stack", var);
    // }

    // Arrays are always allocated on the stack.
    let total_array_vars = arrays.iter().map(|(_, size)| size).sum::<usize>();
    for (arr, length) in arrays {
        table.allocate_array(arr, length);
    }
    instructions.push(Instruction::Comment(
        "Allocating space on the stack for variables and arrays".to_string(),
    ));
    let total_num_vars = stack_vars.len() + total_array_vars;
    // In real assembly we just have one instruction.
    instructions.push(Instruction::alloc_stack_var_space(total_num_vars));
    // If there was an odd number of variables, we need to add a dummy, for stack alignment.
    if total_num_vars % 2 == 1 {
        instructions.push(Instruction::push_stack_dummy());
        table.allocate_dummy_var();
    }

    instructions
}

pub fn assemble_function_body_cleanup(
    table: &mut StackManager,
    return_val: Option<SsaRegValue>,
    method_name: String,
) -> Vec<Instruction> {
    let mut instructions = Vec::new();
    // void main() must store $0 in %rax, according to C convention
    // here, we also don't need to deallocate dummies because we were called by an external source; we need to deallocate the first one because of the precall ritual, but `call` was external and we did not see it
    if let Some(val) = return_val {
        // Move return value into %rax
        instructions.push(Instruction::Comment(String::from(
            "moving return value into %rax",
        )));
        instructions.push(Instruction::make_mov(
            val.to_inst_op_value(table.clone()),
            Location::make_rax(),
        ));
    } else if method_name == "main" {
        instructions.push(Instruction::Comment(String::from(
            "C convention: main must return 0",
        )));
        instructions.push(Instruction::zero_rax());
    }

    // Let's set %rsp to be correct first -- should be %rbp and then offset by the number of callee-saved registers.
    // TODO: if we want a more complicated scheme, our StackManager should keep track of this info. I think.
    // Also, in the function prologue, we exit. And the StackManager is no longer relevant. So we don't have to update it in this last section.
    instructions.push(Instruction::Comment(
        "restoring stack to base + offset from callee-saved".to_string(),
    ));
    instructions.push(Instruction::load_to_reg(
        Location::make_stack_base_variable(-8 * CALLEE_SAVED_REGISTERS.len() as i32),
        Register::make_rsp(),
    ));

    // stack pointer already stored in rbp, so no need to deallocate space
    // there should be nothing after return, so we don't need to do table cleanup either?
    instructions.push(Instruction::Comment(
        "restoring callee-saved registers".to_string(),
    ));
    // Restore callee-saved registers, in reverse order
    for id in CALLEE_SAVED_REGISTERS.iter().rev() {
        instructions.push(Instruction::stack_pop_reg(*id));
    }

    // If there is an odd number of callee-saved registers, we must have pushed a dummy variable.
    // if CALLEE_SAVED_REGISTERS.len() % 2 == 1 {
    //     instructions.push(Instruction::dealloc_stack_var_space(1));
    //     table.deallocate_latest();
    // }

    // This will restore the stack pointer for us!
    instructions.extend(Instruction::post_call_ritual());
    instructions.push(Instruction::func_return());

    instructions
}
