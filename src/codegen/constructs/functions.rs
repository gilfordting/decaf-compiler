use crate::cfg::types::{CfgIrImport, CfgIrMethodCall, CfgIrReturn, CfgIrValue};
use crate::codegen::traits::Assemble;
use crate::codegen::types::immediates::Immediate;
use crate::codegen::types::instructions::InstOpSize;
use crate::codegen::types::labels::{BlockLabelMapping, Label};
use crate::codegen::types::locations::{AsmLookupTable, Location};

use super::super::types::instructions::{DataMoveInst, InstOpValue, Instruction};
use super::super::types::registers::{Register, RegisterId, ARGUMENT_REGISTERS};

// Imports are ignored; the linker will bring them in for us. We don't need to do `extern func_name` or whatever.
impl Assemble for CfgIrImport {
    fn to_inst_sequence(
        &self,
        _table: &mut AsmLookupTable,
        _mapping: &BlockLabelMapping,
    ) -> Vec<Instruction> {
        vec![]
    }
}

impl Assemble for CfgIrReturn {
    fn to_inst_sequence(
        &self,
        table: &mut AsmLookupTable,
        _mapping: &BlockLabelMapping,
    ) -> Vec<Instruction> {
        let mut instructions = Vec::new();
        // Move the return value into %rax
        if let Some(ir_val) = self.value.clone() {
            let op_val = ir_val.to_inst_op_value(table);
            instructions.push(Instruction::DataMovement {
                suffix: InstOpSize::QuadWord,
                inst: DataMoveInst::Move {
                    source: op_val,
                    dest: Location::Register(Register::make(RegisterId::Rax)),
                },
            });
        }

        // We don't actually call `ret` here; we just move the return value, because we need to do other things like stack cleanup, postcall ritual, caller-saved registers. The level above this one will handle those and then add a `ret` instruction

        instructions
    }
}

#[derive(Debug, Clone)]
enum MethodCallArg {
    Variable(String),
    Literal(Immediate),
}

impl Assemble for CfgIrMethodCall {
    fn to_inst_sequence(
        &self,
        table: &mut AsmLookupTable,
        _mapping: &BlockLabelMapping,
    ) -> Vec<Instruction> {
        let func_label = Label {
            name: self.name.clone(),
        };

        // println!("{:?}", self.args);

        let args: Vec<MethodCallArg> = self
            .args
            .iter()
            .map(|arg| match arg {
                CfgIrValue::Variable(var) => MethodCallArg::Variable(var.name.clone()),
                CfgIrValue::Literal(lit) => MethodCallArg::Literal(lit.to_immediate()),
                _ => panic!(
                    "All arguments should be variables or literals after CFG linearization, but got {:?}",
                    arg.clone()
                ),
            })
            .collect();
        // println!("{:?}", args);
        let dest_location = self
            .dest
            .as_ref()
            .map(|var| table.get_num_var_location(var.name.clone()));
        // TODO: caller-saved registers
        let regs_to_save = vec![];

        function_caller_sequence(table, func_label, dest_location, args, regs_to_save)
    }
}

// Generates a sequence of x86 instructions that correspond to a function call.
// Places the first 6 integer/pointer parameters in registers %rdi, %rsi, %rdx, %rcx, %r8, %r9; other parameters are pushed onto the stack.
// Will save and restore the registers specified in `regs_to_save`. These must all be caller-saved registers.
// Moves the return value to `dest_location`.

