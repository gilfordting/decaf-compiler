use crate::{
    cfg::types::{
        CfgIrAllocArray, CfgIrAllocVariable, CfgIrArrayRead, CfgIrArrayWrite, CfgIrAssign,
        CfgIrStringAssign,
    },
    codegen::{
        traits::{Assemble, AssembleGlobal},
        types::{
            instructions::{DataMoveInst, DirectiveInst, InstOpSize, InstOpValue, Instruction},
            labels::BlockLabelMapping,
            locations::{AsmLookupTable, Location},
            memory::{MemoryLocation, MemoryOffset},
            registers::{Register, RegisterId},
        },
    },
};

impl Assemble for CfgIrAssign {
    fn to_inst_sequence(
        &self,
        table: &AsmLookupTable,
        _mapping: &BlockLabelMapping,
    ) -> Vec<Instruction> {
        let val = self.source.to_inst_op_value(table);
        let location = table.get_var_location(self.dest.name.clone());
        vec![
            Instruction::Comment(format!("assigning variable {}", self.dest.name.clone())),
            Instruction::DataMovement {
                suffix: InstOpSize::QuadWord,
                inst: DataMoveInst::Move {
                    source: val,
                    dest: location,
                },
            },
        ]
    }
}

impl Assemble for CfgIrArrayRead {
    // looks like:
    // index gets stored in rdi
    // rdi is used as array_name(, index, 8)
    // mov that thing into dest location
    fn to_inst_sequence(
        &self,
        table: &AsmLookupTable,
        _mapping: &BlockLabelMapping,
    ) -> Vec<Instruction> {
        let mut instructions = Vec::new();

        // move index into rdi
        let index_value = self.index.to_inst_op_value(table);
        let rdi_reg = Register::make(RegisterId::Rdi);
        let rdi_location = Location::Register(rdi_reg);
        instructions.push(Instruction::DataMovement {
            suffix: InstOpSize::QuadWord,
            inst: DataMoveInst::Move {
                source: index_value,
                dest: rdi_location,
            },
        });

        // make a MemoryLocation, and move that into the dest location
        let mem_loc = InstOpValue::Writable(Location::Memory(MemoryLocation {
            offset: MemoryOffset::ArrayBase(self.array_name.clone()),
            base: None,
            index: Some(rdi_reg),
            scale: Some(8), // TODO: fix once not all are 8 bytes
        }));
        let dest_location = table.get_var_location(self.dest.name.clone());

        // use the MemoryLocation in a mov instruction
        instructions.push(Instruction::DataMovement {
            suffix: InstOpSize::QuadWord,
            inst: DataMoveInst::Move {
                source: mem_loc,
                dest: dest_location,
            },
        });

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
        let index = self.index.to_inst_op_value(table);
        let rdi_reg = Register::make(RegisterId::Rdi);
        let rdi_location = Location::Register(rdi_reg);
        instructions.push(Instruction::DataMovement {
            suffix: InstOpSize::QuadWord,
            inst: DataMoveInst::Move {
                source: index,
                dest: rdi_location,
            },
        });

        // make a MemoryLocation, and move value into it
        let mem_loc = Location::Memory(MemoryLocation {
            offset: MemoryOffset::ArrayBase(self.array_name.clone()),
            base: None,
            index: Some(rdi_reg),
            scale: Some(8), // TODO: fix once not all are 8 bytes
        });

        let value = self.value.to_inst_op_value(table);

        // use the MemoryLocation in a mov instruction
        instructions.push(Instruction::DataMovement {
            suffix: InstOpSize::QuadWord,
            inst: DataMoveInst::Move {
                source: value,
                dest: mem_loc,
            },
        });

        instructions
    }
}

impl AssembleGlobal for CfgIrAllocArray {
    fn to_directive(&self, table: &mut AsmLookupTable) -> DirectiveInst {
        let arr_name = self.array.name.clone();
        // Make the directive that corresponds to an array allocation,
        // and change the AsmLookupTable.

        table.set_var_location(arr_name.clone(), Location::make_constant(arr_name.clone()));

        DirectiveInst::ArrayAlloc {
            name: arr_name.clone(),
            length: self.size.clone(),
        }
    }
}

impl AssembleGlobal for CfgIrAllocVariable {
    fn to_directive(&self, table: &mut AsmLookupTable) -> DirectiveInst {
        let var_name = self.variable.name.clone();
        // Make the directive that corresponds to an array allocation,
        // and change the AsmLookupTable.

        table.set_var_location(var_name.clone(), Location::make_constant(var_name.clone()));

        DirectiveInst::VarAlloc {
            name: var_name.clone(),
        }
    }
}
impl AssembleGlobal for CfgIrStringAssign {
    fn to_directive(&self, table: &mut AsmLookupTable) -> DirectiveInst {
        let str_name = self.dest.name.clone();
        // Make the directive that corresponds to a string assignment,
        // and change the AsmLookupTable.

        table.set_var_location(str_name.clone(), Location::make_constant(str_name.clone()));

        DirectiveInst::StringAlloc {
            name: str_name.clone(),
            value: self.value.clone(),
        }
    }
}

// This needs to go in the .data section
impl Assemble for CfgIrStringAssign {
    fn to_inst_sequence(
        &self,
        _table: &AsmLookupTable,
        _mapping: &BlockLabelMapping,
    ) -> Vec<Instruction> {
        vec![Instruction::Directive(DirectiveInst::StringAlloc {
            name: self.dest.name.clone(),
            value: self.value.clone(),
        })]
    }
}
