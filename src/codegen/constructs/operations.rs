use crate::{
    codegen::{
        traits::ToX86,
        types::{
            instructions::*,
            locations::{Location, StackManager},
            registers::RegisterId,
            immediates::Immediate,
        },
    },
    ssa::types::CfgLiteral,
    ir::types::*,
    regalloc::types::{SsaRegValue, SsaRegVariable},
    
    ssa::types::SsaVariable,
};
use fastdivide::DividerU64;

// scuffed but works
static mut COND_LABEL_COUNTER: usize = 0;

// Helper function to check if a value is a power of 2 and return its shift amount
fn is_power_of_2(value: i64) -> Option<usize> {
    if value > 0 && (value & (value - 1)) == 0 {
        Some(value.trailing_zeros() as usize)
    } else {
        None
    }
}

fn generate_magic_div_instructions(
    table: &mut StackManager,
    dest: SsaRegVariable,
    left: SsaRegValue,
    magic: u64,
    shift: u8,
) -> Vec<Instruction> {
    let mut instructions = Vec::new();
    let (dest_location, _) = dest.to_location(table);

    // Check if rax or rdx is clobbered by any of our operands
    let is_clobbered = |val: &SsaRegValue, clobbered_id: RegisterId| -> Option<SsaVariable> {
        if let SsaRegValue::Variable(SsaRegVariable {
            dest_reg: Some(reg_id),
            ssa_var,
        }) = val
        {
            if *reg_id == clobbered_id {
                Some(ssa_var.clone())
            } else {
                None
            }
        } else {
            None
        }
    };

    // Save rax and rdx if they're in use
    for clobbered_id in [RegisterId::Rax, RegisterId::Rdx] {
        instructions.push(Instruction::stack_push(InstOpValue::make_register(
            clobbered_id,
        )));
        let mut conflict = false;
        if let Some(var) = is_clobbered(&left, clobbered_id) {
            table.allocate_var(var);
            conflict = true;
        }
        if !conflict {
            table.allocate_dummy_var();
        }
    }

    // Convert left to InstOpValue after checking for clobbering
    let left = left.to_inst_op_value(table.clone());

    // Move left operand to rax (required for mul)
    instructions.push(Instruction::move_to_rax(left.clone()));

    // Zero-extend rax into rdx:rax (rdx = 0 for unsigned)
    instructions.push(Instruction::make_mov(
        InstOpValue::make_int_immediate(0),
        Location::make_rdx(),
    ));

    // Move magic number to scratch1
    instructions.push(Instruction::MoveLongImmediate {
        immediate_val: magic,
        dest: RegisterId::R10,
    });

    // Multiply rax by scratch1 (result will be in rdx:rax)
    instructions.push(Instruction::ArithOp {
        suffix: InstOpSize::QuadWord,
        inst: ArithOpInst::Special {
            op: SpecialOp::UnsignedMultiply,
            source: InstOpValue::make_scratch1(),
        },
    });

    // Move high bits (rdx) to scratch2 to avoid overwriting
    instructions.push(Instruction::make_mov(
        InstOpValue::make_rdx(),
        Location::make_scratch2(),
    ));

    // Shift right by shift amount (using logical shift for unsigned division)
    instructions.push(Instruction::ArithOp {
        suffix: InstOpSize::QuadWord,
        inst: ArithOpInst::Shift {
            op: ShiftOp::ShiftRightLogical,
            bits: shift as usize,
            dest: Location::make_scratch2(),
        },
    });

    // Restore rax and rdx in reverse order
    instructions.push(Instruction::stack_pop(Location::make_rdx()));
    instructions.push(Instruction::stack_pop(Location::make_rax()));
    table.deallocate_latest();
    table.deallocate_latest();

    // Move result to destination after restoring registers
    instructions.push(Instruction::make_mov(
        InstOpValue::make_scratch2(),
        dest_location,
    ));

    instructions
}

