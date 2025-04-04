// Factory functions for the remaining datatypes.
// Program, DataSection, CodeSection, MethodBody, CodeBlock.

// Program is just a wrapper around DataSection and CodeSection, such that .data and .text get inserted when it's rendered.
// DataSection is a wrapper around a series of DirectiveInst values: these define global constants (strings, arrays, regular unitary variables).
// CodeSection is a wrapper around MethodBody, so that each method can be spaced out and printed nicely.
// CodeBlock pretty much directly corresponds to a block in the CFG.

use super::types::{
    instructions::{DataMoveInst, InstOpSize, InstOpValue, Instruction},
    locations::Location,
    program::{CodeBlock, MethodBody},
    registers::{Register, RegisterId},
};

// MethodBody needs to do the following things:
pub fn make_method_body(label: Label, args: Vec<String>) -> MethodBody {
    let mut first_section = Vec::new();
    // Pre-call ritual:
    // pushq %rbp
    // movq  %rsp, %rbp
    let rbp_location = Location::Register(Register::make(RegisterId::Rbp));
    let rsp_location = Location::Register(Register::make(RegisterId::Rsp));
    first_section.push(Instruction::DataMovement {
        suffix: InstOpSize::QuadWord,
        inst: DataMoveInst::PushOntoStack {
            source: InstOpValue::Writable(rbp_location.clone()),
        },
    });

    first_section.push(Instruction::DataMovement {
        suffix: InstOpSize::QuadWord,
        inst: DataMoveInst::Move {
            source: InstOpValue::Writable(rsp_location.clone()),
            dest: rbp_location.clone(),
        },
    });

    // Move argument registers to the stack
}
