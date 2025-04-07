use crate::ast::types::SourceLocation;
use crate::ir::types::*;
use std::collections::HashMap;

// First, define the Symbol enum
#[derive(Debug, Clone)]
pub enum Symbol {
    Variable(VariableDescriptor, usize),
    Method(MethodDescriptor, usize),
    Import(SourceLocation, usize),
}

impl Symbol {
    // Helper to get the index regardless of variant
    pub fn get_index(&self) -> usize {
        match self {
            Symbol::Variable(_, index) => *index,
            Symbol::Method(_, index) => *index, 
            Symbol::Import(_, index) => *index,
        }
    }
    
    // Helper to get descriptor or location
    pub fn get_location(&self) -> &SourceLocation {
        match self {
            Symbol::Variable(desc, _) => &desc.location,
            Symbol::Method(desc, _) => &desc.location,
            Symbol::Import(loc, _) => loc,
        }
    }
}

#[derive(Debug, Clone)]
pub struct VariableDescriptor {
    pub var_type: IrVarType,
    pub is_array: bool,
    pub array_size: Option<usize>, // Resolved array size
    pub location: SourceLocation,
}

#[derive(Debug, Clone)]
pub struct MethodDescriptor {
    pub return_type: IrReturnType,
    pub params: Vec<(String, IrVarType)>, // (param_name, param_type)
    pub location: SourceLocation,
}

// Then modify SymbolTable to include a next_index field
#[derive(Debug, Clone)]
pub struct SymbolTable {
    pub symbols: HashMap<String, Symbol>,
    pub parent: Option<Box<SymbolTable>>,
}

// Update the SymbolTable implementation
impl SymbolTable {
    pub fn new() -> Self {
        Self {
            symbols: HashMap::new(),
            parent: None,
        }
    }

    pub fn lookup_variable_nonrecursive(&self, name: &str) -> Option<&VariableDescriptor> {
        match self.lookup_symbol(name) {
            Some(Symbol::Variable(desc, _)) => Some(desc),
            _ => None,
        }
    }

    pub fn lookup_method(&self, name: &str) -> Option<&MethodDescriptor> {
        match self.lookup_symbol(name) {
            Some(Symbol::Method(desc, _)) => Some(desc),
            _ => None,
        }
    }

    pub fn lookup_import(&self, name: &str) -> Option<&SourceLocation> {
        match self.lookup_symbol(name) {
            Some(Symbol::Import(loc, _)) => Some(loc),
            _ => None,
        }
    }
}

// Add this implementation to SymbolTable to properly handle variable lookups
impl SymbolTable {
    pub fn lookup_symbol(&self, name: &str) -> Option<&Symbol> {
        // First check in current scope
        println!("Looking up symbol '{}' in current scope", name);
        if let Some(symbol) = self.symbols.get(name) {
            Some(symbol)
        } else {
            // If not found, manually traverse the parent chain
            let mut current_parent = &self.parent;
            while let Some(parent_box) = current_parent {
                let parent = &**parent_box;

                // Check if variable exists in this parent scope
                if let Some(symbol) = parent.symbols.get(name) {
                    return Some(symbol);
                }

                // Move to next parent
                current_parent = &parent.parent;
            }

            // Not found in any scope
            None
        }
    }
}

// Add Default implementation for SymbolTable
impl Default for SymbolTable {
    fn default() -> Self {
        Self {
            symbols: HashMap::new(),
            parent: None,
        }
    }
}
