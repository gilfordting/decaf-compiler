// This is kinda jank. Don't use it

use crate::ast::types::*;
use std::fmt;

const INDENT: &str = "    "; // 4 spaces for each level of indentation

// Helper struct to manage indentation
struct Indented<T: fmt::Display>(usize, T);

impl<T: fmt::Display> fmt::Display for Indented<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}{}", INDENT.repeat(self.0), self.1)
    }
}

// Implement Display for the main AST Program structure
impl fmt::Display for AstProgram {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Program")?;

        write!(f, "{}Imports: ", INDENT)?;
        if !self.imports.is_empty() {
            if !self.imports.is_empty() {
                for (i, import) in self.imports.iter().enumerate() {
                    write!(f, "{}", import)?;
                    if i < self.imports.len() - 1 {
                        write!(f, ", ")?;
                    }
                }
            } else {
                write!(f, "NO IMPORTS")?;
            }
        }

        writeln!(f)?;

        if !self.fields.is_empty() {
            writeln!(f, "{}Fields:", INDENT)?;
            for field in &self.fields {
                writeln!(f, "{}", Indented(2, field))?;
            }
        }

        if !self.methods.is_empty() {
            writeln!(f, "{}Methods:", INDENT)?;
            for method in &self.methods {
                writeln!(f, "{}", Indented(2, method))?;
            }
        }
        Ok(())
    }
}

impl fmt::Display for AstImport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.name)
    }
}

impl fmt::Display for AstFieldDecl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "FieldDecl: {}", self.type_name)?;
        for var in &self.vars {
            writeln!(f, "{}", Indented(1, var))?;
        }
        Ok(())
    }
}

impl fmt::Display for AstVariable {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Variable: {}", self.name)?;
        if let Some(size) = &self.array_size {
            write!(f, "[{}]", size)?;
        }
        writeln!(f)
    }
}

impl fmt::Display for AstMethodDef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Method: {} -> {}", self.name, self.return_type)?;

        if !self.params.is_empty() {
            writeln!(f, "{}Parameters:", INDENT)?;
            for param in &self.params {
                writeln!(f, "{}", Indented(2, param))?;
            }
        }

        write!(f, "{}Body: {}", INDENT, self.body)
    }
}

impl fmt::Display for AstBlock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "Block")?;

        if !self.fields.is_empty() {
            writeln!(f, "{}Local Fields:", INDENT)?;
            for field in &self.fields {
                writeln!(f, "{}", Indented(2, field))?;
            }
        }

        if !self.statements.is_empty() {
            writeln!(f, "{}Statements:", INDENT)?;
            for stmt in &self.statements {
                writeln!(f, "{}", Indented(2, stmt))?;
            }
        }
        Ok(())
    }
}

impl fmt::Display for AstStatement {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AstStatement::Assignment(assign) => writeln!(f, "{}", assign),
            AstStatement::MethodCall(call) => writeln!(f, "{}", call),
            AstStatement::IfElse(if_else) => write!(f, "{}", if_else),
            AstStatement::ForLoop(for_loop) => write!(f, "{}", for_loop),
            AstStatement::WhileLoop(while_loop) => write!(f, "{}", while_loop),
            AstStatement::Return(ret) => writeln!(f, "{}", ret),
            AstStatement::Break(_) => writeln!(f, "Break"),
            AstStatement::Continue(_) => writeln!(f, "Continue"),
        }
    }
}

impl fmt::Display for AstParam {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Parameter: {} {}", self.typ, self.name)
    }
}

impl fmt::Display for AstAssignment {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AstAssignment::EqualAssign { var, op, value } => {
                writeln!(f, "Assignment:")?;
                writeln!(f, "{}Target: {}", INDENT, var)?;
                writeln!(f, "{}Operator: {}", INDENT, op)?;
                write!(f, "{}Value: {}", INDENT, value)
            }
            AstAssignment::Increment { var, op } => {
                writeln!(f, "Assignment:")?;
                writeln!(f, "{}Operation: {}", INDENT, op)?;
                write!(f, "{}Target: {}", INDENT, var)
            }
        }
    }
}

impl fmt::Display for AstEqualAssignType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Equal => write!(f, "="),
            Self::PlusEqual => write!(f, "+="),
            Self::MinusEqual => write!(f, "-="),
            Self::TimesEqual => write!(f, "*="),
            Self::DivideEqual => write!(f, "/="),
            Self::ModuloEqual => write!(f, "%="),
        }
    }
}

impl fmt::Display for AstIncrementType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Increment => write!(f, "++"),
            Self::Decrement => write!(f, "--"),
        }
    }
}

impl fmt::Display for AstLocation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AstLocation::Variable { name, .. } => {
                write!(f, "Variable: {}", name)
            }
            AstLocation::Array { name, index, .. } => {
                writeln!(f, "Array: {}", name)?;
                write!(f, "{}Index: {}", INDENT, index)
            }
        }
    }
}

