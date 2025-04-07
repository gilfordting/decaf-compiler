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

        // Move index into %rdi
        instructions.push(Instruction::move_to_rdi(self.index.to_inst_op_value(table)));

        // Use %rdi for addressing scheme; mem location to array location
        instructions.extend(Instruction::move_sequence(
            InstOpValue::make_array_pos(self.array_name.clone()),
            table.get_num_var_location(self.dest.name.clone()),
        ));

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

        // move variable into array location
        instructions.extend(Instruction::move_sequence(
            self.value.to_inst_op_value(table),
            Location::make_array_pos(self.array_name.clone()),
        ));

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
