use crate::{
    codegen::types::{
        instructions::{DirectiveInst, InstOpValue, Instruction},
        locations::{Location, StackManager},
    },
    regalloc::types::{SsaRegValue, SsaRegVariable},
    ssa::types::SsaVariable,
};

pub fn assemble_assign(
    table: &mut StackManager,
    dest: SsaRegVariable,
    source: SsaRegValue,
) -> Vec<Instruction> {
    let (dest, is_numeric) = dest.to_location(table);
    assert!(is_numeric);
    // Check if source is a variable with the same location as dest
    if let SsaRegValue::Variable(src_var) = &source {
        if let (Location::Register(dest_reg), Location::Register(src_reg)) = 
            (&dest, &src_var.to_location(table).0) {
            if dest_reg == src_reg {
                return Vec::new(); // No need to move if source and dest are the same
            }
        } else if let (Location::Memory(dest_mem), Location::Memory(src_mem)) = 
            (&dest, &src_var.to_location(table).0) {
            if dest_mem == src_mem {
                return Vec::new(); // No need to move if source and dest are the same
            }
        }
    }
    Instruction::move_sequence(source.to_inst_op_value(table.clone()), dest)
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
    instructions.push(Instruction::move_to_scratch2(
        index.to_inst_op_value(table.clone()),
    ));

    // If array is a *local* array, we need to work with the base address first.
    let (dest, is_numeric) = dest.to_location(table);
    assert!(is_numeric);

    instructions.extend(
        // If global, just use the name
        if arr.is_global(table) {
            Instruction::move_sequence(InstOpValue::make_const_array_pos(arr.clone()), dest)
        } else {
            // Otherwise, move base address into scratch1, and use local array pos; put that in dest, which should be a temp var location
            let mut base_addressing_sequence = Vec::new();
            base_addressing_sequence.push(Instruction::Comment(format!(
                "moving base address of {} into scratch1, for array read",
                arr.clone()
            )));
            let base_address = table.get_num_var_location(arr);
            // load arr base into scratch1
            // movq offset(scratch1, scratch2, 8), dest
            base_addressing_sequence.push(Instruction::load_arr_base(
                base_address,
                Location::make_scratch1(),
            ));
            base_addressing_sequence.extend(Instruction::move_sequence(
                // this assumes index in scratch2 and base in scratch1
                InstOpValue::make_local_array_pos(),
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
    instructions.push(Instruction::move_to_scratch2(
        index.to_inst_op_value(table.clone()),
    ));

    // If array is a *local* array, we need to work with the base address first.
    let source = value.to_inst_op_value(table.clone());
    instructions.extend(
        // If global, just use the name
        if arr.is_global(table) {
            Instruction::move_sequence(source, Location::make_const_array_pos(arr.clone()))
        } else {
            // Otherwise, move base address into scratch1, and use local array pos; put that in dest, which should be a temp var location
            let mut base_addressing_sequence = Vec::new();
            base_addressing_sequence.push(Instruction::Comment(format!(
                "moving base address of {} into scratch1, for array write",
                arr.clone()
            )));

            let base_address = table.get_num_var_location(arr);
            // load arr base into scratch1
            // movq offset(scratch1, scratch2, 8), dest
            base_addressing_sequence.push(Instruction::load_arr_base(
                base_address,
                Location::make_scratch1(),
            ));

            // Uses scratch3, so no conflict.
            base_addressing_sequence.extend(Instruction::move_sequence(
                source,
                Location::make_local_array_pos(),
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
