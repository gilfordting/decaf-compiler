use std::collections::{HashMap, HashSet};

use crate::{regalloc::types::SsaRegVariable, ssa::types::SsaVariable};

use super::{
    instructions::InstOpValue,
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

    pub fn make_scratch1() -> Location {
        Location::Register(Register::make_scratch_1())
    }

    pub fn make_scratch2() -> Location {
        Location::Register(Register::make_scratch_2())
    }

    pub fn make_scratch3() -> Location {
        Location::Register(Register::make_scratch_3())
    }

    pub fn make_rdi() -> Location {
        Location::Register(Register::make_rdi())
    }

    pub fn make_rax() -> Location {
        Location::Register(Register::make_rax())
    }

    pub fn make_rdx() -> Location {
        Location::Register(Register::make_rdx())
    }

    pub fn make_eax() -> Location {
        Location::Register(Register::make_eax())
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
    pub fn make_global_constant(var: SsaVariable) -> Location {
        Location::Memory(MemoryLocation::make_global(var))
    }

    // Local variables
    pub fn make_stack_variable(offset: i32) -> Location {
        Location::Memory(MemoryLocation::make_offset_stack(offset))
    }

    pub fn make_stack_base_variable(offset: i32) -> Location {
        Location::Memory(MemoryLocation::make_offset_stack_base(offset))
    }

    // Array indexing -- assumes index is stored in scratch2
    pub fn make_const_array_pos(arr: SsaVariable) -> Location {
        Location::Memory(MemoryLocation::make_const_array_indexed(arr))
    }

    // Array indexing -- assumes index is stored in scratch2, and base is stored in scratch1
    pub fn make_local_array_pos() -> Location {
        Location::Memory(MemoryLocation::make_local_array_indexed())
    }

    pub fn make_string(var: SsaVariable) -> Location {
        Location::Memory(MemoryLocation::make_string(var))
    }

    pub fn make_arg_reg(arg_num: usize) -> Self {
        Location::Register(Register::make_arg_reg(arg_num))
    }

    pub fn to_inst_op_value(&self) -> InstOpValue {
        InstOpValue::Writable(self.clone())
    }
}

#[derive(Debug, Clone)]
enum TableVar {
    Dummy,
    Real(SsaVariable),
}

// For the purposes of stack allocation, a "group of variables" can either be a collection of non-array variables, or a single array
#[derive(Debug, Clone)]
enum VarGroup {
    Array { base: SsaVariable, length: usize },
    VarSequence { vars: Vec<TableVar> },
}

impl VarGroup {
    fn num_vars(&self) -> usize {
        match self {
            VarGroup::VarSequence { vars } => vars.len(),
            VarGroup::Array { length: size, .. } => *size,
        }
    }

    fn collect_vars(&self) -> Vec<SsaVariable> {
        match self {
            VarGroup::VarSequence { vars } => {
                let mut cfg_vars = Vec::new();
                for var in vars {
                    match var {
                        TableVar::Dummy => panic!("called collect_vars on a dummy sequence"),
                        TableVar::Real(cfg_variable) => cfg_vars.push(cfg_variable.clone()),
                    }
                }
                cfg_vars
            }
            VarGroup::Array { base, .. } => vec![base.clone()],
        }
    }
}

#[derive(Debug, Clone)]

pub struct StackManager {
    constant_vals: HashSet<SsaVariable>,    // global typed constants
    constant_strings: HashSet<SsaVariable>, // global string constants
    var_groups: Vec<VarGroup>, // stack grows from top down; the order of the variables here goes bottom up (so offset 0, then 8, then 16, etc)
    locations: HashMap<SsaVariable, usize>, // mapping of variable name to index of its group in var_groups
}

impl Default for StackManager {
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
// should only work with the SsaVariable type.
impl StackManager {
    pub fn new() -> Self {
        Self {
            constant_vals: HashSet::new(),
            constant_strings: HashSet::new(),
            var_groups: Vec::new(),
            locations: HashMap::new(),
        }
    }

    pub fn has_var_binding(&self, var: SsaVariable) -> bool {
        self.locations.contains_key(&var)
            || self.constant_vals.contains(&var)
            || self.constant_strings.contains(&var)
    }

    // pub fn is_string(&self, var: SsaVariable) -> bool {
    //     self.constant_strings.contains(&var)
    // }

    // pub fn is_global(&self, var: SsaVariable) -> bool {
    //     self.constant_vals.contains(&var) || self.constant_strings.contains(&var)
    // }

    // pub fn all_vars(&self) -> Vec<TableVar> {
    //     self.var_groups
    //         .iter()
    //         .flat_map(|group| group.collect_vars())
    //         .collect()
    // }

    // Constants: global constants, strings, arrays
    pub fn save_constant_val(&mut self, var: SsaVariable) {
        if !self.constant_vals.insert(var.clone()) {
            panic!("Constant {} already exists", var);
        }
    }

    pub fn save_constant_string(&mut self, var: SsaVariable) {
        // println!("Saving constant string {}", var);
        if !self.constant_strings.insert(var.clone()) {
            panic!("Constant {} already exists", var);
        }
    }

    // TODO: a distinction was made between numeric vars (can just use mov) and string vars (use leaq). May affect some things; see how these functions are used.

    // TODO: adjust past phase 3
    // Get the *stack* location of a given variable name.
    // If an array name is passed in, returns base address.
    // Call this only for non-String values
    pub fn get_num_var_location(&self, var: SsaVariable) -> Location {
        // Never call this function for a string
        if var.is_string(self) {
            panic!("Called get_num_var_location on a string variable: {}", var);
        }
        // First, check if this is a global constant
        if self.constant_vals.contains(&var) {
            return Location::make_global_constant(var);
        }
        // Find the index of the variable group this index is in; it might be in the past
        let group_index = *self
            .locations
            .get(&var)
            .unwrap_or_else(|| panic!("Variable {} not previously allocated", var));
        let total_offset = {
            // Calculate the total number of variables in the next group and onwards
            let base_offset = self.var_groups[group_index + 1..]
                .iter()
                .map(|group| group.num_vars())
                .sum::<usize>();
            let var_group = &self.var_groups[group_index];
            let var_index = var_group
                .collect_vars()
                .iter()
                .position(|n| *n == var)
                .expect("Variable not found in group");
            base_offset + var_index
        };
        // println!("internally, we have this: {:#?}", self.var_groups);
        // println!("{} had stack location -{}", var, 8 * total_offset);
        Location::make_stack_variable(8 * total_offset as i32)
    }

    pub fn get_string_var_location(&self, var: SsaVariable) -> Location {
        assert!(self.constant_strings.contains(&var));
        Location::make_string(var)
    }

    pub fn allocate_dummy_var(&mut self) {
        // self.allocate_vars(vec![String::from("DUMMY VARIABLE")]);
        let group = VarGroup::VarSequence {
            vars: vec![TableVar::Dummy],
        };
        self.var_groups.push(group);
    }

    pub fn allocate_pushed_vars(&mut self, num: usize) {
        // if num == 0 {
        //     return;
        // }
        let group = VarGroup::VarSequence {
            vars: vec![TableVar::Dummy; num],
        };
        self.var_groups.push(group);
    }

    pub fn allocate_var(&mut self, var: SsaVariable) {
        self.allocate_vars(vec![var]);
    }

    // All variable names in `names` must be *entirely new* names.
    pub fn allocate_vars(&mut self, vars: Vec<SsaVariable>) {
        // First, verify all names are new
        for var in &vars {
            assert!(
                !self.locations.contains_key(var),
                "Regular variable {} already has a location binding",
                var
            );
            // println!("Allocating variable {}", var);
        }

        // Create new group and add to var_groups
        let new_group = VarGroup::VarSequence {
            vars: vars.iter().map(|v| TableVar::Real(v.clone())).collect(),
        };
        let group_index = self.var_groups.len();
        self.var_groups.push(new_group);

        // Add mappings to locations HashMap
        for var in vars {
            self.locations.insert(var.clone(), group_index);
        }
    }

    pub fn allocate_array(&mut self, var: SsaVariable, length: usize) {
        assert!(
            !self.locations.contains_key(&var),
            "Array variable {} already has a location binding",
            var
        );

        // Create new group; add to var_groups and locations
        let new_group = VarGroup::Array {
            base: var.clone(),
            length,
        };
        let group_index = self.var_groups.len();
        self.var_groups.push(new_group);
        self.locations.insert(var, group_index);
    }

    // This must be called in an order consistent in the way allocate_* was called.
    // Returns the number of variables that were deallocated.
    pub fn deallocate_latest(&mut self) -> usize {
        // println!("deallocating latest!");
        // Get all names from the last group
        let last_group = self
            .var_groups
            .pop()
            .expect("No variable groups to deallocate");

        let num_vars = last_group.num_vars();

        // Special case for dummy variable or sequence of dummy variables
        if let VarGroup::VarSequence { vars } = &last_group {
            if vars.iter().all(|var| matches!(var, TableVar::Dummy)) {
                // println!("done deallocating latest!");
                return vars.len();
            }
        }

        // Remove all mappings for those names and verify they exist
        for var in last_group.collect_vars() {
            assert!(
                self.locations.contains_key(&var),
                "Variable {} not found in locations map - inconsistent state",
                var
            );
            self.locations.remove(&var);
        }
        // println!("done deallocating latest!");
        num_vars
    }

    pub fn var_bindings(&self) -> Vec<SsaVariable> {
        let mut vars = Vec::new();
        for (var, _) in &self.locations {
            vars.push(var.clone());
        }
        vars
    }
}

impl SsaVariable {
    pub fn is_global(&self, table: &StackManager) -> bool {
        table.constant_vals.contains(self) || table.constant_strings.contains(self)
    }

    pub fn is_string(&self, table: &StackManager) -> bool {
        table.constant_strings.contains(self)
    }
}

impl SsaRegVariable {
    pub fn is_global(&self, table: &StackManager) -> bool {
        assert!(self.ssa_var.is_global);
        self.ssa_var.is_global(table)
    }

    pub fn is_string(&self, table: &StackManager) -> bool {
        self.ssa_var.is_string(table)
    }
}
