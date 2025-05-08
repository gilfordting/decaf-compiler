use crate::{
    cfg_v2::types::CfgVarType,
    codegen::{
        traits::ToX86,
        types::{
            instructions::*,
            locations::{AsmLookupTable, Location},
        },
    },
    ir::types::*,
    ssa::types::{SsaValue, SsaVariable},
};

// scuffed but works
static mut COND_LABEL_COUNTER: usize = 0;

// new functions underneath

pub fn assemble_binop(
    table: &mut AsmLookupTable,
    dest: SsaVariable,
    op: IrBinaryOperator,
    left: SsaValue,
    right: SsaValue,
) -> Vec<Instruction> {
    let left_val = left.to_inst_op_value(table);
    let right_val = right.to_inst_op_value(table);
    let mut instructions = vec![Instruction::Comment(format!(
        "binary operation result for variable {}",
        dest.clone()
    ))];
    let dest_location = table.get_num_var_location(dest.clone());
    instructions.extend(match op.clone() {
        IrBinaryOperator::Arithmetic(op) => {
            arith_inst_sequence(&op, &dest_location, &left_val, &right_val)
        }
        IrBinaryOperator::Logical(op) => {
            logical_op_sequence(&op, &dest_location, &left_val, &right_val)
        }
        IrBinaryOperator::Comparison(op) => {
            compare_op_sequence(&op, &dest_location, &left_val, &right_val)
        }
    });
    instructions
}

// will overwrite %rax and %rdx if op is Divide or Modulo
fn arith_inst_sequence(
    op: &IrArithmeticOp,
    dest_location: &Location,
    left: &InstOpValue,
    right: &InstOpValue,
) -> Vec<Instruction> {
    let mut instructions = Vec::new();
    // If we need to do division, logic is different
    if matches!(op, IrArithmeticOp::Divide | IrArithmeticOp::Modulo) {
        instructions.push(Instruction::Comment(format!(
            "{} <- {} divop {}",
            dest_location.to_x86(),
            left.to_x86(),
            right.to_x86(),
        )));
        // Here, we will need the idiv instruction, which will overwrite %rax and %rdx. Move the left operand into the %rax register.
        instructions.push(Instruction::move_to_rax(left.clone()));
        // Sign-extend %rax into %rdx:%rax
        instructions.push(Instruction::rax_sign_extend());
        // Move the right source into %rcx
        instructions.push(Instruction::move_to_rcx(right.clone()));
        // Use idiv, dividing %rax by %rcx
        instructions.push(Instruction::idivide(InstOpValue::make_rcx()));
        // Take %rax for quotient and %rdx for remainder
        instructions.push(match op {
            IrArithmeticOp::Divide => Instruction::take_quotient(dest_location.clone()),
            IrArithmeticOp::Modulo => Instruction::take_remainder(dest_location.clone()),
            _ => unreachable!(),
        });
        return instructions;
    }

    // Otherwise, we don't need to modify any locations beyond what was passed in.
    // Move the left operand into %rax
    instructions.push(Instruction::move_to_rax(left.clone()));
    // Move the right operand into %rcx
    instructions.push(Instruction::move_to_rcx(right.clone()));
    // Perform the instruction on rax and rcx -- result stored in rax
    instructions.push(Instruction::ArithOp {
        suffix: InstOpSize::QuadWord,
        inst: ArithOpInst::Binary {
            op: match op {
                IrArithmeticOp::Add => BinaryOp::Add,
                IrArithmeticOp::Subtract => BinaryOp::Subtract,
                IrArithmeticOp::Multiply => BinaryOp::Multiply,
                _ => unreachable!(), // div and modulo already covered
            },
            source: InstOpValue::make_rcx(),
            dest: Location::make_rax(),
        },
    });
    // Move rax to dest location
    instructions.push(Instruction::make_mov(
        InstOpValue::make_rax(),
        dest_location.clone(),
    ));

    instructions
}

// Left and right must contain boolean values, so either 0 or 1.
// Overwrites rax and rcx.
fn logical_op_sequence(
    op: &IrLogicalOp,
    dest_location: &Location,
    left: &InstOpValue,
    right: &InstOpValue,
) -> Vec<Instruction> {
    // let mut instructions = Vec::new();
    let mut instructions = vec![
        // Move left into rax, and right into rcx.
        Instruction::move_to_rax(left.clone()),
        Instruction::move_to_rcx(right.clone()),
        // Perform either AND or OR on rax, rcx
        Instruction::ArithOp {
            suffix: InstOpSize::QuadWord,
            inst: ArithOpInst::Binary {
                op: match op {
                    IrLogicalOp::And => BinaryOp::BitwiseAnd,
                    IrLogicalOp::Or => BinaryOp::BitwiseOr,
                },
                source: InstOpValue::make_rcx(),
                dest: Location::make_rax(),
            },
        },
    ];

    // Test the result: rax, rax
    instructions.push(Instruction::test_rax());

    // Move $1 (true) into destination, only if rax was 1 (true)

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

    // // Move in 0 if zero, and 1 if nonzero
    // instructions.push(Instruction::Conditional(CondInst::Move {
    //     req: CondCodeReq::Zero,
    //     source: InstOpValue::Constant(Immediate { value: 0 }),
    //     dest: dest_location.clone(),
    // }));

    // instructions.push(Instruction::Conditional(CondInst::Move {
    //     req: CondCodeReq::NotZero,
    //     source: InstOpValue::Constant(Immediate { value: 1 }),
    //     dest: dest_location.clone(),
    // }));

    instructions
}

