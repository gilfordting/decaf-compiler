use std::fs;
use std::path::Path;
use std::process::Command;
use team13_compiler::compiler::Compiler;
use test_each_file::test_each_path;

test_each_path! { in "tests/codegen/custom/input" as codegen_custom => test_codegen }
test_each_path! { in "tests/codegen/public/input" as codegen_public => test_codegen }
test_each_path! { in "tests/codegen/private/input" as codegen_private => test_codegen }

fn test_codegen(path: &Path) {
    // Read input file
    let content = fs::read_to_string(path).expect("Failed to read input file");

    // Get base filename without extension
    let base_name = path.file_stem().unwrap().to_str().unwrap();

    // Create compiler and get assembly
    let compiler = Compiler::new(content);
    let assembly_result = compiler.assemble();

    // Get parent directory (input) and grandparent (custom/public/private)
    let parent_dir = path.parent().unwrap();
    let test_dir = parent_dir.parent().unwrap();

    // Create paths for output files
    let asm_path = test_dir.join("asm").join(format!("{}.S", base_name));
    let exe_path = test_dir.join("exe").join(base_name);
    let output_path = test_dir
        .join("output")
        .join(format!("{}.dcf.out", base_name));
    let stderr_path = test_dir.join("stderr").join(format!("{}.err", base_name));

    match assembly_result {
        Ok(assembly) => {
            // Create directories if they don't exist
            fs::create_dir_all(asm_path.parent().unwrap()).expect("Failed to create asm directory");
            fs::create_dir_all(exe_path.parent().unwrap()).expect("Failed to create exe directory");
            fs::create_dir_all(output_path.parent().unwrap())
                .expect("Failed to create output directory");
            fs::create_dir_all(stderr_path.parent().unwrap())
                .expect("Failed to create stderr directory");

            // Write assembly file
            fs::write(&asm_path, assembly).expect("Failed to write assembly file");

            // Compile with gcc
            let gcc_status = Command::new("gcc")
                .args([
                    "-O0",
                    "-no-pie",
                    asm_path.to_str().unwrap(),
                    "-o",
                    exe_path.to_str().unwrap(),
                ])
                .status()
                .expect("Failed to run gcc");

            assert!(gcc_status.success(), "GCC compilation failed");

            // Run the executable and capture output
            let output = Command::new(exe_path)
                .output()
                .expect("Failed to run executable");

            // Write stdout and stderr
            fs::write(&output_path, output.stdout).expect("Failed to write stdout");
            fs::write(&stderr_path, output.stderr).expect("Failed to write stderr");

            // Compare with expected output
            let expected_output_path = test_dir
                .join("expected")
                .join(format!("{}.dcf.out", base_name));

            if expected_output_path.exists() {
                let expected_output = fs::read_to_string(&expected_output_path)
                    .expect("Failed to read expected output");
                let actual_output =
                    fs::read_to_string(&output_path).expect("Failed to read actual output");
                assert_eq!(
                    actual_output, expected_output,
                    "Output does not match expected"
                );
            }
        }
        Err(e) => {
            fs::create_dir_all(stderr_path.parent().unwrap())
                .expect("Failed to create stderr directory");
            fs::write(&stderr_path, e).expect("Failed to write stderr");
        }
    }
}
