use crate::ir::types::{IrAssignment, IrLocation, IrReturnType, IrVarType};

use super::types::{CfgVarOrigin, CfgVarType, CfgVariable};

impl IrVarType {
    pub fn to_cfg_type(&self) -> CfgVarType {
        match self {
            IrVarType::Int => CfgVarType::Int,
            IrVarType::Long => CfgVarType::Long,
            IrVarType::Bool => CfgVarType::Bool,
            IrVarType::None => panic!("Cannot convert None IR type to a valid CFG type"),
        }
    }
}

impl IrReturnType {
    pub fn to_cfg_type(&self) -> CfgVarType {
        match self {
            IrReturnType::Int => CfgVarType::Int,
            IrReturnType::Long => CfgVarType::Long,
            IrReturnType::Bool => CfgVarType::Bool,
            IrReturnType::Void => panic!("void method call got assigned to a variable; should have been caught in semantic checking"),
        }
    }
}

impl IrAssignment {
    pub fn lhs_target(&self) -> IrLocation {
        match self {
            IrAssignment::EqualAssignment(equal_assignment) => equal_assignment.target.clone(),
            IrAssignment::CompoundAssignment(compound_assignment) => {
                compound_assignment.target.clone()
            }
        }
    }
}

impl IrLocation {
    pub fn to_cfg_var(&self) -> CfgVariable {
        match self {
            IrLocation::Variable {
                name,
                id,
                descriptor,
            } => CfgVariable {
                id: id.clone(),
                var_type: descriptor.var_type.to_cfg_type(),
                origin: CfgVarOrigin::Canonical(name.clone()),
            },
            IrLocation::Array {
                name,
                id,
                index,
                descriptor,
            } => CfgVariable {
                id: id.clone(),
                var_type: descriptor.var_type.to_cfg_type(),
                origin: CfgVarOrigin::Canonical(name.clone()),
            },
        }
    }
}
