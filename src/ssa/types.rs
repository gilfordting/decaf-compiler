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
    pub successors: Vec<usize>,
    pub idom: Option<usize>,
    pub dom_children: Vec<usize>,
    pub dom_frontier: HashSet<usize>,
}

impl SsaBlock {
    pub fn new(index: usize) -> Self {
        Self {
            instructions: Vec::new(),
            predecessors: Vec::new(),
            successors: Vec::new(),
            idom: None,
            dom_children: Vec::new(),
            dom_frontier: HashSet::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct DominatorInfo {
    pub idoms: HashMap<usize, Option<usize>>,
    pub dom_children: HashMap<usize, Vec<usize>>,
    pub dom_frontiers: HashMap<usize, HashSet<usize>>,
}

impl DominatorInfo {
    pub fn new() -> Self {
        Self {
            idoms: HashMap::new(),
            dom_children: HashMap::new(),
            dom_frontiers: HashMap::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct SsaProgram {
    pub blocks: HashMap<usize, SsaBlock>,
    pub entry_block: usize,
    pub method_name: String,
    pub dominator_info: DominatorInfo,
}

impl SsaProgram {
    pub fn new(entry_block: usize, method_name: String) -> Self {
        Self {
            blocks: HashMap::new(),
            entry_block,
            method_name,
            dominator_info: DominatorInfo::new(),
        }
    }
}

#[derive(Debug, Clone)]
pub enum SsaIrInstruction {
    CfgInstruction(CfgIrInstruction),
    Phi(SsaPhiInstruction),
}
