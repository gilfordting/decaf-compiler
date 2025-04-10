use std::fs;
use std::path::Path;
use team13_compiler::compiler::Compiler;
use test_each_file::test_each_path;

test_each_path! { in "tests/scanner/public/input" as scanner_public => test_scanner }

fn get_scanner_output(content: &str) -> String {
    let compiler = Compiler::new(content.to_string());
    let (output, _) = compiler.scan_to_str();
    output
}

fn is_token_line(line: &str) -> bool {
    let mut pos = 0;

    // Get prefix of digits
    for c in line.chars() {
        if !c.is_ascii_digit() {
            break;
        }
        pos += 1;
    }

    // Must have at least one digit followed by a space
    pos > 0 && pos < line.len() && line.chars().nth(pos).unwrap() == ' '
}

fn outputs_equivalent(actual: &str, expected: &str) -> bool {
    // Filter out newlines within/at end of file
    let actual_lines: Vec<&str> = actual.lines().filter(|line| !line.is_empty()).collect();
    let expected_lines: Vec<&str> = expected.lines().filter(|line| !line.is_empty()).collect();

    if actual_lines.len() != expected_lines.len() {
        return false;
    }

    for (actual_line, expected_line) in actual_lines.iter().zip(expected_lines.iter()) {
        if is_token_line(expected_line) && actual_line != expected_line {
            return false;
        }
    }

    true
}

fn test_scanner(path: &Path) {
    // Skip .gitkeep files
    if path.file_name().unwrap() == ".gitkeep" {
        return;
    }

    let content = fs::read_to_string(path).expect("Failed to read input file");
    let scanner_output = get_scanner_output(&content);

    // Write actual output
    let output_path = path
        .to_str()
        .unwrap()
        .replace("/input/", "/actual/")
        .replace(".dcf", ".out");
    fs::write(&output_path, &scanner_output).expect("Failed to write output file");

    // Read expected output
    let expected_path = path
        .to_str()
        .unwrap()
        .replace("/input/", "/output/")
        .replace(".dcf", ".out");
    let expected_output =
        fs::read_to_string(&expected_path).expect("Failed to read expected output file");

    // Compare outputs
    assert!(
        outputs_equivalent(&scanner_output, &expected_output),
        "Scanner output does not match expected output for file: {}",
        path.display()
    );
}
