use crate::{
    cfg_v2::types::CfgInstruction,
    codegen::{
        traits::Assemble,
        types::{instructions::Instruction, locations::AsmLookupTable},
    },
};

use super::{
    functions::assemble_method_call,
    operations::{assemble_binop, assemble_cast},
    variables::{assemble_array_read, assemble_array_write, assemble_assign},
};

// Only called on
impl Assemble for CfgInstruction {
    fn to_inst_sequence(&self, table: &mut AsmLookupTable) -> Vec<Instruction> {
        match self {
            CfgInstruction::Assign { dest, source } => {
                assemble_assign(table, dest.clone(), source.clone())
            }
            CfgInstruction::ArrayRead { dest, arr, index } => {
                assemble_array_read(table, dest.clone(), arr.clone(), index.clone())
            }
            CfgInstruction::ArrayWrite { arr, index, value } => {
                assemble_array_write(table, arr.clone(), index.clone(), value.clone())
            }
            CfgInstruction::StringAssign { dest, value } => {
                panic!("should not call to_inst_sequence on string assign")
            }
            CfgInstruction::VariableDef(cfg_variable) => {
                panic!("should not call to_inst_sequence on variable def")
            }
            CfgInstruction::ArrayDef { arr, size } => {
                panic!("should not call to_inst_sequence on array def")
            }
            CfgInstruction::ArgumentDef { var, arg_index } => {
                panic!("should not call to_inst_sequence on argument def")
            }
            CfgInstruction::BinaryOp {
                dest,
                op,
                left,
                right,
            } => assemble_binop(table, dest.clone(), op.clone(), left.clone(), right.clone()),
            CfgInstruction::Cast { dest, source } => {
                assemble_cast(table, dest.clone(), source.clone())
            }
            CfgInstruction::MethodCall {
                dest,
                method_name,
                args,
            } => assemble_method_call(table, dest.clone(), method_name.clone(), args.clone()),
            CfgInstruction::Return(cfg_value) => {
                panic!("should not call to_inst_sequence on return")
            }
            CfgInstruction::ControlDroppedError => todo!(),
        }
    }
}
