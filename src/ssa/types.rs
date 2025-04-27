use std::collections::{HashMap, HashSet};
use crate::cfg::types::*;
use crate::ir::types::*;

#[derive(Debug, Clone)]
pub struct SsaPhiInstruction {
    pub dest: CfgIrVariable,
    pub sources: HashMap<usize, CfgIrVariable>, // basically has list of predecessor blocks and variable objects w diff names
    // so like if you have a phi node in block C with 2 predecessors, you might have the map be like {A: x_1, B: x_2}
    // where x_1 and x_2 are the CfgIrVariable objects from blocks A and B respectively
}

#[derive(Debug, Clone)]
pub struct SsaBlock {
    pub instructions: Vec<SsaIrInstruction>,
    pub predecessors: Vec<usize>,
    pub true_successor: usize,
    pub false_successor: Option<usize>,
    pub idom: Option<usize>,
    pub dom_children: Vec<usize>,
    pub dom_frontier: HashSet<usize>,
}

impl SsaBlock {
    pub fn new(index: usize) -> Self {
        Self {
            instructions: Vec::new(),
            predecessors: Vec::new(),
            true_successor: 0, // Default to 0, should be set properly
            false_successor: None,
            idom: None,
            dom_children: Vec::new(),
            dom_frontier: HashSet::new(),
        }
    }

    // Helper method to get all successors
    pub fn get_successors(&self) -> Vec<usize> {
        let mut successors = vec![self.true_successor];
        if let Some(false_succ) = self.false_successor {
            successors.push(false_succ);
        }
        successors
    }
}

#[derive(Debug, Clone)]
pub struct SsaProgram {
    pub blocks: HashMap<usize, SsaBlock>,
    pub entry_block: usize,
    pub method_name: String,
}

impl SsaProgram {
    pub fn new(entry_block: usize, method_name: String) -> Self {
        Self {
            blocks: HashMap::new(),
            entry_block,
            method_name,
        }
    }
}

#[derive(Debug, Clone)]
pub enum SsaIrInstruction {
    CfgInstruction(CfgIrInstruction),
    Phi(SsaPhiInstruction),
}
