use crate::ast::convert::AstGeneration;
use crate::ast::types::AstProgram;
use crate::cfg::builder::CfgBuilder;
use crate::cfg_v2::types::ControlFlowGraph;
use crate::codegen::traits::{AssembleProgram, ToX86};
use crate::ir::errors::IrBuilderError;
use crate::ir::ir_builder::IrBuilder;
use crate::ir::types::IrProgram;
use crate::parser::errors::SyntaxError;
use crate::parser::parse::Parser;
use crate::parser::types::Program;
use crate::regalloc::types::SsaRegProgram;
use crate::scanner::{errors::ScannerError, scan::Scanner, tokens::Token};
use crate::ssa::constructor::SsaConstructor;
use crate::ssa::dataflows::DataflowOptimizer;
use crate::ssa::types::SsaProgram;

#[derive(Clone, clap::ValueEnum, Debug, PartialEq, Eq, Hash)]
pub enum OptimizationTypes {
    Cse,
    Cp,
    Dce,
    All,
}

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

    fn ir_to_cfg1(&self, ir: IrProgram) -> Result<CfgBuilder, String> {
        let mut cfg_builder = CfgBuilder::new();
        match cfg_builder.program_to_cfg(&ir) {
            Ok(_) => {
                let _ = cfg_builder.to_graphviz("cfg1.dot");
                Ok(cfg_builder)
            }
            Err(errors) => Err(errors),
        }
    }

    // formatting???
    fn make_cfg1(&self) -> Result<CfgBuilder, String> {
        match self.make_ir() {
            Ok(ir) => self.ir_to_cfg1(ir),
            Err(errors) => {
                let mut error_str = String::new();
                for error in errors {
                    error_str.push_str(&format!("IR builder error: {}\n", error));
                }
                Err(error_str)
            }
        }
    }

    fn cfg1_to_cfg2(&self, cfg1: CfgBuilder) -> ControlFlowGraph {
        let mut cfg = cfg1.to_petgraph();
        cfg.split_critical_edges();
        let _ = cfg.to_graphviz("cfg2.dot");
        cfg
    }

    fn make_cfg2(&self) -> Result<ControlFlowGraph, String> {
        match self.make_cfg1() {
            Ok(cfg1) => Ok(self.cfg1_to_cfg2(cfg1)),
            Err(err_str) => Err(err_str),
        }
    }

    fn cfg2_to_unoptimized_ssa(&self, cfg2: ControlFlowGraph) -> SsaProgram {
        let mut ssa_constructor = SsaConstructor::new(cfg2);
        let ssa = ssa_constructor.to_ssa();
        let _ = ssa.to_graphviz("ssa.dot");

        ssa
    }

    fn make_unoptimized_ssa(&self) -> Result<SsaProgram, String> {
        match self.make_cfg2() {
            Ok(cfg2) => Ok(self.cfg2_to_unoptimized_ssa(cfg2)),
            Err(err_str) => Err(err_str),
        }
    }

    fn unoptimized_ssa_to_dataflow_ssa(&self, program: SsaProgram) -> SsaProgram {
        let mut optimizer = DataflowOptimizer::new(program);
        let dataflow_ssa = optimizer.optimize();
        let _ = dataflow_ssa.to_graphviz("dataflow_ssa.dot");

        dataflow_ssa
    }

    fn make_dataflow_ssa(&self) -> Result<SsaProgram, String> {
        match self.make_unoptimized_ssa() {
            Ok(ssa_program) => Ok(self.unoptimized_ssa_to_dataflow_ssa(ssa_program)),
            Err(e) => Err(e),
        }
    }

    fn dataflow_ssa_to_empty_regalloc_ir(&self, dataflow_ssa: SsaProgram) -> SsaRegProgram {
        let mut dataflow_ssa = dataflow_ssa.clone();
        dataflow_ssa.de_ssa();
        println!("de_ssa graphviz gen");
        let _ = dataflow_ssa.to_graphviz("de_ssa.dot");
        let ssa_reg_program = dataflow_ssa.to_reg_form();
        let _ = dataflow_ssa.to_graphviz("regalloc_ir_empty.dot");

        ssa_reg_program

        // de_ssa.remove_unused_vars();
        // let regalloc_ir = de_ssa.allocate_registers();
        // let _ = regalloc_ir.to_graphviz("regalloc_ir.dot");
        // regalloc_ir
    }

    fn make_empty_regalloc_ir(&self) -> Result<SsaRegProgram, String> {
        match self.make_dataflow_ssa() {
            Ok(ssa_prog) => Ok(self.dataflow_ssa_to_empty_regalloc_ir(ssa_prog)),
            Err(e) => Err(e),
        }
    }

    fn empty_regalloc_ir_to_tagged_regalloc_ir(&self, empty: SsaRegProgram) -> SsaRegProgram {
        let registered = empty.allocate_registers_chaitin_briggs();
        let _ = registered.to_graphviz("regalloc_ir_filled.dot");
        registered
    }

    fn make_tagged_regalloc_ir(&self) -> Result<SsaRegProgram, String> {
        match self.make_empty_regalloc_ir() {
            Ok(ssa_prog) => Ok(self.empty_regalloc_ir_to_tagged_regalloc_ir(ssa_prog)),
            Err(e) => Err(e),
        }
    }

    // fn make_regalloc_ir(&self) -> Result<SsaRegProgram, String> {
    //     match self.make_unoptimized_ssa() {
    //         Ok(ssa) => Ok(self.unoptimized_ssa_to_regalloc_ir(ssa)),
    //         Err(err_str) => Err(err_str),
    //     }
    // }

    // For use in next part. Returns all 3 IRs (AST, IR, CFG) as a String; if has_error is true, some prefix of the conversions failed and the String also has the error output.
    pub fn make_all_ir_output_err_str(&self) -> (String, bool) {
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
        // Convert to CFG1
        let cfg_builder = match self.ir_to_cfg1(ir) {
            Ok(cfg_builder) => cfg_builder,
            Err(err_str) => {
                output.push_str(&format!("{}\n", err_str));
                return (output, true);
            }
        };

        // Convert to CFG2
        let final_cfg = self.cfg1_to_cfg2(cfg_builder);

        // Convert to SSA
        let ssa = self.cfg2_to_unoptimized_ssa(final_cfg);

        // Convert to regalloc IR
        let dataflow_ssa = self.unoptimized_ssa_to_dataflow_ssa(ssa);
        let empty_ralloc_ir = self.dataflow_ssa_to_empty_regalloc_ir(dataflow_ssa);
        let tagged_ralloc_ir = self.empty_regalloc_ir_to_tagged_regalloc_ir(empty_ralloc_ir);

        // We run all the above methods because they also generate visualizations as they go

        (output, false)
    }

    // takes input, turns it into assembly program (output 1) and err messages (output 2) to be written to standard error
    // TODO: make this return the assembly program
    pub fn assemble(&self) -> Result<String, String> {
        match self.make_tagged_regalloc_ir() {
            Ok(ssa) => {
                let program = ssa.to_program();
                Ok(program.to_x86())
            }
            Err(err_string) => Err(err_string),
        }
    }

    // Generate visualizations for all intermediate representations
    pub fn generate_visualizations(&self) -> Result<(), String> {
        // Convert to AST
        let ast = match self.make_ast() {
            Ok(ast) => ast,
            Err(e) => return Err(format!("Syntax error: {}", e)),
        };

        // Convert to IR
        let ir = match self.ast_to_ir(ast) {
            Ok(ir) => ir,
            Err(errors) => {
                let mut err_str = String::new();
                for e in errors {
                    err_str.push_str(&format!("{}\n", e));
                }
                return Err(err_str);
            }
        };

        // Convert to CFG1
        let cfg_builder = match self.ir_to_cfg1(ir) {
            Ok(cfg_builder) => cfg_builder,
            Err(err_str) => return Err(err_str),
        };

        // Generate CFG1 visualization
        cfg_builder
            .to_graphviz("cfg1.dot")
            .map_err(|e| format!("Failed to generate CFG1 visualization: {}", e))?;

        // Convert to CFG2
        let cfg2 = self.cfg1_to_cfg2(cfg_builder);

        // Generate CFG2 visualization
        cfg2.to_graphviz("cfg2.dot")
            .map_err(|e| format!("Failed to generate CFG2 visualization: {}", e))?;

        // Convert to SSA
        let ssa = self.cfg2_to_unoptimized_ssa(cfg2);
        let mut dataflow_optimizer = DataflowOptimizer::new(ssa);
        let optimized_ssa = dataflow_optimizer.optimize();

        // Generate SSA visualization
        optimized_ssa
            .to_graphviz("ssa.dot")
            .map_err(|e| format!("Failed to generate SSA visualization: {}", e))?;

        Ok(())
    }
}
