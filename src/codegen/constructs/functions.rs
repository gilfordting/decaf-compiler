use crate::cfg::types::{CfgIrImport, CfgIrMethodCall, CfgIrReturn};
use crate::codegen::traits::{Assemble, AssembleSections};
use crate::codegen::types::immediates::Immediate;
use crate::codegen::types::instructions::{ArithOpInst, BinaryOp, InstOpSize};
use crate::codegen::types::labels::{BlockLabelMapping, Label};
use crate::codegen::types::locations::{AsmLookupTable, Location};
use crate::codegen::types::program::CodeSection;

use super::super::types::instructions::{
    DataMoveInst, InstOpValue, Instruction, JumpTarget, ProcCallInst,
};
use super::super::types::registers::{Register, RegisterId, RegisterSize};

// Imports are ignored; the linker will bring them in for us. We don't need to do `extern func_name` or whatever.
impl Assemble for CfgIrImport {
    fn to_inst_sequence(
        &self,
        _table: &AsmLookupTable,
        _mapping: &BlockLabelMapping,
    ) -> Vec<Instruction> {
        vec![]
    }
}

impl Assemble for CfgIrReturn {
    fn to_inst_sequence(
        &self,
        table: &AsmLookupTable,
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

        // Call the `ret` instruction
        instructions.push(Instruction::Return);

        instructions
    }
}

impl Assemble for CfgIrMethodCall {
    fn to_inst_sequence(
        &self,
        table: &AsmLookupTable,
        _mapping: &BlockLabelMapping,
    ) -> Vec<Instruction> {
        let func_label = Label {
            name: self.name.clone(),
        };
        let args: Vec<InstOpValue> = self
            .args
            .iter()
            .map(|arg| arg.to_inst_op_value(table))
            .collect();
        let dest_location = self
            .dest
            .as_ref()
            .map(|var| table.get_var_location(var.name.clone()));
        // TODO past phase 3: save caller-saved registers
        let regs_to_save = vec![];

        function_caller_sequence(func_label, dest_location, args, regs_to_save)
    }
}

// impl AssembleSections for CfgMethodBody {
//     fn to_inst_sections(
//         &self,
//         table: &AsmLookupTable,
//         mapping: &BlockLabelMapping,
//     ) -> Vec<CodeSection> {
//         // The first code section is special, because it's the start of the method.
//         // Function call ritual with rbp and rsp.
//         // Then, move registers to stack.
//         // Then, save callee-saved registers.

//         // The very last section is the cleanup ritual.
//         vec![]
//     }
// }

// Generates a sequence of x86 instructions that correspond to a function call.
// Places the first 6 integer/pointer parameters in registers %rdi, %rsi, %rdx, %rcx, %r8, %r9; other parameters are pushed onto the stack.
// Will save and restore the registers specified in `regs_to_save`. These must all be caller-saved registers.
// Moves the return value to `dest_location`.

// Before this function, the stack pointer must be 16-byte aligned. Guaranteed to return back to the original stack pointer after this.
pub fn function_caller_sequence(
    func_label: Label,
    dest_location: Option<Location>,
    args: Vec<InstOpValue>,
    regs_to_save: Vec<Register>,
) -> Vec<Instruction> {
    let mut instructions = Vec::new();
    // First, we need to save all caller-saved registers, as specified in regs_to_save.
    for reg in &regs_to_save {
        assert!(reg.id.is_caller_saved());
        instructions.push(Instruction::DataMovement {
            suffix: InstOpSize::QuadWord,
            inst: DataMoveInst::PushOntoStack {
                source: InstOpValue::Writable(Location::Register(reg.clone())),
            },
        });
    }

    // Next, move arguments into their respective places (registers or stack).
    // TODO past phase 3: check if already in the right place (i.e. don't move %rax to %rax)
    // TODO past phase 3: for now, we have `int`s just extended to fill a full register. If we do some wacky thing where two ints are in one register, we might need to adjust this part
    let arg_registers = vec![
        RegisterId::Rdi,
        RegisterId::Rsi,
        RegisterId::Rdx,
        RegisterId::Rcx,
        RegisterId::R8,
        RegisterId::R9,
    ];

    // Store function arguments in registers and stack
    // If we store stuff on the stack, record how many times we pushed.
    let mut num_stack_pushes = 0;
    for (i, arg) in args.iter().enumerate() {
        if i < arg_registers.len() {
            instructions.push(Instruction::DataMovement {
                suffix: InstOpSize::QuadWord,
                inst: DataMoveInst::Move {
                    source: arg.clone(),
                    dest: Location::Register(Register {
                        id: arg_registers[i],
                        size: RegisterSize::QuadWord,
                    }),
                },
            });
            continue;
        }
        // If we have more than 6 arguments, we push them to the stack.
        instructions.push(Instruction::DataMovement {
            suffix: InstOpSize::QuadWord,
            inst: DataMoveInst::PushOntoStack {
                source: arg.clone(),
            },
        });
        num_stack_pushes += 1;
    }

    // If the number of stack pushes is an odd number, we don't want to invoke `call`, because the stack pointer is not 16-byte aligned. Push something random (here, it's an immediate of $0).
    if num_stack_pushes % 2 == 1 {
        instructions.push(Instruction::DataMovement {
            suffix: InstOpSize::QuadWord,
            inst: DataMoveInst::PushOntoStack {
                source: InstOpValue::Constant(Immediate { value: 0 }),
            },
        });
        num_stack_pushes += 1;
    }

    // If we are using printf, we need to move 0 into %rax.
    if func_label.name.clone() == "printf" {
        instructions.push(Instruction::DataMovement {
            suffix: InstOpSize::QuadWord,
            inst: DataMoveInst::Move {
                source: InstOpValue::Constant(Immediate { value: 0 }),
                dest: Location::Register(Register::make(RegisterId::Rax)),
            },
        })
    }

    // Call the function!
    instructions.push(Instruction::ProcCall(ProcCallInst::Call(
        JumpTarget::Label(func_label.clone()),
    )));

    // Use the return value; move from %rax to destination location
    if let Some(loc) = dest_location {
        instructions.push(Instruction::DataMovement {
            suffix: InstOpSize::QuadWord,
            inst: DataMoveInst::Move {
                source: InstOpValue::Writable(Location::Register(Register::make(RegisterId::Rax))),
                dest: loc,
            },
        });
    }

    // If we pushed arguments onto the stack, we need to reset the stack pointer.
    instructions.push(Instruction::ArithOp {
        suffix: InstOpSize::QuadWord,
        inst: ArithOpInst::Binary {
            op: BinaryOp::Add,
            source: InstOpValue::Constant(Immediate {
                value: num_stack_pushes * 8, // each argument that was pushed was 8 bytes
            }),
            dest: Location::Register(Register::make(RegisterId::Rsp)),
        },
    });

    // Restore our caller-saved registers. We need to pop in *opposite* order.
    for reg in regs_to_save.iter().rev() {
        instructions.push(Instruction::DataMovement {
            suffix: InstOpSize::QuadWord,
            inst: DataMoveInst::PopOffStack {
                dest: Location::Register(reg.clone()),
            },
        });
    }

    instructions
}

// TODO: how do we put this under a label,
// pub fn function_callee_sequence()

// to write a function, need to write some code to create and destroy the stack frame
// save callee-saved registers

// pub fn function_body_sequence(
//     func_name: Label,
//     regs_to_save: Vec<Register>,
// )
// TODO: finish
// callee
