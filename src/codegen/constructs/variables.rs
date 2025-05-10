use crate::{
    codegen::types::{
        instructions::{DirectiveInst, InstOpValue, Instruction},
        locations::{Location, StackManager},
        memory::{MemoryLocation, MemoryOffset},
        registers::RegisterId,
    },
    regalloc::{
        registers::REGALLOC_REGS,
        types::{SsaRegValue, SsaRegVariable},
    },
    ssa::types::SsaVariable,
};

pub fn assemble_assign(
    table: &mut StackManager,
    dest: SsaRegVariable,
    source: SsaRegValue,
) -> Vec<Instruction> {
    Instruction::move_sequence(
        source.to_inst_op_value(table),
        dest.to_num_var_location(table),
    )
}

// table.get_num_var_location will return either the base address or the string label
// These look like t0 <- a[0]
// a[0] <- t0
// TODO: fix
pub fn assemble_array_read(
    table: &mut StackManager,
    dest: SsaRegVariable,
    arr: SsaVariable,
    index: SsaRegValue,
) -> Vec<Instruction> {
    let mut instructions = Vec::new();

    // Move index into scratch2; use scratch2 for addressing scheme; mem location to array location
    instructions.push(Instruction::move_to_scratch2(index.to_inst_op_value(table)));

    // If array is a *local* array, we need to work with the base address first.
    let dest = dest.to_num_var_location(table);
    instructions.extend(
        // If global, just use the name
        if table.is_global(arr.clone()) {
            Instruction::move_sequence(InstOpValue::make_const_array_pos(arr.clone()), dest)
        } else {
            // Otherwise, move base address into scratch1, and use local array pos; put that in dest, which should be a temp var location
            let mut base_addressing_sequence = Vec::new();
            base_addressing_sequence.push(Instruction::Comment(format!(
                "moving base stack location of {} into scratch1, for array read",
                arr.clone()
            )));
            let offset = match table.get_num_var_location(arr.clone()) {
                Location::Memory(MemoryLocation {
                    offset: MemoryOffset::Constant(val),
                    ..
                }) => val,
                _ => panic!("For array, expected stack variable location with constant offset"),
            };
            // movq %rsp -> scratch1
            // movq offset(scratch1, scratch2, 8), dest
            base_addressing_sequence.push(Instruction::register_transfer(
                RegisterId::Rsp,
                REGALLOC_REGS[0],
            ));
            base_addressing_sequence.extend(Instruction::move_sequence(
                InstOpValue::make_local_array_pos(offset),
                dest,
            ));

            base_addressing_sequence
        },
    );

    instructions
}

pub fn assemble_array_write(
    table: &mut StackManager,
    arr: SsaVariable,
    index: SsaRegValue,
    value: SsaRegValue,
) -> Vec<Instruction> {
    let mut instructions = Vec::new();

    // move index into scratch2
    instructions.push(Instruction::move_to_scratch2(index.to_inst_op_value(table)));

    // If array is a *local* array, we need to work with the base address first.
    let source = value.to_inst_op_value(table);
    instructions.extend(
        // If global, just use the name
        if table.is_global(arr.clone()) {
            Instruction::move_sequence(source, Location::make_const_array_pos(arr.clone()))
        } else {
            // Otherwise, move base address into scratch1, and use local array pos; put that in dest, which should be a temp var location
            let mut base_addressing_sequence = Vec::new();
            base_addressing_sequence.push(Instruction::Comment(format!(
                "moving base stack location of {} into scratch1, for array write",
                arr.clone()
            )));

            let offset = match table.get_num_var_location(arr.clone()) {
                Location::Memory(MemoryLocation {
                    offset: MemoryOffset::Constant(val),
                    ..
                }) => val,
                _ => panic!("For array, expected stack variable location with constant offset"),
            };
            // movq %rsp -> scratch1
            // movq offset(scratch1, scratch2, 8), dest
            base_addressing_sequence.push(Instruction::register_transfer(
                RegisterId::Rsp,
                REGALLOC_REGS[0],
            ));
            // Uses scratch3, so no conflict.
            base_addressing_sequence.extend(Instruction::move_sequence(
                source,
                Location::make_local_array_pos(offset),
            ));

            base_addressing_sequence
        },
    );

    instructions
}

// TODO: revisit after Phase 3
// We actually *should not* do allocations at the individual level. Let's instead aggregate at the block level and group together variable allocations.
// If we refactor later, we should define Assemble for CfgIrAllocVariable and CfgIrAllocArray.

// Assembly equivalents for allocating *global* stuff
// All of these make the directive (that goes in .data) that corresponds to the right kind of allocation, and records the constant name in the AsmLookupTable as well.

pub fn assemble_global_array_def(
    table: &mut StackManager,
    arr: SsaVariable,
    size: usize,
) -> DirectiveInst {
    table.save_constant_val(arr.clone());
    DirectiveInst::ArrayAlloc {
        var: arr,
        length: size,
    }
}

pub fn assemble_global_var_def(table: &mut StackManager, var: SsaVariable) -> DirectiveInst {
    table.save_constant_val(var.clone());
    DirectiveInst::VarAlloc { var }
}

pub fn assemble_global_str_def(
    table: &mut StackManager,
    var: SsaVariable,
    str: String,
) -> DirectiveInst {
    table.save_constant_string(var.clone());
    DirectiveInst::StringAlloc { var, value: str }
}
