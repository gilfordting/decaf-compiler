use std::collections::HashMap;

use super::{
    memory::{MemoryLocation, MemoryOffset},
    registers::Register,
};

// For regular labels, use MemoryLocation
#[derive(Debug, Clone, PartialEq)]
pub enum Location {
    Register(Register),
    Memory(MemoryLocation),
}

impl Location {
    pub fn make_constant(name: String) -> Location {
        Location::Memory(MemoryLocation {
            offset: MemoryOffset::ArrayBase(name.clone()),
            base: None,
            index: None,
            scale: None,
        })
    }
}

pub struct AsmLookupTable {
    locations: HashMap<String, Location>,
}

impl AsmLookupTable {
    pub fn new() -> Self {
        Self {
            locations: HashMap::new(),
        }
    }

    pub fn get_var_location(&self, name: String) -> Location {
        self.locations
            .get(&name)
            .expect("Variable not found")
            .clone()
    }

    pub fn set_var_location(&mut self, name: String, location: Location) {
        assert!(
            !self.locations.contains_key(&name),
            "Variable {} already has a location binding",
            name
        );
        self.locations.insert(name, location);
    }
}

// pub enum LocOrFlags {
//     Location(Location),
//     Flags,
// }
