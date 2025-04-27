use std::collections::{HashMap, HashSet};

use super::{
    memory::MemoryLocation,
    registers::{Register, RegisterId},
};

// For regular labels, use MemoryLocation
#[derive(Debug, Clone, PartialEq)]
pub enum Location {
    Register(Register),
    Memory(MemoryLocation),
}

impl Location {
    // Accessing registers straightaway
    pub fn make_register(id: RegisterId) -> Location {
        Location::Register(Register::make(id))
    }

    pub fn make_rdi() -> Location {
        Location::Register(Register::make_rdi())
    }

    pub fn make_rax() -> Location {
        Location::Register(Register::make_rax())
    }

    pub fn make_rbx() -> Location {
        Location::Register(Register::make_rbx())
    }

    pub fn make_rcx() -> Location {
        Location::Register(Register::make_rcx())
    }

    pub fn make_rsp() -> Location {
        Location::Register(Register::make_rsp())
    }

    // Global constants
    pub fn make_global_constant(name: String) -> Location {
        Location::Memory(MemoryLocation::make_global(name))
    }

    // Local variables
    pub fn make_stack_variable(offset: i32) -> Location {
        Location::Memory(MemoryLocation::make_offset_stack(offset))
    }

    // Array indexing -- assumes index is stored in %rdi
    pub fn make_const_array_pos(array_name: String) -> Location {
        Location::Memory(MemoryLocation::make_const_array_indexed(array_name))
    }

    // Array indexing -- assumes index is stored in %rdi, and base is stored in %rbx
    pub fn make_local_array_pos(offset: i32) -> Location {
        Location::Memory(MemoryLocation::make_local_array_indexed(offset))
    }

    pub fn make_string(name: String) -> Location {
        Location::Memory(MemoryLocation::make_string(name))
    }

    pub fn make_arg_reg(arg_num: usize) -> Self {
        Location::Register(Register::make_arg_reg(arg_num))
    }
}

// For the purposes of stack allocation, a "group of variables" can either be a collection of non-array variables, or a single array
#[derive(Debug, Clone)]
enum VarGroup {
    Array { base_name: String, length: usize },
    VarSequence { names: Vec<String> },
}

impl VarGroup {
    fn num_vars(&self) -> usize {
        match self {
            VarGroup::VarSequence { names } => names.len(),
            VarGroup::Array { length: size, .. } => *size,
        }
    }

    fn collect_names(&self) -> Vec<String> {
        match self {
            VarGroup::VarSequence { names } => names.clone(),
            VarGroup::Array { base_name, .. } => vec![base_name.clone()],
        }
    }
}

#[derive(Debug, Clone)]

pub struct AsmLookupTable {
    constant_vals: HashSet<String>,    // global typed constants
    constant_strings: HashSet<String>, // global string constants
    var_groups: Vec<VarGroup>, // stack grows from top down; the order of the variables here goes bottom up (so offset 0, then 8, then 16, etc)
    locations: HashMap<String, usize>, // mapping of variable name to index of its group in var_groups
}

impl Default for AsmLookupTable {
    fn default() -> Self {
        Self::new()
    }
}

// This data structure needs to be able to take in mappings of (unique) variable names to memory locations. For now, these are just stack locations.
// If a new batch of variables needs to be allocated on the stack, the stack pointer is decremented.
// This data structure needs to be able to get the location of previous variables under this new stack.
// For example, suppose we store x at -4(%rsp). Then if we decrement %rsp, asking for the stack location of x should not return -4(%rsp) again, but instead something that's consistent with the new stack pointer.

// TODO: make sure all the indexing stuff is correct. it might be off
// TODO: be careful about empty arrays being passed in
impl AsmLookupTable {
    pub fn new() -> Self {
        Self {
            constant_vals: HashSet::new(),
            constant_strings: HashSet::new(),
            var_groups: Vec::new(),
            locations: HashMap::new(),
        }
    }

    pub fn has_var_binding(&self, name: String) -> bool {
        self.locations.contains_key(&name)
    }

    pub fn is_string(&self, name: String) -> bool {
        self.constant_strings.contains(&name)
    }

    pub fn is_global(&self, name: String) -> bool {
        self.constant_vals.contains(&name) || self.constant_strings.contains(&name)
    }

    pub fn all_vars(&self) -> Vec<String> {
        self.var_groups
            .iter()
            .flat_map(|group| group.collect_names())
            .collect()
    }

