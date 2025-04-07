use crate::cfg::types::{CfgIrImport, CfgIrMethodCall, CfgIrReturn, CfgIrValue};
use crate::codegen::traits::Assemble;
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

        // TODO: fix?
        // DON'T ACTUALLY CALL RET we just move return value first. need to do other things, like stack cleanup, postcall ritual, caller-saved registers
        // Call the `ret` instruction
        // instructions.push(Instruction::ProcCall(ProcCallInst::Ret));

        instructions
    }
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

        println!("{:?}", self.args);

        let args: Vec<(InstOpValue, bool)> = self
            .args
            .iter()
            .map(|arg| {
                let name = match arg {
                    CfgIrValue::Variable(var) => Some(var.name.clone()),
                    _ => None,
                };
                let is_string = name.map(|n| table.is_string(n)).unwrap_or(false);
                (arg.to_inst_op_value(table), is_string)
            })
            .collect();
        println!("{:?}", args);
        let dest_location = self
            .dest
            .as_ref()
            .map(|var| table.get_num_var_location(var.name.clone()));
        // TODO past phase 3: save caller-saved registers
        let regs_to_save = vec![];

        function_caller_sequence(table, func_label, dest_location, args, regs_to_save)
    }
}

// Generates a sequence of x86 instructions that correspond to a function call.
// Places the first 6 integer/pointer parameters in registers %rdi, %rsi, %rdx, %rcx, %r8, %r9; other parameters are pushed onto the stack.
// Will save and restore the registers specified in `regs_to_save`. These must all be caller-saved registers.
// Moves the return value to `dest_location`.

// Before this function, the stack pointer must be 16-byte aligned. Guaranteed to return back to the original stack pointer after this.
pub fn function_caller_sequence(
    table: &mut AsmLookupTable,
    func_label: Label,
    dest_location: Option<Location>,
    args: Vec<(InstOpValue, bool)>, // InstOpValue, and if it's a string
    regs_to_save: Vec<RegisterId>,
) -> Vec<Instruction> {
    let mut instructions = Vec::new();
    let mut num_stack_pushes: usize = 0;
    // First, we need to save all caller-saved registers, as specified in regs_to_save.
    instructions.push(Instruction::Comment(String::from(
        "save caller-saved registers",
    )));
    for reg_id in &regs_to_save {
        assert!(reg_id.is_caller_saved());
        instructions.push(Instruction::stack_push(InstOpValue::make_register(*reg_id)));
        num_stack_pushes += 1;
    }

    // Next, move arguments into their respective places (registers or stack).
    // TODO past phase 3: check if already in the right place (i.e. don't move %rax to %rax)
    // TODO past phase 3: for now, we have `int`s just extended to fill a full register. If we do some wacky thing where two ints are in one register, we might need to adjust this part

    // Store function arguments in registers and stack
    // If we store stuff on the stack, record how many times we pushed.
    for (i, (arg, arg_is_string)) in args.iter().enumerate() {
        if i < ARGUMENT_REGISTERS.len() {
            if i == 0 {
                instructions.push(Instruction::Comment(format!(
                    "storing {} function arguments in registers",
                    args.len().min(ARGUMENT_REGISTERS.len())
                )));
            }
            // Move local variables into argument registers
            instructions.push(if *arg_is_string {
                Instruction::load_string_arg_reg(arg.clone(), i)
            } else {
                Instruction::move_to_arg_reg(arg.clone(), i)
            });
            continue;
        }
        if i == ARGUMENT_REGISTERS.len() {
            instructions.push(Instruction::Comment(format!(
                "storing {} function arguments on stack",
                i - ARGUMENT_REGISTERS.len() + 1
            )));
        }
        // If we have more than 6 arguments, we push them to the stack.
        if *arg_is_string {
            instructions.extend(Instruction::load_string_stack(arg.clone()));
        } else {
            instructions.push(Instruction::stack_push(arg.clone()));
        }

        num_stack_pushes += 1;
    }

    // If the number of stack pushes is an odd number, we don't want to invoke `call`, because the stack pointer is not 16-byte aligned. Push something random (here, it's an immediate of $0).
    if num_stack_pushes % 2 == 1 {
        instructions.push(Instruction::push_stack_dummy());
        num_stack_pushes += 1;
    }

    // If we are using printf, we need to move 0 into %rax.
    if func_label.name.clone() == "printf" {
        instructions.push(Instruction::zero_rax())
    }

    // Call the function!
    instructions.push(Instruction::call_func(func_label.clone()));
    // `call` implicitly puts stuff on the stack, so we need to add dummies
    // TODO: we don't actually need to, because after this instruction we need to assume that it returned properly.
    // instructions.push(Instruction::Comment(String::from(
    //     "Allocating dummy variable because `call` changes stack",
    // )));
    //
    // table.allocate_dummy_var();
    // This gets deallocated by `ret` later

    // Use the return value; move from %rax to destination location
    if let Some(loc) = dest_location {
        instructions.push(Instruction::reg_to_location(RegisterId::Rax, loc));
    }

    // If we pushed arguments onto the stack, we need to reset the stack pointer.
    instructions.push(Instruction::dealloc_stack_var_space(num_stack_pushes));

    // Restore our caller-saved registers. We need to pop in *opposite* order.
    for reg_id in regs_to_save.iter().rev() {
        instructions.push(Instruction::stack_pop(Location::make_register(*reg_id)));
    }

    instructions
}