pub fn assemble_binop(
    table: &mut StackManager,
    dest: SsaRegVariable,
    op: IrBinaryOperator,
    left: SsaRegValue,
    right: SsaRegValue,
    block_conditional: Option<(SsaRegVariable, Option<IrComparisonOp>)>,
) -> Vec<Instruction> {
    let mut instructions = vec![Instruction::Comment(format!(
        "binary operation result for variable {}",
        dest.clone()
    ))];

    instructions.extend(match op.clone() {
        IrBinaryOperator::Arithmetic(op) => arith_inst_sequence(table, &op, dest, left, right),
        IrBinaryOperator::Logical(op) => logical_op_sequence(table, &op, dest, left, right),
        IrBinaryOperator::Comparison(op) => {
            compare_op_sequence(table, &op, dest, left, right, block_conditional)
        }
    });

    instructions
}

// will overwrite %rax and %rdx if op is Divide or Modulo
// so first, we need to save rax and rdx
fn arith_inst_sequence(
    table: &mut StackManager,
    op: &IrArithmeticOp,
    dest: SsaRegVariable,
    left: SsaRegValue,
    right: SsaRegValue,
) -> Vec<Instruction> {
    let mut instructions = Vec::new();
    // If we need to do division, logic is different!
    if matches!(op, IrArithmeticOp::Divide | IrArithmeticOp::Modulo) {
        if let SsaRegValue::Literal(CfgLiteral::Int(value)) = &right {
            if let Some(shift_amount) = is_power_of_2(*value as i64) {
                // For division by power of 2, use arithmetic right shift
                instructions.push(Instruction::Comment(format!(
                    "Division by power of 2: {}",
                    value
                )));
                if matches!(op, IrArithmeticOp::Divide) {
                    // Move left operand into scratch1
                    instructions.push(Instruction::move_to_scratch1(left.to_inst_op_value(table.clone())));
                    
                    // Do arithmetic right shift
                    instructions.push(Instruction::ArithOp {
                        suffix: InstOpSize::QuadWord,
                        inst: ArithOpInst::Shift {
                            op: ShiftOp::ShiftRightArith,
                            bits: shift_amount,
                            dest: Location::make_scratch1(),
                        },
                    });

                    // Move result to destination
                    let (dest_location, is_numeric) = dest.to_location(table);
                    assert!(is_numeric);
                    instructions.push(Instruction::make_mov(
                        InstOpValue::make_scratch1(),
                        dest_location,
                    ));
                    
                    return instructions;
                } else {
                    // For modulo by power of 2, use bitwise AND with (2^n - 1)
                    // Move left operand into scratch1
                    instructions.push(Instruction::move_to_scratch1(left.to_inst_op_value(table.clone())));
                    
                    // AND with (2^n - 1)
                    let mask = (1 << shift_amount) - 1;
                    instructions.push(Instruction::ArithOp {
                        suffix: InstOpSize::QuadWord,
                        inst: ArithOpInst::Binary {
                            op: BinaryOp::BitwiseAnd,
                            source: InstOpValue::make_int_immediate(mask as i32),
                            dest: Location::make_scratch1(),
                        },
                    });

                    // Move result to destination
                    let (dest_location, is_numeric) = dest.to_location(table);
                    assert!(is_numeric);
                    instructions.push(Instruction::make_mov(
                        InstOpValue::make_scratch1(),
                        dest_location,
                    ));
                    
                    return instructions;
                }
            }
        }

        // Try magic division for non-power-of-2 divisors, but only for division
        if matches!(op, IrArithmeticOp::Divide) {
            if let SsaRegValue::Literal(CfgLiteral::Int(divisor)) = &right {
                if *divisor > 0 {
                    let divider = DividerU64::divide_by(*divisor as u64);
                    if let DividerU64::Fast { magic, shift } = divider {
                        let mut instructions = Vec::new();
                        instructions.push(Instruction::Comment(format!(
                            "Magic division for divisor {}: magic={}, shift={}",
                            divisor, magic, shift
                        )));
                        instructions.extend(generate_magic_div_instructions(table, dest, left, magic, shift));
                        return instructions;
                    }
                }
            }
        }

        // Add comment indicating normal division path
        instructions.push(Instruction::Comment(String::from("Using normal division")));

        // Push rax and rdx to the stack -- do this *before* evaluating the locations and InstOpValues, because those could be on the stack
        let is_clobbered = |val: &SsaRegValue, clobbered_id: RegisterId| -> Option<SsaVariable> {
            if let SsaRegValue::Variable(SsaRegVariable {
                dest_reg: Some(reg_id),
                ssa_var,
            }) = val
            {
                if *reg_id == clobbered_id {
                    Some(ssa_var.clone())
                } else {
                    None
                }
            } else {
                None
            }
        };
        for clobbered_id in [RegisterId::Rax, RegisterId::Rdx] {
            instructions.push(Instruction::stack_push(InstOpValue::make_register(
                clobbered_id,
            )));
            let mut conflict = false;
            for val in [left.clone(), right.clone()] {
                if let Some(var) = is_clobbered(&val, clobbered_id) {
                    table.allocate_var(var);
                    conflict = true;
                    break;
                }
            }
            if !conflict {
                table.allocate_dummy_var();
            }
        }

        // instructions.push(Instruction::stack_push(InstOpValue::make_rax()));
        // instructions.push(Instruction::stack_push(InstOpValue::make_rdx()));
        // table.allocate_dummy_var();
        // table.allocate_dummy_var();
        // let mut mapping = HashMap::new();
        // mapping.insert(RegisterId::Rax, InstOpValue::make_rax());
        // mapping.insert(RegisterId::Rdx, InstOpValue::make_rdx());
        // // If either of left or right are rax or rdx, we also push them to the stack.
        // let mut num_pushes = 0;
        // for val in [left.clone(), right.clone()] {
        //     if let SsaRegValue::Variable(SsaRegVariable {
        //         dest_reg: Some(reg_id),
        //         ssa_var,
        //     }) = val
        //     {
        //         if let Some(op_value) = mapping.get(&reg_id) {
        //             instructions.push(Instruction::Comment(format!(
        //                 "{:?} was clobbered by {}, so we push it to the stack",
        //                 reg_id, ssa_var
        //             )));
        //             instructions.push(Instruction::stack_push(op_value.clone()));
        //             table.allocate_var(ssa_var);
        //             num_pushes += 1;
        //         }
        //     }
        // }
        let left = left.to_inst_op_value(table.clone());
        let right = right.to_inst_op_value(table.clone());
        instructions.push(Instruction::Comment(format!(
            "{} <- {} divop {}",
            dest,
            left.to_x86(),
            right.to_x86(),
        )));
        // Here, we will need the idiv instruction, which will overwrite %rax and %rdx. Move the left operand into the %rax register.
        // first, move the right source into scratch1 to avoid clobbering
        instructions.push(Instruction::move_to_scratch1(right.clone()));
        instructions.push(Instruction::move_to_rax(left.clone()));
        // Sign-extend %rax into %rdx:%rax
        instructions.push(Instruction::rax_sign_extend());
        // Use idiv, dividing %rax by scratch1
        instructions.push(Instruction::idivide(InstOpValue::make_scratch1()));
        // If the dest location is clobbered by %rax or %rdx, we'll set it correctly here but then it will be overwritten by the call to idiv.
        // So let's just move the result to a scratch register.
        // Take %rax for quotient and %rdx for remainder
        instructions.push(match op {
            IrArithmeticOp::Divide => Instruction::take_quotient(Location::make_scratch1()),
            IrArithmeticOp::Modulo => Instruction::take_remainder(Location::make_scratch1()),
            _ => unreachable!(),
        });
        // If there was any clobbering, we need to take stuff off the stack.
        // for _ in 0..num_pushes {
        //     table.deallocate_latest();
        // }
        // instructions.push(Instruction::dealloc_stack_var_space(num_pushes));

        // Pop rax and rdx from the stack -- reverse order!
        instructions.push(Instruction::stack_pop(Location::make_rdx()));
        instructions.push(Instruction::stack_pop(Location::make_rax()));
        table.deallocate_latest();
        table.deallocate_latest();

        // We calculate the dest location and move into it at the very end, after popping rax and rdx from the stack. This is because the destination location might be clobbered by rax or rdx.
        let (dest_location, is_numeric) = dest.to_location(table);
        assert!(is_numeric);
        instructions.extend(Instruction::move_sequence(
            InstOpValue::make_scratch1(),
            dest_location,
        ));
        return instructions;
    }

    let (dest_location, is_numeric) = dest.to_location(table);
    assert!(is_numeric);
    let mut left = left.to_inst_op_value(table.clone());
    let mut right = right.to_inst_op_value(table.clone());

    // The arithmetic x86 instructions operate on `source` and `dest`, and change `dest` in-place.
    // The only disallowed things are immediate and immediate, and memory and memory.
    // Everything else is fair game.
    // Version 2: move `left` into scratch1, and operate directly on scratch1.

    // Otherwise, we don't need to modify any locations beyond what was passed in.
    // Move the left operand into scratch1
    // Check if left is a constant power of 2 and the operation is multiply
    if *op == IrArithmeticOp::Multiply {
        if let InstOpValue::Constant(Immediate { value, .. }) = &left {
            if value.is_positive() && value.count_ones() == 1 {
                // Left is a power of 2, swap left and right for optimization
                let temp = left.clone();
                left = right.clone();
                right = temp.clone();
            }
        }
    }
    
    let mut already_in_register = false;
    let dest = if let Location::Register(reg) = dest_location {
        // Check if right is a variable stored in a register that would be clobbered by dest
        if let InstOpValue::Writable(Location::Register(right_reg)) = &right {
            if right_reg.id == reg.id {
                instructions.push(Instruction::move_to_scratch1(left.clone()));
                Location::make_scratch1()
            } else {
                already_in_register = true;
                instructions.push(Instruction::move_to_reg(left.clone(), reg.id));
                Location::Register(reg)
            }
        } else {
            already_in_register = true;
            instructions.push(Instruction::move_to_reg(left.clone(), reg.id));
            Location::Register(reg)
        }
    } else {
        // If the dest is a memory location, we need to move it to a scratch register first.
        instructions.push(Instruction::move_to_scratch1(left.clone()));
        Location::make_scratch1()
    };
    // Move the right operand into scratch2
    // instructions.push(Instruction::move_to_scratch2(right.clone()));
    // Perform the instruction on scratch1 and scratch2 -- result stored in scratch1
    // Check if we can optimize multiplication by a power of 2 into a left shift

    if *op == IrArithmeticOp::Multiply {
        // Check if right is a constant power of 2
        if let InstOpValue::Constant(Immediate { value, .. }) = &right {
            if value.is_positive() && value.count_ones() == 1 {
                let shift_amount = value.trailing_zeros() as i64;
                instructions.push(Instruction::ArithOp {
                    suffix: InstOpSize::QuadWord,
                    inst: ArithOpInst::Shift {
                        op: ShiftOp::ShiftLeft,
                        bits: shift_amount as usize,
                        dest: dest,
                    },
                });
                if !already_in_register {
                    instructions.push(Instruction::make_mov(
                        InstOpValue::make_scratch1(),
                        dest_location.clone(),
                    ));
                }
                return instructions;
            }
        }
    }

    instructions.push(Instruction::ArithOp {
        suffix: InstOpSize::QuadWord,
        inst: ArithOpInst::Binary {
            op: match op {
                IrArithmeticOp::Add => BinaryOp::Add,
                IrArithmeticOp::Subtract => BinaryOp::Subtract,
                IrArithmeticOp::Multiply => BinaryOp::Multiply,
                _ => unreachable!(), // div and modulo already covered
            },
            source: right,
            dest: dest,
        },
    });
    // Move scratch1 to dest location
    if !already_in_register {
        instructions.push(Instruction::make_mov(
            InstOpValue::make_scratch1(),
            dest_location.clone(),
        ));
    }
    
    
    // The arithmetic x86 instructions operate on `source` and `dest`, and change `dest` in-place.
    // The only disallowed things are immediate and immediate, and memory and memory.
    // Everything else is fair game.
    // Version 2: move `left` into scratch1, and operate directly on scratch1.

    // Otherwise, we don't need to modify any locations beyond what was passed in.
    // Move the left operand into scratch1
    /*
    instructions.push(Instruction::move_to_scratch1(left.clone()));
    // Move the right operand into scratch2
    // instructions.push(Instruction::move_to_scratch2(right.clone()));
    // Perform the instruction on scratch1 and scratch2 -- result stored in scratch1
    instructions.push(Instruction::ArithOp {
        suffix: InstOpSize::QuadWord,
        inst: ArithOpInst::Binary {
            op: match op {
                IrArithmeticOp::Add => BinaryOp::Add,
                IrArithmeticOp::Subtract => BinaryOp::Subtract,
                IrArithmeticOp::Multiply => BinaryOp::Multiply,
                _ => unreachable!(), // div and modulo already covered
            },
            source: right,
            dest: Location::make_scratch1(),
        },
    });
    // Move scratch1 to dest location
    instructions.push(Instruction::make_mov(
        InstOpValue::make_scratch1(),
        dest_location.clone(),
    ));
    */

    instructions
}

