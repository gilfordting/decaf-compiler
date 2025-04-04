use crate::{
    cfg::types::*, codegen::traits::*, codegen::types::instructions::*, codegen::types::labels::*,
    codegen::types::locations::*, codegen::types::registers::*,
};

impl Assemble for CfgIrJump {
    fn to_inst_sequence(
        &self,
        _table: &AsmLookupTable,
        mapping: &BlockLabelMapping,
    ) -> Vec<Instruction> {
        let mut instructions = Vec::new();

        let label = mapping.get_label(self.target);

        instructions.push(Instruction::Comment(format!(
            "jump to block {}'s label",
            self.target
        )));

        // just jump straight to label
        instructions.push(Instruction::Jump(JumpTarget::Label(label)));

        instructions
    }
}

impl Assemble for CfgIrJumpConditional {
    fn to_inst_sequence(
        &self,
        table: &AsmLookupTable,
        mapping: &BlockLabelMapping,
    ) -> Vec<Instruction> {
        let mut instructions = Vec::new();

        let true_label = mapping.get_label(self.true_target);
        let false_label = mapping.get_label(self.false_target);

        let cond_var_loc = table.get_var_location(self.variable.clone());

        // Load in the variable into rax
        let rax_loc = Location::Register(Register::make(RegisterId::Rax));
        let rax_loc_val = InstOpValue::Writable(rax_loc.clone());
        instructions.push(Instruction::Comment(format!(
            "loading {} into %rax",
            self.variable
        )));
        instructions.push(Instruction::DataMovement {
            suffix: InstOpSize::QuadWord,
            inst: DataMoveInst::Move {
                source: InstOpValue::Writable(cond_var_loc),
                dest: rax_loc.clone(),
            },
        });

        // test rax, rax
        instructions.push(Instruction::CompareTest {
            op: ComparisonOp::Test,
            source_2: rax_loc_val.clone(),
            source_1: rax_loc_val.clone(),
        });

        // jz false_label
        instructions.push(Instruction::Comment(format!(
            "jump to block {}'s label, for false case",
            self.false_target
        )));
        instructions.push(Instruction::Conditional(CondInst::Jump {
            req: CondCodeReq::Zero,
            label: false_label,
        }));

        // jmp true_label
        instructions.push(Instruction::Comment(format!(
            "jump to block {}'s label, for true case",
            self.true_target
        )));
        instructions.push(Instruction::Jump(JumpTarget::Label(true_label)));

        instructions
    }
}
