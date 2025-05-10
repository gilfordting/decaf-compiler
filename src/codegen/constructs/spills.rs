use crate::{
    codegen::{
        traits::ToX86,
        types::{
            instructions::{InstOpValue, Instruction},
            locations::{Location, StackManager},
        },
    },
    regalloc::types::SsaRegVariable,
};

pub fn assemble_spill(table: &mut StackManager, var: SsaRegVariable) -> Vec<Instruction> {
    println!(" assembling spill! var: {:?}", var);
    let mut instructions = Vec::new();
    // We should never attempt to spill a variable twice.
    assert!(!table.already_allocated(var.ssa_var.clone()));
    // And we should never attempt to spill non-register variables.
    assert!(var.dest_reg.is_some());
    let id = var.dest_reg.unwrap();
    // Allocate this variable on the stack; also make sure to push a dummy variable for stack alignment.
    instructions.push(Instruction::stack_push_reg(id));
    instructions.push(Instruction::push_stack_dummy());
    // Update our table to properly keep track.
    table.allocate_var(var.ssa_var.clone());
    table.allocate_dummy_var();
    // Add comment explaining the spill operation
    instructions.push(Instruction::Comment(format!(
        "spilling variable {} to stack with pushq; location is {}",
        var.ssa_var.clone(),
        table.get_num_var_location(var.ssa_var.clone()).to_x86()
    )));

    instructions
}

pub fn assemble_reload(table: &mut StackManager, var: SsaRegVariable) -> Vec<Instruction> {
    let mut instructions = Vec::new();
    // This variable should be put into a register, and it needs to have already been allocated.
    assert!(var.dest_reg.is_some());
    assert!(table.already_allocated(var.ssa_var.clone()));
    // Add comment explaining the reload operation
    instructions.push(Instruction::Comment(format!(
        "reloading {} from stack to register {:?}",
        var.ssa_var,
        var.dest_reg.unwrap()
    )));

    // Move from memory back to register
    let source_location = table.get_num_var_location(var.ssa_var.clone());
    instructions.push(Instruction::make_mov(
        InstOpValue::Writable(source_location),
        Location::make_register(var.dest_reg.unwrap()),
    ));

    instructions
}
