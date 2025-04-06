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
    // for global constants
    pub fn make_constant(name: String) -> Location {
        Location::Memory(MemoryLocation {
            offset: MemoryOffset::ArrayBase(name.clone()),
            base: None,
            index: None,
            scale: None,
        })
    }

    // for local variables; 
    pub fn make_variable(location: i32) -> Location {
        Location::Memory(MemoryLocation{
            offset: MemoryOffset::Constant(location)
        })
    }
}

pub struct AsmLookupTable {
    locations: HashMap<String, Location>,
}

// This data structure needs to be able to take in mappings of (unique) variable names to memory locations. For now, these are just stack locations.
// If a new batch of variables needs to be allocated on the stack, the stack pointer is decremented.
// This data structure needs to be able to get the location of previous variables under this new stack.
// For example, suppose we store x at -4(%rsp). Then if we decrement %rsp, asking for the stack location of x should not return -4(%rsp) again, but something that's consistent with the new stack pointer.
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


    pub fn add_var_batch(&mut self, mappings: Vec<(String, Location)) {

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
