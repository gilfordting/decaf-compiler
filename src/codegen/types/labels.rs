use crate::cfg::types::CfgBlockProcessed;

#[derive(Debug, Clone, PartialEq)]
pub struct Label {
    pub name: String,
}

// TODO: make this actually useful
pub struct BlockLabelMapping {
    block_to_label: std::collections::HashMap<usize, String>,
}

// Should return a unique label identifier for a block, given its block number/index.
// TODO: finish, and use when processing blocks and assigning them labels that will be jump targets.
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
        let label = self
            .block_to_label
            .get(&block_num)
            .unwrap_or_else(|| panic!("No label found for block {}", block_num));

        Label {
            name: format!("{}_{}", label, block_num),
        }
    }
}
