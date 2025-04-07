use crate::ast::convert::AstGeneration;
use crate::cfg::builder::CfgBuilder;
use crate::ir::ir_builder::IrBuilder;
use crate::parser::parser::Parser;
use crate::scanner::scanner::Scanner;
use crate::utils::cli::CompilerAction;
use std::io::Write;

pub struct Compiler {
    input: String,
    writer: Box<dyn Write>,
}

impl Compiler {
    pub fn new(input: String, writer: Box<dyn Write>) -> Self {
        Self { input, writer }
    }

    pub fn scan(input: String) -> 

    pub fn run(&mut self, action: CompilerAction) -> Result<(), Box<dyn std::error::Error>> {
        match action {
            CompilerAction::Scan => self.run_scan(),
            CompilerAction::Parse => self.run_parse(),
            CompilerAction::Inter => self.run_inter(),
            CompilerAction::Assembly => {
                todo!("assembly");
            }
            CompilerAction::Default => Err("Invalid compiler action".into()),
        }
    }

    pub fn run_inter(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let mut scanner = Scanner::new(&self.input);

        // Tokenize
        let tokens = scanner.tokenize()?;

        // Parse
        let mut parser = Parser::new(tokens);
        let parse_tree = parser.parse_program()?;

        // Convert to AST
        let ast = parse_tree.to_ast();
        writeln!(self.writer, "{:#?}", ast)?;

        // Build IR
        let mut ir_builder = IrBuilder::new();
        let ir = ir_builder.build_program(&ast)?;

        // Build CFG
        let mut cfg_builder = CfgBuilder::new();
        let cfg = cfg_builder.program_to_cfg(&ir)?;

        // Generate CFG visualization
        cfg_builder.to_graphviz("cfg.dot")?;
        writeln!(self.writer, "CFG visualization saved to cfg.dot")?;

        // Print CFG
        writeln!(self.writer, "{:#?}", cfg)?;

        Ok(())
    }

    pub fn run_scan(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let mut scanner = Scanner::new(&self.input);
        scanner.write_to_file(&mut self.writer)?;
        Ok(())
    }

    pub fn run_parse(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let mut scanner = Scanner::new(&self.input);
        let tokens = scanner.tokenize()?;
        let mut parser = Parser::new(tokens);
        parser.parse_to_file(&mut self.writer)?;
        Ok(())
    }
}
