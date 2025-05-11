use std::fs;
use std::path::Path;
use team13_compiler::compiler::Compiler;
use test_each_file::test_each_path;

test_each_path! { in "tests/semantics/custom/input/legal" as semantics_custom_legal => test_ir_legal }
test_each_path! { in "tests/semantics/custom/input/illegal" as semantics_custom_illegal => test_ir_illegal }
test_each_path! { in "tests/semantics/public/input/legal" as semantics_public_legal => test_ir_legal }
test_each_path! { in "tests/semantics/public/input/illegal" as semantics_public_illegal => test_ir_illegal }
test_each_path! { in "tests/semantics/private/input/legal" as semantics_private_legal => test_ir_legal }
test_each_path! { in "tests/semantics/private/input/illegal" as semantics_private_illegal => test_ir_illegal }

fn get_ir(content: &str) -> (String, bool) {
    let compiler = Compiler::new(content.to_string());
    compiler.make_all_ir_output_err_str()
}

fn test_ir_legal(path: &Path) {
    // Skip .gitkeep files
    if path.file_name().unwrap() == ".gitkeep" {
        return;
    }

    let content = fs::read_to_string(path).expect("Failed to read input file");
    let (ir_outputs, has_errors) = get_ir(&content);
    let output_path = path
        .to_str()
        .unwrap()
        .replace("/input/", "/actual/")
        .replace(".dcf", ".out");
    fs::write(&output_path, ir_outputs).expect("Failed to write output file");

    assert!(!has_errors, "Legal test failed but should have passed");
}

fn test_ir_illegal(path: &Path) {
    // Skip .gitkeep files
    if path.file_name().unwrap() == ".gitkeep" {
        return;
    }

    let content = fs::read_to_string(path).expect("Failed to read input file");
    let (ir_outputs, has_errors) = get_ir(&content);
    let output_path = path
        .to_str()
        .unwrap()
        .replace("/input/", "/actual/")
        .replace(".dcf", ".out");
    fs::write(&output_path, ir_outputs).expect("Failed to write output file");

    assert!(has_errors, "Illegal test passed but should have failed");
}
