use crate::ast::convert::AstGeneration;
use crate::ast::types::AstProgram;
use crate::cfg::builder::CfgBuilder;
use crate::codegen::traits::{AssembleProgram, ToX86};
use crate::ir::errors::IrBuilderError;
use crate::ir::ir_builder::IrBuilder;
use crate::ir::types::IrProgram;
use crate::parser::errors::SyntaxError;
use crate::parser::parser::Parser;
use crate::parser::types::Program;
use crate::scanner::{errors::ScannerError, scanner::Scanner, tokens::Token};

pub struct Compiler {
    input: String,
}

impl Compiler {
    pub fn new(input: String) -> Self {
        Self { input }
    }

    fn scan(&self) -> Result<Vec<Token>, ScannerError> {
        let mut scanner = Scanner::new(&self.input);
        scanner.tokenize()
    }

    // second bool value is whether error was encountered or not; in that case, first String value contains formatted error
    pub fn scan_to_str(&self) -> (String, bool) {
        let mut scanner = Scanner::new(&self.input);
        scanner.scan_to_str()
    }

    fn parse(&self) -> Result<Program, SyntaxError> {
        match self.scan() {
            Ok(tokens) => {
                let mut parser = Parser::new(tokens);
                parser.parse_program()
            }
            Err(e) => Err(SyntaxError::ScannerError(e)),
        }
    }

    // parse tree string, has_error
    pub fn parse_to_str(&self) -> (String, bool) {
        match self.scan() {
            Ok(tokens) => {
                let mut parser = Parser::new(tokens);
                parser.parse_to_string()
            }
            Err(_) => self.scan_to_str(), // if ScannerError, should be caught in scan_to_str
        }
    }

    fn make_ast(&self) -> Result<AstProgram, SyntaxError> {
        match self.parse() {
            Ok(program) => Ok(program.to_ast()),
            Err(e) => Err(e),
        }
    }

    // AST string, has_error
    // fn make_ast_str(&self) -> (String, bool) {
    //     match self.make_ast() {
    //         Ok(ast) => (format!("{:#?}", ast), false),
    //         Err(e) => (format!("Syntax error: {}", e), true),
    //     }
    // }

    fn ast_to_ir(&self, ast: AstProgram) -> Result<IrProgram, Vec<IrBuilderError>> {
        let mut ir_builder = IrBuilder::new();
        ir_builder.build_program(&ast)
    }

    fn make_ir(&self) -> Result<IrProgram, Vec<IrBuilderError>> {
        match self.make_ast() {
            Ok(ast) => self.ast_to_ir(ast),
            Err(e) => Err(vec![IrBuilderError::SyntaxError(e)]),
        }
    }

    // IR string, has_error
    // fn make_ir_str(&self) -> (String, bool) {
    //     match self.make_ir() {
    //         Ok(ir) => (format!("{:#?}", ir), false),
    //         Err(errors) => {
    //             let mut output = String::new();
    //             for error in errors {
    //                 output.push_str(&format!("IR builder error: {}\n", error));
    //             }
    //             (output, true)
    //         }
    //     }
    // }

    fn ir_to_cfg(&self, ir: IrProgram) -> Result<CfgBuilder, String> {
        let mut cfg_builder = CfgBuilder::new();
        match cfg_builder.program_to_cfg(&ir) {
            Ok(_) => {
                let _ = cfg_builder.to_graphviz("cfg.dot");
                Ok(cfg_builder)
            }
            Err(errors) => Err(errors),
        }
    }

    // formatting???
    fn make_cfg(&self) -> Result<CfgBuilder, String> {
        match self.make_ir() {
            Ok(ir) => self.ir_to_cfg(ir),
            Err(errors) => {
                let mut error_str = String::new();
                for error in errors {
                    error_str.push_str(&format!("IR builder error: {}\n", error));
                }
                Err(error_str)
            }
        }
    }

    // For use in next part. Returns all 3 IRs (AST, IR, CFG) as a String; if has_error is true, some prefix of the conversions failed and the String also has the error output.
    pub fn make_cfg_output_str(&self) -> (String, bool) {
        let mut output = String::new();
        // Convert to AST
        let ast = match self.make_ast() {
            Ok(ast) => {
                output.push_str(&format!("{:#?}\n", ast));
                ast
            }
            Err(e) => {
                output.push_str(&format!("Syntax error: {}\n", e));
                return (output, true);
            }
        };
        // Convert to IR
        let ir = match self.ast_to_ir(ast) {
            Ok(ir) => {
                output.push_str(&format!("{:#?}\n", ir));
                ir
            }
            Err(errors) => {
                for e in errors {
                    output.push_str(&format!("{}\n", e));
                }
                return (output, true);
            }
        };
        // Lastly, convert to CFG
        let cfg_builder = match self.ir_to_cfg(ir) {
            Ok(cfg_builder) => cfg_builder,
            Err(err_str) => {
                output.push_str(&format!("{}\n", err_str));
                return (output, true);
            }
        };
        // Also try to generate the CFG visualization, if possible
        // match cfg_builder.to_graphviz("cfg.dot") {
        //     Ok(_) => {
        //         output.push_str("CFG visualization saved to cfg.dot\n");
        //     }
        //     Err(e) => {
        //         output.push_str(&format!("Failed to generate CFG visualization: {}\n", e));
        //     }
        // }
        (output, false)
    }

    // takes input, turns it into assembly program (output 1) and err messages (output 2) to be written to standard error
    pub fn assemble(&self) -> Result<String, String> {
        match self.make_cfg() {
            Ok(cfg_builder) => {
                let program = cfg_builder.to_program();
                Ok(program.to_x86())
            }
            Err(err_string) => Err(err_string),
        }
    }
}
