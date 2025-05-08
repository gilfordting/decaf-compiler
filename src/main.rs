use team13_compiler::compiler::Compiler;
use team13_compiler::compiler::OptimizationTypes;
mod utils;



fn get_writer(output: &Option<std::path::PathBuf>) -> Box<dyn std::io::Write> {
    match output {
        Some(path) => Box::new(std::fs::File::create(path.as_path()).unwrap()),
        None => Box::new(std::io::stdout()),
    }
}

fn main() {
    let args = utils::cli::parse();
    let input = std::fs::read_to_string(&args.input).expect("Filename is incorrect.");

    // TODO: figure out debug flag
    if args.debug {
        eprintln!(
            "Filename: {:?}\nDebug: {:?}\nOptimizations: {:?}\nOutput File: {:?}\nTarget: {:?}",
            args.input, args.debug, args.opt, args.output, args.target
        );
    }

    // Use writeln!(writer, "template string") to write to stdout or file.
    let compiler =Compiler::new(input);
    let mut writer = get_writer(&args.output);
    match args.target {
        utils::cli::CompilerAction::Default => {
            panic!("Invalid target");
        }
        utils::cli::CompilerAction::Scan => {
            let (scan_output, has_error) = compiler.scan_to_str();
            writeln!(writer, "{}", scan_output).unwrap();
            if has_error {
                std::process::exit(1);
            }
        }
        utils::cli::CompilerAction::Parse => {
            let (parse_output, has_error) = compiler.parse_to_str();
            writeln!(writer, "{}", parse_output).unwrap();
            if has_error {
                std::process::exit(1);
            }
        }
        utils::cli::CompilerAction::Inter => {
            let (ir_outputs, has_error) = compiler.make_cfg_output_str();
            writeln!(writer, "{}", ir_outputs).unwrap();
            if has_error {
                std::process::exit(1);
            }
        }
        utils::cli::CompilerAction::Ssa => {
            match compiler.generate_visualizations() {
                Ok(_) => {
                    writeln!(writer, "Successfully generated visualizations:").unwrap();
                    writeln!(writer, "- CFG1: cfg1.dot").unwrap();
                    writeln!(writer, "- CFG2: cfg2.dot").unwrap();
                    writeln!(writer, "- SSA: ssa.dot").unwrap();
                }
                Err(e) => {
                    eprintln!("Error generating visualizations: {}", e);
                    std::process::exit(1);
                }
            }
        }
        utils::cli::CompilerAction::Assembly => match compiler.assemble() {
            Ok(x86_program) => {
                writeln!(writer, "{}", x86_program).unwrap();
            }
            Err(err_string) => {
                eprintln!("{}", err_string);
            }
        },
    }
}
