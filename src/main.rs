mod ast;
mod cfg;
mod codegen;
mod ir;
mod parser;
mod scanner;
mod utils;
use crate::ast::convert::AstGeneration;
use crate::codegen::traits::{AssembleProgram, ToX86};

fn get_writer(output: &Option<std::path::PathBuf>) -> Box<dyn std::io::Write> {
    match output {
        Some(path) => Box::new(std::fs::File::create(path.as_path()).unwrap()),
        None => Box::new(std::io::stdout()),
    }
}

// TODO: reformat this lmao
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
            let tokens = match scanner.tokenize() {
                Ok(tokens) => tokens,
                Err(e) => {
                    writeln!(writer, "Scanning error: {}", e).unwrap();
                    std::process::exit(1);
                }
            };
            let mut parser = parser::parser::Parser::new(tokens);
            let parse_tree = match parser.parse_program() {
                Ok(tree) => tree,
                Err(e) => {
                    writeln!(writer, "Parser error: {}", e).unwrap();
                    std::process::exit(1);
                }
            };
            let ast = parse_tree.to_ast();
            writeln!(writer, "{:#?}", ast).unwrap();
            let mut ir_builder = ir::ir_builder::IrBuilder::new();
            let ir = match ir_builder.build_program(&ast) {
                Ok(ir) => ir,
                Err(errors) => {
                    // Print all collected errors
                    // println!("IR builder errors:");
                    for error in errors {
                        writeln!(writer, "IR builder error: {}", error).unwrap();
                    }
                    std::process::exit(1);
                }
            };
            let mut cfg_builder = cfg::builder::CfgBuilder::new();
            let cfg = match cfg_builder.program_to_cfg(&ir) {
                Ok(cfg) => cfg,
                Err(errors) => {
                    writeln!(writer, "CFG builder errors: {}", errors).unwrap();
                    std::process::exit(1);
                }
            };
            // Generate and save CFG visualization
            if let Err(e) = cfg_builder.to_graphviz("cfg.dot") {
                writeln!(writer, "Failed to generate CFG visualization: {}", e).unwrap();
                std::process::exit(1);
            } else {
                writeln!(writer, "CFG visualization saved to cfg.dot").unwrap();
            }
            writeln!(writer, "{:#?}", cfg).unwrap();
        }
        utils::cli::CompilerAction::Assembly => {
            let tokens = match scanner.tokenize() {
                Ok(tokens) => tokens,
                Err(e) => {
                    writeln!(writer, "Scanning error: {}", e).unwrap();
                    std::process::exit(1);
                }
            };
            let mut parser = parser::parser::Parser::new(tokens);
            let parse_tree = match parser.parse_program() {
                Ok(tree) => tree,
                Err(e) => {
                    writeln!(writer, "Parser error: {}", e).unwrap();
                    std::process::exit(1);
                }
            };
            let ast = parse_tree.to_ast();
            // writeln!(writer, "{:#?}", ast).unwrap();
            let mut ir_builder = ir::ir_builder::IrBuilder::new();
            let ir = match ir_builder.build_program(&ast) {
                Ok(ir) => ir,
                Err(errors) => {
                    // Print all collected errors
                    // println!("IR builder errors:");
                    for error in errors {
                        writeln!(writer, "IR builder error: {}", error).unwrap();
                    }
                    std::process::exit(1);
                }
            };
            let mut cfg_builder = cfg::builder::CfgBuilder::new();
            match cfg_builder.program_to_cfg(&ir) {
                Ok(_) => (),
                Err(errors) => {
                    writeln!(writer, "CFG builder errors: {}", errors).unwrap();
                    std::process::exit(1);
                }
            };
            // Generate and save CFG visualization
            // if let Err(e) = cfg_builder.to_graphviz("cfg.dot") {
            //     writeln!(writer, "Failed to generate CFG visualization: {}", e).unwrap();
            //     std::process::exit(1);
            // }

            // println!();
            // println!("Starting conversion to x86-64 assembly!");

            let program = cfg_builder.to_program();
            writeln!(writer, "{}", program.to_x86()).unwrap();
        }
    }
}
