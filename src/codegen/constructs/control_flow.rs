// Don't need this anymore.
// TODO: this is in the edges!
// impl Assemble for CfgIrJump {
//     fn to_inst_sequence(
//         &self,
//         _table: &mut AsmLookupTable,
//         mapping: &BlockLabelMapping,
//     ) -> Vec<Instruction> {
//         let mut instructions = Vec::new();

//         let label = mapping.get_label(self.target);

//         instructions.push(Instruction::Comment(format!(
//             "jump to block {}'s label",
//             self.target
//         )));

//         // just jump straight to label
//         instructions.push(Instruction::jump_to_label(label));

//         instructions
//     }
// }
// TODO: this is in the edges!
// impl Assemble for CfgIrJumpConditional {
//     fn to_inst_sequence(
//         &self,
//         table: &mut AsmLookupTable,
//         mapping: &BlockLabelMapping,
//     ) -> Vec<Instruction> {
//         let mut instructions = Vec::new();

//         let true_label = mapping.get_label(self.true_target);
//         let false_label = mapping.get_label(self.false_target);

//         // Load the condition variable into %rax
//         let cond_var_loc = table.get_num_var_location(self.variable.clone());
//         instructions.push(Instruction::make_mov(
//             InstOpValue::make_location(cond_var_loc),
//             Location::make_rax(),
//         ));

//         // test rax, rax
//         instructions.push(Instruction::CompareTest {
//             op: ComparisonOp::Test,
//             source_2: InstOpValue::make_rax(),
//             source_1: InstOpValue::make_rax(),
//         });

//         // jz false_label
//         instructions.push(Instruction::Comment(format!(
//             "jump to block {}'s label, for false case",
//             self.false_target
//         )));
//         instructions.push(Instruction::jump_if_zero(false_label));

//         // jmp true_label
//         instructions.push(Instruction::Comment(format!(
//             "jump to block {}'s label, for true case",
//             self.true_target
//         )));
//         instructions.push(Instruction::jump_to_label(true_label));

//         instructions
//     }
// }
