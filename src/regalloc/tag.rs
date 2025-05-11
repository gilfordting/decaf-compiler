// Tagging variables within instructions with registers.
// This operates on the new types, overwriting whatever register allocation was previously there.
// Here is where the logic of "does this variable get tagged with a register" goes -- globals and strings/error message do not go in registers.

use std::collections::HashMap;

use crate::{
    cfg_v2::types::CfgVarOrigin, codegen::types::registers::RegisterId, ssa::types::SsaVariable,
};

use super::types::{SsaRegInstruction, SsaRegProgram, SsaRegValue, SsaRegVariable};

impl SsaRegVariable {
    // Creates a new instance of SsaRegVariable, but tagged with the appropriate register.
    pub fn tag_with_register(&self, reg_map: HashMap<SsaVariable, RegisterId>) -> Self {
        // If the variable is global or a string/error message, it does not go in a register.
        if self.ssa_var.is_global
            || matches!(
                self.ssa_var.origin,
                CfgVarOrigin::String | CfgVarOrigin::FalloffErrorMessage(_)
            )
        {
            return SsaRegVariable {
                ssa_var: self.ssa_var.clone(),
                dest_reg: None,
            };
        }

        // println!("{} being tagged with register!", self.ssa_var);

        // Will panic if the variable was not assigned to a register.
        SsaRegVariable {
            ssa_var: self.ssa_var.clone(),
            dest_reg: reg_map.get(&self.ssa_var).copied(),
        }
    }
}

impl SsaRegValue {
    pub fn tag_with_register(&self, reg_map: HashMap<SsaVariable, RegisterId>) -> Self {
        match self {
            SsaRegValue::Variable(ssa_reg_variable) => {
                SsaRegValue::Variable(ssa_reg_variable.tag_with_register(reg_map))
            }
            SsaRegValue::Literal(cfg_literal) => SsaRegValue::Literal(cfg_literal.clone()),
        }
    }
}

impl SsaRegInstruction {
    pub fn tag_with_registers(&self, reg_map: HashMap<SsaVariable, RegisterId>) -> Self {
        match self {
            SsaRegInstruction::Spill(ssa_reg_variable) => {
                SsaRegInstruction::Spill(ssa_reg_variable.tag_with_register(reg_map.clone()))
            }
            SsaRegInstruction::Reload(ssa_reg_variable) => {
                SsaRegInstruction::Reload(ssa_reg_variable.tag_with_register(reg_map.clone()))
            }
            SsaRegInstruction::Assign { dest, source } => SsaRegInstruction::Assign {
                dest: dest.tag_with_register(reg_map.clone()),
                source: source.tag_with_register(reg_map.clone()),
            },
            SsaRegInstruction::ArrayRead { dest, arr, index } => SsaRegInstruction::ArrayRead {
                dest: dest.tag_with_register(reg_map.clone()),
                arr: arr.clone(),
                index: index.tag_with_register(reg_map.clone()),
            },
            SsaRegInstruction::ArrayWrite { arr, index, value } => SsaRegInstruction::ArrayWrite {
                arr: arr.clone(),
                index: index.tag_with_register(reg_map.clone()),
                value: value.tag_with_register(reg_map.clone()),
            },
            SsaRegInstruction::StringAssign { dest, value } => SsaRegInstruction::StringAssign {
                dest: dest.clone(),
                value: value.clone(),
            },
            SsaRegInstruction::VariableDef(ssa_reg_variable) => {
                SsaRegInstruction::VariableDef(ssa_reg_variable.tag_with_register(reg_map.clone()))
            }
            SsaRegInstruction::ArrayDef { arr, size } => SsaRegInstruction::ArrayDef {
                arr: arr.clone(),
                size: *size,
            },
            SsaRegInstruction::ArgumentDef { var, arg_index } => SsaRegInstruction::ArgumentDef {
                var: var.tag_with_register(reg_map.clone()),
                arg_index: *arg_index,
            },
            SsaRegInstruction::BinaryOp {
                dest,
                op,
                left,
                right,
            } => SsaRegInstruction::BinaryOp {
                dest: dest.tag_with_register(reg_map.clone()),
                op: op.clone(),
                left: left.tag_with_register(reg_map.clone()),
                right: right.tag_with_register(reg_map.clone()),
            },
            SsaRegInstruction::Cast { dest, source } => SsaRegInstruction::Cast {
                dest: dest.tag_with_register(reg_map.clone()),
                source: source.tag_with_register(reg_map.clone()),
            },
            SsaRegInstruction::MethodCall {
                dest,
                method_name,
                args,
            } => SsaRegInstruction::MethodCall {
                dest: dest
                    .clone()
                    .map(|var| var.tag_with_register(reg_map.clone())),
                method_name: method_name.clone(),
                args: args
                    .iter()
                    .map(|val| val.tag_with_register(reg_map.clone()))
                    .collect(),
            },
            SsaRegInstruction::Return(ssa_reg_value) => SsaRegInstruction::Return(
                ssa_reg_value
                    .clone()
                    .map(|val| val.tag_with_register(reg_map.clone())),
            ),
            SsaRegInstruction::ControlDroppedError(method_name) => {
                SsaRegInstruction::ControlDroppedError(method_name.clone())
            }
        }
    }
}

impl SsaRegProgram {
    pub fn tag_with_registers(&self, reg_map: HashMap<SsaVariable, RegisterId>) -> Self {
        let mut new_prog = self.clone();
        for block in new_prog.graph.node_weights_mut() {
            // Tag the conditional if it exists
            if let Some((cond, op)) = &block.conditional {
                block.conditional = Some((cond.tag_with_register(reg_map.clone()), op.clone()));
            }

            // Tag all instructions
            for inst in block.instructions.iter_mut() {
                *inst = inst.tag_with_registers(reg_map.clone());
            }
        }
        new_prog
    }
}
