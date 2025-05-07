use super::types::{CfgLiteral, CfgValue, CfgVarOrigin, CfgVarType, CfgVariable};

// #[derive(Debug, Clone, Hash, PartialEq, Eq)]
// pub struct CfgVariable {
//     pub var_type: CfgVarType,
//     pub origin: CfgVarOrigin,
//     pub scope: CfgVarScope,
// }

impl CfgVariable {
    // Makes a new temporary variable, which must be local
    pub fn new_temp(var_type: CfgVarType, version: usize) -> Self {
        CfgVariable {
            id: version,
            var_type,
            origin: CfgVarOrigin::Temp,
            // scope: CfgVarScope::Local,
        }
    }

    pub fn to_value(&self) -> CfgValue {
        CfgValue::Variable(self.clone())
    }
}

impl CfgLiteral {
    pub fn to_value(&self) -> CfgValue {
        CfgValue::Literal(self.clone())
    }

    pub fn lit_type(&self) -> CfgVarType {
        match self {
            CfgLiteral::Int(_) => CfgVarType::Int,
            CfgLiteral::Long(_) => CfgVarType::Long,
            CfgLiteral::Bool(_) => CfgVarType::Bool,
            CfgLiteral::String(_) => CfgVarType::String,
        }
    }
}

impl CfgValue {
    pub fn from_format_str_seq_num(seq_num: usize) -> Self {
        CfgValue::Literal(CfgLiteral::String(seq_num))
    }

    pub fn from_int(val: i32) -> Self {
        CfgValue::Literal(CfgLiteral::Int(val))
    }

    pub fn from_long(val: i64) -> Self {
        CfgValue::Literal(CfgLiteral::Long(val))
    }

    pub fn from_bool(val: bool) -> Self {
        CfgValue::Literal(CfgLiteral::Bool(val))
    }
}