// Before this function, the stack pointer must be 16-byte aligned. Guaranteed to return back to the original stack pointer after this.
fn function_caller_sequence(
    table: &mut AsmLookupTable,
    func_label: Label,
    dest_location: Option<Location>,
    args: Vec<MethodCallArg>,
    regs_to_save: Vec<RegisterId>,
) -> Vec<Instruction> {
    let mut instructions = Vec::new();
    // First, we need to save all caller-saved registers, as specified in regs_to_save.
    instructions.push(Instruction::Comment(String::from(
        "save caller-saved registers",
    )));
    for reg_id in &regs_to_save {
        assert!(reg_id.is_caller_saved());
        instructions.push(Instruction::stack_push(InstOpValue::make_register(*reg_id)));
    }

    // Next, move arguments into their respective places (registers or stack).
    // TODO past phase 3: check if already in the right place (i.e. don't move %rax to %rax)

    // Store function arguments in registers and stack
    // If we store stuff on the stack, record how many times we pushed.
    let mut stack_pushes = Vec::new();
    for (i, arg) in args.iter().enumerate() {
        if i < ARGUMENT_REGISTERS.len() {
            if i == 0 {
                instructions.push(Instruction::Comment(format!(
                    "storing {} function arguments in registers",
                    args.len().min(ARGUMENT_REGISTERS.len())
                )));
            }
            // Move variables/immediates into argument registers
            instructions.push(match arg {
                MethodCallArg::Literal(imm) => {
                    Instruction::move_to_arg_reg(InstOpValue::Constant(*imm), i)
                }
                MethodCallArg::Variable(var_name) => {
                    if table.is_string(var_name.clone()) {
                        let string_loc = table.get_string_var_location(var_name.clone());
                        Instruction::load_string_arg_reg(string_loc, i)
                    } else {
                        let var_loc = table.get_num_var_location(var_name.clone());
                        Instruction::move_to_arg_reg(InstOpValue::Writable(var_loc.clone()), i)
                    }
                }
            });
            continue;
        }
        if i == args.len() - 1 {
            instructions.push(Instruction::Comment(format!(
                "storing {} function arguments on stack",
                args.len() - ARGUMENT_REGISTERS.len()
            )));
        }
        // If we have more than 6 arguments, we push them to the stack in REVERSE order.
        stack_pushes.push(arg.clone());
    }

    // Whenever we push onto the stack, we need to allocate a dummy var in the table; this keeps our memory locations consistent with the stack pointer changes from `push` instructions.

    // If we have an odd number of extra stack pushes, we need to push 0 for stack pointer alignment reasons. We need to do this *first* (the called function accesses arguments from the top of the stack going down).
    let mut num_stack_pushes = stack_pushes.len();
    if stack_pushes.len() % 2 == 1 {
        instructions.push(Instruction::push_stack_dummy());
        table.allocate_dummy_var();
        num_stack_pushes += 1;
    }
    instructions.push(Instruction::Comment(format!(
        "Being pushed to stack: {:?}",
        stack_pushes
    )));
    for arg in stack_pushes.iter().rev() {
        instructions.extend(match arg {
            MethodCallArg::Literal(imm) => {
                vec![Instruction::stack_push(InstOpValue::Constant(*imm))]
            }
            MethodCallArg::Variable(var_name) => {
                if table.is_string(var_name.clone()) {
                    let string_loc = table.get_string_var_location(var_name.clone());
                    Instruction::push_string_stack(string_loc)
                } else {
                    println!("Looking up location of {}", var_name);
                    let var_loc = table.get_num_var_location(var_name.clone());
                    vec![
                        Instruction::Comment(format!("Location is {:?}", var_loc)),
                        Instruction::stack_push_from_loc(var_loc),
                    ]
                }
            }
        });
        table.allocate_dummy_var();
    }

    // If we are using printf, we need to move 0 into %rax.
    if func_label.name.clone() == "printf" {
        instructions.push(Instruction::zero_rax())
    }

    // Call the function!
    instructions.push(Instruction::call_func(func_label.clone()));

    // The called function will reset the stack pointer to be what it was right before the `call` instruction. But before we do anything, we need to get rid of all of the stack space from pushing arguments onto the stack.
    // TODO: extra instruction when num_stack_pushes = 0
    instructions.push(Instruction::Comment(String::from(
        "restoring stack pointer to before pushing function arguments on stack",
    )));
    // Update the table
    for _ in 0..num_stack_pushes {
        table.deallocate_latest();
    }
    // And then update the stack pointer
    instructions.push(Instruction::dealloc_stack_var_space(num_stack_pushes));

    // Use the return value; move from %rax to destination location
    if let Some(loc) = dest_location {
        instructions.push(Instruction::reg_to_location(RegisterId::Rax, loc));
    }

    // Restore our caller-saved registers. We need to pop in *opposite* order.
    for reg_id in regs_to_save.iter().rev() {
        instructions.push(Instruction::stack_pop(Location::make_register(*reg_id)));
    }

    instructions
}
