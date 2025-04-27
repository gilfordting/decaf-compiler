use std::fs;
use std::path::Path;
use team13_compiler::compiler::Compiler;
use test_each_file::test_each_path;

test_each_path! { in "tests/parser/custom/input/legal" as parser_custom_legal => test_parse_legal }
test_each_path! { in "tests/parser/custom/input/illegal" as parser_custom_illegal => test_parse_illegal }
test_each_path! { in "tests/parser/public/input/legal" as parser_public_legal => test_parse_legal }
test_each_path! { in "tests/parser/public/input/illegal" as parser_public_illegal => test_parse_illegal }

fn get_parse_output(content: &str) -> (String, bool) {
    let compiler = Compiler::new(content.to_string());
    compiler.parse_to_str()
}

fn test_parse_legal(path: &Path) {
    // Skip .gitkeep files
    if path.file_name().unwrap() == ".gitkeep" {
        return;
    }

    let content = fs::read_to_string(path).expect("Failed to read input file");
    let (parse_output, has_errors) = get_parse_output(&content);
    let output_path = path
        .to_str()
        .unwrap()
        .replace("/input/", "/actual/")
        .replace(".dcf", ".out");
    fs::write(&output_path, parse_output).expect("Failed to write output file");

    assert!(!has_errors, "Legal test failed but should have passed");
}

fn test_parse_illegal(path: &Path) {
    // Skip .gitkeep files
    if path.file_name().unwrap() == ".gitkeep" {
        return;
    }

    let content = fs::read_to_string(path).expect("Failed to read input file");
    let (parse_output, has_errors) = get_parse_output(&content);
    let output_path = path
        .to_str()
        .unwrap()
        .replace("/input/", "/actual/")
        .replace(".dcf", ".out");
    fs::write(&output_path, parse_output).expect("Failed to write output file");

    assert!(has_errors, "Illegal test passed but should have failed");
}
