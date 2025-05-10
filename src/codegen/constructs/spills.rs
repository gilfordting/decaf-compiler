use crate::{
    codegen::types::{
        instructions::{InstOpValue, Instruction},
        locations::{Location, StackManager},
    },
    regalloc::types::SsaRegVariable,
};

pub fn assemble_spill(table: &mut StackManager, var: SsaRegVariable) -> Vec<Instruction> {
    println!(" assembling spill! var: {:?}", var);
    let mut instructions = Vec::new();
    // Move this register to memory. Make sure we allocate space for it on the stack.
    if !table.already_allocated(var.ssa_var.clone()) {
        table.allocate_vars(vec![var.ssa_var.clone()]);
        table.allocate_dummy_var();
        
        // Add comment explaining the spill operation
        instructions.push(Instruction::Comment(format!(
            "spilling register {:?} to stack location for {}",
            var.dest_reg.unwrap(),
            var.ssa_var
        )));
    }
    
    let dest_location = table.get_num_var_location(var.ssa_var.clone());
    instructions.push(Instruction::make_mov(
        InstOpValue::make_register(var.dest_reg.unwrap()),
        dest_location,
    ));

    instructions
}

pub fn assemble_reload(table: &mut StackManager, var: SsaRegVariable) -> Vec<Instruction> {
    let mut instructions = Vec::new();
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
