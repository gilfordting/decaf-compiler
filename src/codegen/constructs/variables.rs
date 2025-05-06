use crate::{
    cfg::types::{
        CfgIrAllocArray, CfgIrAllocVariable, CfgIrArrayRead, CfgIrArrayWrite, CfgIrAssign,
        CfgIrStringAssign,
    },
    codegen::{
        traits::{Assemble, AssembleGlobal},
        types::{
            instructions::{DirectiveInst, InstOpValue, Instruction},
            labels::BlockLabelMapping,
            locations::{AsmLookupTable, Location},
            memory::{MemoryLocation, MemoryOffset},
            registers::RegisterId,
        },
    },
};

impl Assemble for CfgIrAssign {
    fn to_inst_sequence(
        &self,
        table: &mut AsmLookupTable,
        _mapping: &BlockLabelMapping,
    ) -> Vec<Instruction> {
        Instruction::move_sequence(
            self.source.to_inst_op_value(table),
            table.get_num_var_location(self.dest.clone()),
        )
    }
}

// table.get_num_var_location will return either the base address or the string label
// These look like t0 <- a[0]
// a[0] <- t0

impl Assemble for CfgIrArrayRead {
    // index gets stored in rdi
    // index is used as array_name(, rdi, 8)
    // mov that thing into dest location
    fn to_inst_sequence(
        &self,
        table: &mut AsmLookupTable,
        _mapping: &BlockLabelMapping,
    ) -> Vec<Instruction> {
        let mut instructions = Vec::new();

        // Move index into %rdi; use %rdi for addressing scheme; mem location to array location
        instructions.push(Instruction::move_to_rdi(self.index.to_inst_op_value(table)));

        // If array is a *local* array, we need to work with the base address first.
        let arr = self.array.clone();
        let dest = table.get_num_var_location(self.dest.clone());
        instructions.extend(
            // If global, just use the name
            if table.is_global(arr.clone()) {
                Instruction::move_sequence(
                    InstOpValue::make_const_array_pos(arr.clone().to_string()),
                    dest,
                )
            } else {
                // Otherwise, move base address into %rbx, and use local array pos; put that in dest, which should be a temp var location
                let mut base_addressing_sequence = Vec::new();
                base_addressing_sequence.push(Instruction::Comment(format!(
                    "moving base stack location of {} into %rbx, for array read",
                    arr.clone()
                )));
                let offset = match table.get_num_var_location(arr.clone()) {
                    Location::Memory(MemoryLocation {
                        offset: MemoryOffset::Constant(val),
                        ..
                    }) => val,
                    _ => panic!("For array, expected stack variable location with constant offset"),
                };
                // movq %rsp -> %rbx
                // movq offset(%rbx, %rdi, 8), %rax
                base_addressing_sequence.push(Instruction::register_transfer(
                    RegisterId::Rsp,
                    RegisterId::Rbx,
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
}

impl Assemble for CfgIrArrayWrite {
    fn to_inst_sequence(
        &self,
        table: &mut AsmLookupTable,
        _mapping: &BlockLabelMapping,
    ) -> Vec<Instruction> {
        let mut instructions = Vec::new();

        // move index into rdi
        instructions.push(Instruction::move_to_rdi(self.index.to_inst_op_value(table)));

        // If array is a *local* array, we need to work with the base address first.
        let arr = self.array.clone();
        let source = self.value.to_inst_op_value(table);
        instructions.extend(
            // If global, just use the name
            if table.is_global(arr.clone()) {
                Instruction::move_sequence(
                    source,
                    Location::make_const_array_pos(arr.clone().to_string()),
                )
            } else {
                // Otherwise, move base address into %rbx, and use local array pos; put that in dest, which should be a temp var location
                let mut base_addressing_sequence = Vec::new();
                base_addressing_sequence.push(Instruction::Comment(format!(
                    "moving base stack location of {} into %rbx, for array write",
                    arr.clone()
                )));

                let offset = match table.get_num_var_location(arr.clone()) {
                    Location::Memory(MemoryLocation {
                        offset: MemoryOffset::Constant(val),
                        ..
                    }) => val,
                    _ => panic!("For array, expected stack variable location with constant offset"),
                };
                // movq %rsp -> %rbx
                // movq offset(%rbx, %rdi, 8), %rax
                base_addressing_sequence.push(Instruction::register_transfer(
                    RegisterId::Rsp,
                    RegisterId::Rbx,
                ));
                base_addressing_sequence.extend(Instruction::move_sequence(
                    source,
                    Location::make_local_array_pos(offset),
                ));

                base_addressing_sequence
            },
        );

        instructions
    }
}

// TODO: revisit after Phase 3
// We actually *should not* do allocations at the individual level. Let's instead aggregate at the block level and group together variable allocations.
// If we refactor later, we should define Assemble for CfgIrAllocVariable and CfgIrAllocArray.

// Assembly equivalents for allocating *global* stuff
// All of these make the directive (that goes in .data) that corresponds to the right kind of allocation, and records the constant name in the AsmLookupTable as well.

impl AssembleGlobal for CfgIrAllocArray {
    fn to_directive(&self, table: &mut AsmLookupTable) -> DirectiveInst {
        let arr = self.array.clone();
        table.save_constant_val(arr.clone());

        DirectiveInst::ArrayAlloc {
            name: arr.clone().to_string(),
            length: self.size,
        }
    }
}

impl AssembleGlobal for CfgIrAllocVariable {
    fn to_directive(&self, table: &mut AsmLookupTable) -> DirectiveInst {
        let var = self.variable.clone();
        table.save_constant_val(var.clone());

        DirectiveInst::VarAlloc {
            name: var.clone().to_string(),
        }
    }
}

impl AssembleGlobal for CfgIrStringAssign {
    fn to_directive(&self, table: &mut AsmLookupTable) -> DirectiveInst {
        let str = self.dest.clone();
        table.save_constant_string(str.clone());

        DirectiveInst::StringAlloc {
            name: str.clone().to_string(),
            value: self.value.clone(),
        }
    }
}
