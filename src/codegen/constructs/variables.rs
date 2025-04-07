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
        },
    },
};

impl Assemble for CfgIrAssign {
    fn to_inst_sequence(
        &self,
        table: &AsmLookupTable,
        _mapping: &BlockLabelMapping,
    ) -> Vec<Instruction> {
        Instruction::move_sequence(
            self.source.to_inst_op_value(table),
            table.get_num_var_location(self.dest.name.clone()),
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
        table: &AsmLookupTable,
        _mapping: &BlockLabelMapping,
    ) -> Vec<Instruction> {
        let mut instructions = Vec::new();

        // Move index into %rdi; use %rdi for addressing scheme; mem location to array location
        instructions.push(Instruction::move_to_rdi(self.index.to_inst_op_value(table)));

        // If array is a *local* array, we need to work with the base address first.
        let arr_name = self.array_name.clone();
        let dest = table.get_num_var_location(self.dest.name.clone());
        instructions.extend(
            // If global, just use the name
            if table.is_global(arr_name.clone()) {
                Instruction::move_sequence(
                    InstOpValue::make_const_array_pos(arr_name.clone()),
                    dest,
                )
            } else {
                // Otherwise, move base address into %rbx, and use local array pos; put that in dest, which should be a temp var location
                let mut base_addressing_sequence = vec![
                    Instruction::Comment(format!(
                        "moving base address of {} into %rbx",
                        arr_name.clone()
                    )),
                    Instruction::move_to_rbx(InstOpValue::Writable(
                        table.get_num_var_location(arr_name.clone()),
                    )),
                ];
                base_addressing_sequence.extend(Instruction::move_sequence(
                    InstOpValue::make_local_array_pos(),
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
        table: &AsmLookupTable,
        _mapping: &BlockLabelMapping,
    ) -> Vec<Instruction> {
        let mut instructions = Vec::new();

        // move index into rdi
        instructions.push(Instruction::move_to_rdi(self.index.to_inst_op_value(table)));

        // If array is a *local* array, we need to work with the base address first.
        let arr_name = self.array_name.clone();
        let source = self.value.to_inst_op_value(table);
        instructions.extend(
            // If global, just use the name
            if table.is_global(arr_name.clone()) {
                Instruction::move_sequence(source, Location::make_const_array_pos(arr_name.clone()))
            } else {
                // Otherwise, move base address into %rbx, and use local array pos; put that in dest, which should be a temp var location
                let mut base_addressing_sequence = vec![
                    Instruction::Comment(format!(
                        "moving base address of {} into %rbx, for array write",
                        arr_name.clone()
                    )),
                    Instruction::move_to_rbx(InstOpValue::Writable(
                        table.get_num_var_location(arr_name.clone()),
                    )),
                ];
                base_addressing_sequence.extend(Instruction::move_sequence(
                    source,
                    Location::make_local_array_pos(),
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
        let arr_name = self.array.name.clone();
        table.save_constant_val(arr_name.clone());

        DirectiveInst::ArrayAlloc {
            name: arr_name.clone(),
            length: self.size,
        }
    }
}

impl AssembleGlobal for CfgIrAllocVariable {
    fn to_directive(&self, table: &mut AsmLookupTable) -> DirectiveInst {
        let var_name = self.variable.name.clone();
        table.save_constant_val(var_name.clone());

        DirectiveInst::VarAlloc {
            name: var_name.clone(),
        }
    }
}

impl AssembleGlobal for CfgIrStringAssign {
    fn to_directive(&self, table: &mut AsmLookupTable) -> DirectiveInst {
        let str_name = self.dest.name.clone();
        table.save_constant_string(str_name.clone());

        DirectiveInst::StringAlloc {
            name: str_name.clone(),
            value: self.value.clone(),
        }
    }
}
