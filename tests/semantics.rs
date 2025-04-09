// #[cfg(test)]
// mod tests {
use team13_compiler::ir::errors::IrBuilderError;
use test_each_file::test_each_file;

use team13_compiler::ast::convert::AstGeneration;
use team13_compiler::ir::ir_builder::IrBuilder;
use team13_compiler::parser::parser::Parser;
use team13_compiler::scanner::scanner::Scanner;

// test_each_file! { in "tests/semantics/custom/input/legal" as semantics_custom_legal => test_ir_legal}
// test_each_file! { in "tests/semantics/custom/input/illegal" as semantics_custom_illegal => test_ir_illegal}

fn get_ir(content: &str) -> Option<Vec<IrBuilderError>> {
    let mut scanner = Scanner::new(content);
    let tokens = scanner.tokenize().ok()?;
    let mut parser = Parser::new(tokens);
    let parse_tree = parser.parse_program().ok()?;
    let ast = parse_tree.to_ast();
    let mut ir_builder = IrBuilder::new();
    match ir_builder.build_program(&ast) {
        Ok(_) => None,
        Err(errors) => Some(errors),
    }
}

fn test_ir_legal(content: &str) {
    // Legal tests should pass
    assert!(
        get_ir(content).is_none(),
        "Legal test failed but should have passed"
    );
}

fn test_ir_illegal(content: &str) {
    // Illegal tests should fail
    assert!(
        get_ir(content).is_some(),
        "Illegal test passed but should have failed"
    );
}
// }
