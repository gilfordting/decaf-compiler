#[derive(Debug, Clone, PartialEq)]
pub struct Label {
    pub name: String,
}

// TODO: make this actually useful
// pub struct BlockLabelMapping {
//     block_to_label: std::collections::HashMap<usize, String>,
// }

// // TODO: do we actually need this at all
// // Should return a unique label identifier for a block, given its block number/index.
// // TODO: finish, and use when processing blocks and assigning them labels that will be jump targets.
// impl BlockLabelMapping {
//     pub fn new(processed_blocks: &std::collections::BTreeMap<usize, CfgBlockProcessed>) -> Self {
//         let mut block_to_label = std::collections::HashMap::new();

//         for block in processed_blocks.values() {
//             // Use a default name if method_name is empty
//             let method_name = if block.method_name.is_empty() {
//                 "block".to_string()
//             } else {
//                 block.method_name.clone()
//             };
//             let label = format!("{}_{}", method_name, block.block_index);
//             block_to_label.insert(block.block_index, label);
//         }

//         Self { block_to_label }
//     }

//     pub fn get_label(&self, block_num: usize) -> Label {
//         let label = self
//             .block_to_label
//             .get(&block_num)
//             .unwrap_or_else(|| panic!("No label found for block {}", block_num));

//         Label {
//             name: label.to_string(),
//         }
//     }
// }
