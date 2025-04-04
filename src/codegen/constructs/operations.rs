use crate::{
    cfg::types::*,
    codegen::{
        traits::Assemble,
        types::{
            immediates::Immediate,
            instructions::*,
            labels::BlockLabelMapping,
            locations::{AsmLookupTable, Location},
            registers::*,
        },
    },
    ir::types::*,
};

impl CfgIrBinaryOp {
    pub fn to_inst_op_values(&self, table: &AsmLookupTable) -> (InstOpValue, InstOpValue) {
        (
            self.left.to_inst_op_value(table),
            self.right.to_inst_op_value(table),
        )
    }
}

impl Assemble for CfgIrBinaryOp {
    // Assume we have some data structure that can map variable names to locations: either memory locations or registers.
    // For Phase 3, all variable names get mapped to stack locations. Thus, we don't have to worry about register allocation stuff. TODO: fix
    // TODO: also fix for condition codes

    fn to_inst_sequence(
        &self,
        table: &AsmLookupTable,
        _mapping: &BlockLabelMapping,
    ) -> Vec<Instruction> {
        let mut instructions = vec![Instruction::Comment(format!(
            "binary operation result for variable {}",
            self.dest.name.clone()
        ))];
        let dest_location = table.get_var_location(self.dest.name.clone());
        let (left_val, right_val) = self.to_inst_op_values(table);
        instructions.extend(match self.op.clone() {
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
        // Here, we will need the idiv instruction, which will overwrite %rax and %rdx. Move the left operand into the %rax register.
        instructions.push(Instruction::DataMovement {
            suffix: InstOpSize::QuadWord, // TODO: fix if non-long
            inst: DataMoveInst::Move {
                source: left.clone(),
                dest: Location::Register(Register {
                    id: RegisterId::Rax,
                    size: RegisterSize::QuadWord, // TODO: fix if non-long
                }),
            },
        });
        // Sign-extend %rax into %rdx:%rax
        instructions.push(Instruction::DataMovement {
            suffix: InstOpSize::QuadWord,
            inst: DataMoveInst::ConvertQtoO,
        });
        // Use idiv, dividing %rax by right
        instructions.push(Instruction::ArithOp {
            suffix: InstOpSize::QuadWord,
            inst: ArithOpInst::Special {
                op: SpecialOp::Divide,
                source: right.clone(),
            },
        });
        // Take %rax for quotient and %rdx for remainder
        instructions.push(Instruction::DataMovement {
            suffix: InstOpSize::QuadWord,
            inst: DataMoveInst::Move {
                source: InstOpValue::Writable(Location::Register(Register {
                    id: match op {
                        IrArithmeticOp::Divide => RegisterId::Rax,
                        IrArithmeticOp::Modulo => RegisterId::Rdx,
                        _ => unreachable!(),
                    },
                    size: RegisterSize::QuadWord,
                })),
                dest: dest_location.clone(),
            },
        });

        return instructions;
    }

    // Otherwise, we don't need to modify any locations beyond what was passed in.
    // Move the left operand into the destination location
    instructions.push(Instruction::DataMovement {
        suffix: InstOpSize::QuadWord,
        inst: DataMoveInst::Move {
            source: left.clone(),
            dest: dest_location.clone(),
        },
    });
    // Perform the requisite instruction on the destination location
    instructions.push(Instruction::ArithOp {
        suffix: InstOpSize::QuadWord,
        inst: ArithOpInst::Binary {
            op: match op {
                IrArithmeticOp::Add => BinaryOp::Add,
                IrArithmeticOp::Subtract => BinaryOp::Subtract,
                IrArithmeticOp::Multiply => BinaryOp::Multiply,
                _ => unreachable!(), // div and modulo already covered
            },
            source: right.clone(),
            dest: dest_location.clone(),
        },
    });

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
    let mut instructions = Vec::new();
    let rax_location = Location::Register(Register::make(RegisterId::Rax));
    let rcx_location = Location::Register(Register::make(RegisterId::Rcx));
    // Move left into rax, and right into rcx.
    instructions.push(Instruction::DataMovement {
        suffix: InstOpSize::QuadWord,
        inst: DataMoveInst::Move {
            source: left.clone(),
            dest: rax_location.clone(),
        },
    });
    instructions.push(Instruction::DataMovement {
        suffix: InstOpSize::QuadWord,
        inst: DataMoveInst::Move {
            source: right.clone(),
            dest: rcx_location.clone(),
        },
    });
    // Perform either AND or OR on rax, rcx
    instructions.push(Instruction::ArithOp {
        suffix: InstOpSize::QuadWord,
        inst: ArithOpInst::Binary {
            op: match op {
                IrLogicalOp::And => BinaryOp::BitwiseAnd,
                IrLogicalOp::Or => BinaryOp::BitwiseOr,
            },
            source: InstOpValue::Writable(Location::Register(Register::make(RegisterId::Rax))),
            dest: rax_location.clone(),
        },
    });

    // Test the result: rax, rax
    instructions.push(Instruction::CompareTest {
        op: ComparisonOp::Test,
        source_2: InstOpValue::Writable(rax_location.clone()),
        source_1: InstOpValue::Writable(rax_location.clone()),
    });

    // Move in 0 if zero, and 1 if nonzero
    instructions.push(Instruction::Conditional(CondInst::Move {
        req: CondCodeReq::Zero,
        source: InstOpValue::Constant(Immediate { value: 0 }),
        dest: dest_location.clone(),
    }));

    instructions.push(Instruction::Conditional(CondInst::Move {
        req: CondCodeReq::NotZero,
        source: InstOpValue::Constant(Immediate { value: 1 }),
        dest: dest_location.clone(),
    }));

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
    // move into rax and rcx
    let rax_location = Location::Register(Register::make(RegisterId::Rax));
    let rcx_location = Location::Register(Register::make(RegisterId::Rcx));
    // Move left into rax, and right into rcx.
    instructions.push(Instruction::DataMovement {
        suffix: InstOpSize::QuadWord,
        inst: DataMoveInst::Move {
            source: left.clone(),
            dest: rax_location.clone(),
        },
    });
    instructions.push(Instruction::DataMovement {
        suffix: InstOpSize::QuadWord,
        inst: DataMoveInst::Move {
            source: right.clone(),
            dest: rcx_location.clone(),
        },
    });
    // do cmp on S2 and S1
    instructions.push(Instruction::CompareTest {
        op: ComparisonOp::Compare,
        source_2: InstOpValue::Writable(rax_location.clone()),
        source_1: InstOpValue::Writable(rcx_location.clone()),
    });

    // Based on the comparison flags, cmov 1 into the dest location
    instructions.push(Instruction::Conditional(CondInst::Move {
        req: match op {
            IrComparisonOp::LessThan => CondCodeReq::Less,
            IrComparisonOp::LessThanEqual => CondCodeReq::LessEqual,
            IrComparisonOp::GreaterThan => CondCodeReq::Greater,
            IrComparisonOp::GreaterThanEqual => CondCodeReq::GreaterEqual,
            IrComparisonOp::Equal => CondCodeReq::Equal,
            IrComparisonOp::NotEqual => CondCodeReq::NotEqual,
        },
        source: InstOpValue::Constant(Immediate { value: 1 }),
        dest: dest_location.clone(),
    }));

    instructions
}
