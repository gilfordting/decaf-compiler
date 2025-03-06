mod add;
mod parser;
mod scanner;
mod utils;

fn get_writer(output: &Option<std::path::PathBuf>) -> Box<dyn std::io::Write> {
    match output {
        Some(path) => Box::new(std::fs::File::create(path.as_path()).unwrap()),
        None => Box::new(std::io::stdout()),
    }
}

fn main() {
    let args = utils::cli::parse();
    let _input = std::fs::read_to_string(&args.input).expect("Filename is incorrect.");

    if args.debug {
        eprintln!(
            "Filename: {:?}\nDebug: {:?}\nOptimizations: {:?}\nOutput File: {:?}\nTarget: {:?}",
            args.input, args.debug, args.opt, args.output, args.target
        );
    }

    let mut scanner = scanner::scanner::Scanner::new(&_input);

    // Use writeln!(writer, "template string") to write to stdout ot file.
    let mut writer = get_writer(&args.output);
    match args.target {
        utils::cli::CompilerAction::Default => {
            panic!("Invalid target");
        }
        utils::cli::CompilerAction::Scan => scanner.write_to_file(writer),
        utils::cli::CompilerAction::Parse => {
            let tokens = match scanner.tokenize() {
                Ok(tokens) => tokens,
                Err(e) => {
                    writeln!(writer, "Scanning error: {}", e).unwrap();
                    std::process::exit(1);
                }
            };
            let mut parser = parser::parser::Parser::new(tokens);
            parser.parse_to_file(writer);
        }
        utils::cli::CompilerAction::Inter => {
            todo!("inter");
        }
        utils::cli::CompilerAction::Assembly => {
            todo!("assembly");
        }
    }
}
