use crate::cfg::types::CfgBlockProcessed;

// TODO: flesh this out more (how to handle indentation? is this considered an instruction by itself? etc)
#[derive(Debug, Clone, PartialEq)]
pub struct Label {
    pub name: String,
}

// TODO: to_x86_str or whatever
// TODO: do they have associated Vecs of instructions?

// TODO: make this actually useful
pub struct BlockLabelMapping {
    block_to_label: std::collections::HashMap<usize, String>,
}

impl BlockLabelMapping {
    pub fn new(processed_blocks: &std::collections::BTreeMap<usize, CfgBlockProcessed>) -> Self {
        let mut block_to_label = std::collections::HashMap::new();

        for (&block_num, block) in processed_blocks {
            let label = format!("{}_{}", block.method_name, block_num);
            block_to_label.insert(block_num, label);
        }

        Self { block_to_label }
    }

    pub fn get_label(&self, block_num: usize) -> Label {
        Label {
            name: self
                .block_to_label
                .get(&block_num)
                .expect(&format!("No label found for block {}", block_num))
                .clone(),
        }
    }
}