// uses rax and rcx
fn compare_op_sequence(
    op: &IrComparisonOp,
    dest_location: &Location,
    left: &InstOpValue,
    right: &InstOpValue,
) -> Vec<Instruction> {
    let mut instructions = Vec::new();
    // Move left into rax, and right into rcx.
    instructions.push(Instruction::move_to_rax(left.clone()));
    instructions.push(Instruction::move_to_rcx(right.clone()));
    // do cmp on S2 and S1
    instructions.push(Instruction::cmp_rcx_rax());

    let code = match op {
        IrComparisonOp::LessThan => CondCodeReq::Less,
        IrComparisonOp::LessThanEqual => CondCodeReq::LessEqual,
        IrComparisonOp::GreaterThan => CondCodeReq::Greater,
        IrComparisonOp::GreaterThanEqual => CondCodeReq::GreaterEqual,
        IrComparisonOp::Equal => CondCodeReq::Equal,
        IrComparisonOp::NotEqual => CondCodeReq::NotEqual,
    };

    // Based on the comparison flags, cmov 1 into the dest location
    instructions.extend(Instruction::cmov_sequence(
        code,
        InstOpValue::make_int_immediate(1),
        dest_location.clone(),
        unsafe { format!("skip_write_{}", COND_LABEL_COUNTER) },
    ));
    unsafe {
        COND_LABEL_COUNTER += 1;
    }
    // And again based on the comparison flags, cmov{opposite code} 0 into the dest location
    instructions.extend(Instruction::cmov_sequence(
        code.opposite(),
        InstOpValue::make_int_immediate(0),
        dest_location.clone(),
        unsafe { format!("skip_write_{}", COND_LABEL_COUNTER) },
    ));
    unsafe {
        COND_LABEL_COUNTER += 1;
    }

    instructions

    // instructions.push(Instruction::Conditional(CondInst::Move {
    //     req: match op {
    //         IrComparisonOp::LessThan => CondCodeReq::Less,
    //         IrComparisonOp::LessThanEqual => CondCodeReq::LessEqual,
    //         IrComparisonOp::GreaterThan => CondCodeReq::Greater,
    //         IrComparisonOp::GreaterThanEqual => CondCodeReq::GreaterEqual,
    //         IrComparisonOp::Equal => CondCodeReq::Equal,
    //         IrComparisonOp::NotEqual => CondCodeReq::NotEqual,
    //     },
    //     source: InstOpValue::Constant(Immediate { value: 1 }),
    //     dest: dest_location.clone(),
    // }));
}

// Not useful right now that everything is 64-bit
// Long -> int cast needs to work!
pub fn assemble_cast(
    table: &mut AsmLookupTable,
    dest: SsaVariable,
    source: SsaValue,
) -> Vec<Instruction> {
    if matches!(dest.var_type, CfgVarType::Int) && matches!(source.get_type(), CfgVarType::Long) {
        let mut instructions = Vec::new();
        // instructions.extend(Instruction::move_sequence(
        //     source.to_inst_op_value(table),
        //     Location::make_rax(),
        // ));
        // // movl %eax to %eax
        // instructions.push(Instruction::DataMovement {
        //     suffix: InstOpSize::DoubleWord,
        //     inst: DataMoveInst::Move {
        //         source: InstOpValue::make_eax(),
        //         dest: Location::make_eax(),
        //     },
        // });
        // // movl %eax to the destination
        // instructions.push(Instruction::DataMovement {
        //     suffix: InstOpSize::DoubleWord,
        //     inst: DataMoveInst::Move {
        //         source: InstOpValue::make_eax(),
        //         dest: table.get_num_var_location(dest.clone()),
        //     },
        // });
        instructions.extend(Instruction::move_sequence(
            source.to_inst_op_value(table),
            table.get_num_var_location(dest),
        ));
        return instructions;
    }
    Instruction::move_sequence(
        source.to_inst_op_value(table),
        table.get_num_var_location(dest.clone()),
    )
}