impl fmt::Display for AstExpression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AstExpression::BinaryOp {
                op, left, right, ..
            } => {
                writeln!(f, "BinaryOp: {}", op)?;
                writeln!(f, "{}Left: {}", INDENT, left)?;
                write!(f, "{}Right: {}", INDENT, right)
            }
            AstExpression::Negation { op, expr, .. } => {
                writeln!(f, "Negation: {}", op)?;
                write!(f, "{}Expression: {}", INDENT, expr)
            }
            AstExpression::Literal(lit) => write!(f, "{}", lit),
            AstExpression::Location(loc) => write!(f, "{}", loc),
            AstExpression::MethodCall(call) => write!(f, "{}", call),
            AstExpression::Length { id, .. } => write!(f, "Length: {}", id),
            AstExpression::Cast {
                type_name, expr, ..
            } => {
                writeln!(f, "Cast: {}", type_name)?;
                write!(f, "{}Expression: {}", INDENT, expr)
            }
        }
    }
}

impl fmt::Display for AstBinaryOperator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Plus => write!(f, "+"),
            Self::Minus => write!(f, "-"),
            Self::Multiply => write!(f, "*"),
            Self::Divide => write!(f, "/"),
            Self::Modulo => write!(f, "%"),
            Self::LessThan => write!(f, "<"),
            Self::LessThanEqualTo => write!(f, "<="),
            Self::GreaterThan => write!(f, ">"),
            Self::GreaterThanEqualTo => write!(f, ">="),
            Self::Equal => write!(f, "=="),
            Self::NotEqual => write!(f, "!="),
            Self::LogicalAnd => write!(f, "&&"),
            Self::LogicalOr => write!(f, "||"),
        }
    }
}

impl fmt::Display for AstNegationType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Numerical => write!(f, "-"),
            Self::Logical => write!(f, "!"),
        }
    }
}

impl fmt::Display for AstLiteral {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AstLiteral::Int { raw_str, .. } => write!(f, "IntLiteral: {}", raw_str),
            AstLiteral::Long { raw_str, .. } => write!(f, "LongLiteral: {}", raw_str),
            AstLiteral::Char { raw_str, .. } => write!(f, "CharLiteral: {}", raw_str),
            AstLiteral::Bool { value, .. } => write!(f, "BoolLiteral: {}", value),
        }
    }
}

impl fmt::Display for AstBoolValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::True => write!(f, "true"),
            Self::False => write!(f, "false"),
        }
    }
}

impl fmt::Display for AstMethodCall {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "MethodCall: {}", self.name)?;
        if !self.args.is_empty() {
            writeln!(f, "{}Arguments:", INDENT)?;
            for arg in &self.args {
                writeln!(f, "{}", Indented(2, arg))?;
            }
        }
        Ok(())
    }
}

impl fmt::Display for AstArg {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AstArg::Expression(expr) => write!(f, "{}", expr),
            AstArg::StringLiteral { raw_str, .. } => write!(f, "StringLiteral: {}", raw_str),
        }
    }
}

impl fmt::Display for AstIfElse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "IfElse")?;
        writeln!(f, "{}Condition: {}", INDENT, self.condition)?;
        writeln!(f, "{}Then: {}", INDENT, self.if_body)?;
        if let Some(else_body) = &self.else_body {
            write!(f, "{}Else: {}", INDENT, else_body)?;
        }
        Ok(())
    }
}

impl fmt::Display for AstForLoop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "ForLoop: {}", self.loop_var)?;
        writeln!(f, "{}Initial: {}", INDENT, self.initial_val)?;
        writeln!(f, "{}Condition: {}", INDENT, self.loop_check)?;
        writeln!(f, "{}Update: {}", INDENT, self.loop_update)?;
        write!(f, "{}Body: {}", INDENT, self.loop_body)
    }
}

impl fmt::Display for AstWhileLoop {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "WhileLoop")?;
        writeln!(f, "{}Condition: {}", INDENT, self.condition)?;
        write!(f, "{}Body: {}", INDENT, self.body)
    }
}

impl fmt::Display for AstReturn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.value {
            Some(expr) => write!(f, "Return: {}", expr),
            None => write!(f, "Return"),
        }
    }
}

impl fmt::Display for AstCastType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Int => write!(f, "int"),
            Self::Long => write!(f, "long"),
        }
    }
}

impl fmt::Display for AstVarType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AstVarType::Int => write!(f, "int"),
            AstVarType::Long => write!(f, "long"),
            AstVarType::Bool => write!(f, "bool"),
        }
    }
}

impl fmt::Display for AstReturnType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AstReturnType::Int => write!(f, "int"),
            AstReturnType::Long => write!(f, "long"),
            AstReturnType::Bool => write!(f, "bool"),
            AstReturnType::Void => write!(f, "void"),
        }
    }
}
