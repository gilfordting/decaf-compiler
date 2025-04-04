use crate::cfg::builder::CfgBuilder;
use crate::cfg::types::*;
use crate::codegen::types::instructions::*;
use crate::codegen::types::locations::*;
use crate::ir::types::IrValue;

use super::types::immediates::Immediate;

// Convert our Cfg types into our codegen types, with the overall goal of getting a Program type.

pub struct CfgProgram {
    // Data section
    pub imports: Vec<CfgIrImport>,
    pub global_arrays: Vec<CfgIrAllocArray>,
    pub global_vars: Vec<CfgIrAllocVariable>,
    pub global_strings: Vec<CfgIrStringAssign>,
    // Code section
    pub methods: Vec<CfgMethodBody>,
}

pub struct CfgMethodBody {
    pub name: String,
    pub arg_allocs: Vec<CfgIrAllocateArgument>,
    pub blocks: Vec<CfgMethodBlock>,
}

// This is a block that is not at start of method
pub struct CfgMethodBlock {
    pub block_num: usize,
    pub vars: Vec<CfgIrAllocVariable>,
    pub arrays: Vec<CfgIrAllocArray>,
    pub instructions: Vec<CfgIrInstruction>,
}

// Convert CfgBuilder into a CfgProgram
impl CfgBuilder {
    fn to_program(&self) -> CfgProgram {
        // Global stuff is in block 1
        let global_block = self
            .processed_blocks
            .get(&1)
            .expect("Block 1 containing global declarations must exist after CFG processing");
        // This includes imports, arrays, variables.
        let mut imports = Vec::new();
        let mut global_vars = Vec::new();
        let mut global_arrays = Vec::new();
        let mut global_strings = Vec::new();

        // args should be empty, as the global scope is not a method call
        assert!(global_block.args.is_empty());

        // variable allocations should contain only global variables, global arrays, and global string constants
        for inst in &global_block.variable_allocations {
            match inst {
                CfgIrInstruction::AllocVariable(var) => {
                    global_vars.push(var.clone());
                }
                CfgIrInstruction::AllocArray(arr) => {
                    global_arrays.push(arr.clone());
                }
                CfgIrInstruction::StringAssign(str_assign) => {
                    global_strings.push(str_assign.clone());
                }
                _ => {
                    panic!("Global block contains invalid allocation instruction");
                }
            }
        }

        // instructions should only contain imports
        for inst in &global_block.instructions {
            match inst {
                CfgIrInstruction::Import(import) => {
                    imports.push(import.clone());
                }
                _ => {
                    panic!(
                        "Global block contains invalid instruction - should only contain imports"
                    );
                }
            }
        }

        // Now we aggregate all the method bodies
        let mut methods = Vec::new();
        for (method_name, (start_block_index, method_info)) in &self.methods {
            methods.push(self.to_method_body(
                method_name.clone(),
                start_block_index.clone(),
                method_info.clone(),
            ));
        }

        CfgProgram {
            imports,
            global_arrays,
            global_vars,
            global_strings,
            methods,
        }
    }

    pub fn to_method_body(
        &self,
        name: String,
        start_block_index: usize,
        info: CfgIrMethodInformation,
    ) -> CfgMethodBody {
        // The first block is special, because it's where we enter the method. We need to store information that will allow us to:
        //  - move arguments from registers to the stack
        //  - save callee-saved registers
        //  - do the pre-call ritual
        // All we need for now is the argument names in order.
        let first_block = self
            .processed_blocks
            .get(&start_block_index)
            .expect("Could not find first block of method");

        // Get argument allocations from first block and sort by index
        let mut arg_allocs = Vec::new();
        for arg in &first_block.args {
            match arg {
                CfgIrInstruction::AllocateArgument(alloc) => {
                    arg_allocs.push(alloc.clone());
                }
                _ => panic!("First block args contains non-argument allocation"),
            }
        }
        arg_allocs.sort_by_key(|alloc| alloc.arg_index);

        CfgMethodBody {
            name,
            arg_allocs,
            blocks: vec![],
        }
    }
}

// need to separate out first block, because there's the pre-call ritual, saving callee-saved registers, moving args from registers to stack, etc.
// The first block in the method body still is retained;

impl CfgIrValue {
    // Turns variables into Writables, and Literals into Immediates.
    pub fn to_inst_op_value(&self, table: &AsmLookupTable) -> InstOpValue {
        match self {
            CfgIrValue::Variable(var) => {
                InstOpValue::Writable(table.get_var_location(var.name.clone()))
            }
            CfgIrValue::Literal(literal) => InstOpValue::Constant(Immediate {
                value: match literal.value {
                    IrValue::Int(val) => val,
                    IrValue::Long(val) => val as i32, // TODO: need to fix, handle long immediates
                    IrValue::Bool(val) => {
                        if val {
                            1
                        } else {
                            0
                        }
                    }
                    // String literals should not be any CfgIrValue. Instead, they are replaced by variable names that point to the right thing.
                    IrValue::String(_) => {
                        unreachable!()
                    }
                },
            }),
        }
    }
}
