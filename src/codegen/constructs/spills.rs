use crate::{
    codegen::types::{
        instructions::{InstOpValue, Instruction},
        locations::StackManager,
    },
    regalloc::types::SsaRegVariable,
};

pub fn assemble_spill(table: &mut StackManager, var: SsaRegVariable) -> Vec<Instruction> {
    let mut instructions = Vec::new();
    // Move this register to memory. Make sure we allocate space for it on the stack.
    table.allocate_vars(vec![var.ssa_var]);
    instructions.push(Instruction::stack_push(InstOpValue::make_register(
        var.dest_reg.unwrap(),
    )));
    table.allocate_dummy_var();
    instructions.push(Instruction::push_stack_dummy());

    instructions
}

pub fn assemble_reload(table: &mut StackManager, var: SsaRegVariable) -> Vec<Instruction> {
    let mut instructions = Vec::new();
    // Move this register to memory. Make sure we allocate space for it on the stack.
    table.allocate_vars(vec![var.ssa_var]);
    instructions.push(Instruction::stack_push(InstOpValue::make_register(
        var.dest_reg.unwrap(),
    )));
    table.allocate_dummy_var();
    instructions.push(Instruction::push_stack_dummy());

    instructions
}