// Left and right must contain boolean values, so either 0 or 1.
// Uses scratch1 and scratch2.
fn logical_op_sequence(
    table: &mut StackManager,
    op: &IrLogicalOp,
    dest: SsaRegVariable,
    left: SsaRegValue,
    right: SsaRegValue,
) -> Vec<Instruction> {
    // let mut instructions = Vec::new();
    let (dest_location, is_numeric) = dest.to_location(table);
    assert!(is_numeric);
    let left = left.to_inst_op_value(table.clone()).clone();
    let right = right.to_inst_op_value(table.clone()).clone();

    let mut instructions = vec![
        // Move left into scratch1, and right into scratch2.
        Instruction::move_to_scratch1(left.clone()),
        Instruction::move_to_scratch2(right.clone()),
        // Perform either AND or OR on scratch1, scratch2
        Instruction::ArithOp {
            suffix: InstOpSize::QuadWord,
            inst: ArithOpInst::Binary {
                op: match op {
                    IrLogicalOp::And => BinaryOp::BitwiseAnd,
                    IrLogicalOp::Or => BinaryOp::BitwiseOr,
                },
                source: InstOpValue::make_scratch2(),
                dest: Location::make_scratch1(),
            },
        },
    ];

    // Test the result: scratch1, scratch1
    instructions.push(Instruction::test_scratch1());

    // Move $1 (true) into destination, only if scratch1 was 1 (true)

    // cmovnz $1, dest
    instructions.extend(Instruction::cmovnz_sequence(
        InstOpValue::make_int_immediate(1),
        dest_location.clone(),
        unsafe { format!("skip_write_{}", COND_LABEL_COUNTER) },
    ));
    unsafe {
        COND_LABEL_COUNTER += 1;
    }
    // Or if the AND did not succeed, we move in 0
    // cmovz $0, dest
    instructions.extend(Instruction::cmovz_sequence(
        InstOpValue::make_int_immediate(0),
        dest_location.clone(),
        unsafe { format!("skip_write_{}", COND_LABEL_COUNTER) },
    ));
    unsafe {
        COND_LABEL_COUNTER += 1;
    }

    instructions
}