    // Constants: global constants, strings, arrays
    pub fn save_constant_val(&mut self, name: String) {
        if !self.constant_vals.insert(name.clone()) {
            panic!("Constant {} already exists", name);
        }
    }

    pub fn save_constant_string(&mut self, name: String) {
        if !self.constant_strings.insert(name.clone()) {
            panic!("Constant {} already exists", name);
        }
    }

    // TODO: a distinction was made between numeric vars (can just use mov) and string vars (use leaq). May affect some things; see how these functions are used.

    // TODO: adjust past phase 3
    // Get the *stack* location of a given variable name.
    // If an array name is passed in, returns base address.
    // Call this only for non-String values
    pub fn get_num_var_location(&self, name: String) -> Location {
        // Never call this function for a string
        assert!(!self.is_string(name.clone()));
        // println!("Looking up location of {}", name);
        // First, check if this is a global constant
        if self.constant_vals.contains(&name) {
            return Location::make_global_constant(name);
        }
        // Find the index of the variable group this index is in; it might be in the past
        let group_index = *self
            .locations
            .get(&name)
            .unwrap_or_else(|| panic!("Variable {} not previously allocated", name));
        // println!("Group index: {}", group_index);
        let total_offset = {
            // Calculate the total number of variables in the next group and onwards
            let base_offset = self.var_groups[group_index + 1..]
                .iter()
                .map(|group| group.num_vars())
                .sum::<usize>();
            // println!("Base offset: {}", base_offset);
            let var_group = &self.var_groups[group_index];
            let var_index = var_group
                .collect_names()
                .iter()
                .position(|n| n == &name)
                .expect("Variable not found in group");
            // println!("Var index: {}", var_index);
            base_offset + var_index
        };
        // println!("Total offset: {}", total_offset);
        Location::make_stack_variable(8 * total_offset as i32)
    }

    pub fn get_string_var_location(&self, name: String) -> Location {
        assert!(self.constant_strings.contains(&name));
        Location::make_string(name)
    }

    // Returns location and then if it is a String location.
    pub fn get_var_location(&self, name: String) -> (Location, bool) {
        if self.is_string(name.clone()) {
            return (self.get_string_var_location(name), true);
        }
        (self.get_num_var_location(name), false)
    }

    pub fn allocate_dummy_var(&mut self) {
        self.allocate_vars(vec![String::from("DUMMY VARIABLE")]);
    }

    // All variable names in `names` must be *entirely new* names.
    pub fn allocate_vars(&mut self, names: Vec<String>) {
        // First, verify all names are new
        for name in &names {
            assert!(
                !self.locations.contains_key(name),
                "Regular variable {} already has a location binding",
                name
            );
        }

        // Create new group and add to var_groups
        let new_group = VarGroup::VarSequence {
            names: names.clone(),
        };
        let group_index = self.var_groups.len();
        self.var_groups.push(new_group);

        // Add mappings to locations HashMap
        for name in names {
            if name == "DUMMY VARIABLE" {
                continue;
            }
            // println!("Saving variable {}", name);
            self.locations.insert(name, group_index);
        }
    }

    pub fn allocate_array(&mut self, name: String, length: usize) {
        assert!(
            !self.locations.contains_key(&name),
            "Array variable {} already has a location binding",
            name
        );

        // Create new group; add to var_groups and locations
        let new_group = VarGroup::Array {
            base_name: name.clone(),
            length,
        };
        let group_index = self.var_groups.len();
        self.var_groups.push(new_group);
        // println!("Saving array {}", name);
        self.locations.insert(name, group_index);
    }

    // This must be called in an order consistent in the way allocate_* was called.
    // Returns the number of variables that were deallocated.
    pub fn deallocate_latest(&mut self) -> usize {
        // Get all names from the last group
        let last_group = self
            .var_groups
            .pop()
            .expect("No variable groups to deallocate");

        let num_vars = last_group.num_vars();

        // Special case for dummy variable
        if let VarGroup::VarSequence { names } = &last_group {
            if names.len() == 1 && names[0] == "DUMMY VARIABLE" {
                return 1;
            }
        }

        // Remove all mappings for those names and verify they exist
        for name in last_group.collect_names() {
            // println!("Deallocating {}", name);
            assert!(
                self.locations.contains_key(&name),
                "Variable {} not found in locations map - inconsistent state",
                name
            );
            self.locations.remove(&name);
        }

        num_vars
    }
}