// uses scratch1 and scratch2
fn compare_op_sequence(
    table: &mut StackManager,
    op: &IrComparisonOp,
    dest: SsaRegVariable,
    left: SsaRegValue,
    right: SsaRegValue,
    block_conditional: Option<(SsaRegVariable, Option<IrComparisonOp>)>,
) -> Vec<Instruction> {
    let (dest_location, is_numeric) = dest.to_location(table);
    assert!(is_numeric);
    let left = left.to_inst_op_value(table.clone());
    let right = right.to_inst_op_value(table.clone());

    let mut instructions = Vec::new();
    // Do cmp directly on the operands.
    // TODO: (memory, memory) and (immediate, immediate) is not allowed for compare instruction.
    // if we have like a < b
    // then
    instructions.extend(match (right.clone(), left.clone()) {
        (
            InstOpValue::Writable(Location::Memory(_)),
            InstOpValue::Writable(Location::Memory(_)),
        )
        | (_, InstOpValue::Constant(_)) => {
            // Need to move one into a scratch register first.
            vec![
                Instruction::make_mov(left, Location::make_scratch1()),
                Instruction::compare(right, InstOpValue::make_scratch1()),
            ]
        }
        // The right value can't be an immediate.
        // (_, InstOpValue::Constant(_)) => {
        //     vec![
        //         Instruction::make_mov(right, Location::make_scratch1()),
        //         Instruction::compare(left, InstOpValue::make_scratch1()),
        //     ]
        // }
        _ => {
            vec![Instruction::compare(right, left)]
        }
    });
    // CSE means the same comparison op could be used in multiple places.
    // So we can't avoid storing the result.
    // if let Some((block_cond_var, cond_op)) = block_conditional {

    //     if block_cond_var == dest {
    //         assert_eq!(cond_op, Some(op).cloned());
    //         return instructions;
    //     }
    // }
    // Move 0 into scratch1, and 1 into scratch2.
    instructions.push(Instruction::make_mov(
        InstOpValue::make_int_immediate(0),
        Location::make_scratch1(),
    ));
    instructions.push(Instruction::make_mov(
        InstOpValue::make_int_immediate(1),
        Location::make_scratch2(),
    ));
    // Move scratch2 -> scratch1 if conditional flags are set.
    instructions.push(Instruction::make_cmov(
        op.to_cond_code(),
        InstOpValue::make_scratch2(),
        Location::make_scratch1(),
    ));
    // Move scratch1 to dest.
    instructions.push(Instruction::make_mov(
        InstOpValue::make_scratch1(),
        dest_location,
    ));

    // // Move left into scratch1, and right into scratch2.
    // instructions.push(Instruction::move_to_scratch1(left.clone()));
    // instructions.push(Instruction::move_to_scratch2(right.clone()));
    // // do cmp on S2 and S1
    // instructions.push(Instruction::cmp_scratch2_scratch1());

    // let code = op.to_cond_code();

    // // Based on the comparison flags, cmov 1 into the dest location
    // instructions.extend(Instruction::cmov_sequence(
    //     code,
    //     InstOpValue::make_int_immediate(1),
    //     dest_location.clone(),
    //     unsafe { format!("skip_write_{}", COND_LABEL_COUNTER) },
    // ));
    // unsafe {
    //     COND_LABEL_COUNTER += 1;
    // }
    // // And again based on the comparison flags, cmov{opposite code} 0 into the dest location
    // instructions.extend(Instruction::cmov_sequence(
    //     code.opposite(),
    //     InstOpValue::make_int_immediate(0),
    //     dest_location.clone(),
    //     unsafe { format!("skip_write_{}", COND_LABEL_COUNTER) },
    // ));
    // unsafe {
    //     COND_LABEL_COUNTER += 1;
    // }

    instructions
}

// Not useful right now that everything is 64-bit
// Long -> int cast needs to work!
pub fn assemble_cast(
    table: &mut StackManager,
    dest: SsaRegVariable,
    source: SsaRegValue,
) -> Vec<Instruction> {
    let (dest, is_numeric) = dest.to_location(table);
    assert!(is_numeric);
    Instruction::move_sequence(source.to_inst_op_value(table.clone()), dest)
}
