use std::collections::{BTreeMap, HashMap};

use super::types::*;
use crate::ir::environment::*;
use crate::ir::types::*;

pub struct CfgBuilder {
    pub blocks: BTreeMap<usize, CfgBlock>,
    pub processed_blocks: BTreeMap<usize, CfgBlockProcessed>,
    pub methods: BTreeMap<String, (usize, CfgIrMethodInformation)>, // name -> index of block for beginning of method in program
    pub method_allocations: BTreeMap<String, Vec<CfgIrInstruction>>, // name -> variables allocated in method
    pub method_ordered_list: Vec<(String, usize)>, // name -> index of block for beginning of method in program
    current_block: usize,
    break_to: usize,
    continue_to: usize,
    break_stack: Vec<usize>,
    continue_stack: Vec<usize>,
    next_temp_id: usize,
    next_fmt_str_id: usize,
}

impl CfgBuilder {
    pub fn new() -> Self {
        Self {
            blocks: BTreeMap::new(),
            processed_blocks: BTreeMap::new(),
            methods: BTreeMap::new(),
            method_allocations: BTreeMap::new(),
            method_ordered_list: Vec::new(),
            current_block: 0,
            break_to: 0,
            continue_to: 0,
            break_stack: Vec::new(),
            continue_stack: Vec::new(),
            next_temp_id: 0,
            next_fmt_str_id: 0,
        }
    }

    fn get_next_fmt_str_id(&mut self) -> usize {
        let id = self.next_fmt_str_id;
        self.next_fmt_str_id += 1;
        id
    }

    // Determines if a block is the first one in its corresponding method.
    fn is_first_block(&self, method_name: String, index: usize) -> bool {
        for (name, idx) in self.method_ordered_list.clone() {
            if method_name == name {
                return index == idx;
            }
        }
        false
    }

    pub fn program_to_cfg(&mut self, program: &IrProgram) -> Result<(), String> {
        // Exit block
        // println!("what the hell is going on");
        let mut exit_block = CfgBlock::new();
        exit_block.instructions.push(CfgIrInstruction::Exit);
        self.blocks.insert(0, exit_block);
        // println!("Created exit block with index 0 ??? what ??");

        // Imports and fields block
        let imports_and_fields_block = CfgBlock::new();
        self.blocks.insert(1, imports_and_fields_block);
        // println!("Created imports/fields block with index 1");

        let instructions = self.add_field_allocation(&program.global_symbols, None)?;
        self.blocks
            .get_mut(&1)
            .unwrap()
            .instructions
            .extend(instructions);
        let mut main_block_index = 0;

        for method in &program.methods {
            let method_block_index = *self.blocks.keys().max().unwrap() + 1;
            // println!(
            //     "Creating method block '{}' with index {}",
            //     method.name, method_block_index
            // );
            let mut method_block = CfgBlock::new();
            method_block.method_name = method.name.clone();
            method_block.method_index = method_block_index;
            // somehow add function signature to method block
            self.blocks.insert(method_block_index, method_block);
            self.current_block = method_block_index;
            let mut args = Vec::new();
            for param in &method.descriptor.params {
                let symbol = method
                    .local_symbols
                    .lookup_symbol(param.0.as_str())
                    .unwrap();

                args.push(CfgIrVariable {
                    origin: CfgIrVarOrigin::Canonical(param.0.clone()),
                    id: symbol.get_index(),
                    var_type: param.1.clone(),
                });
                // let unique_name = format!("{}_{}", param.0, symbol.get_index());
                // args.push(CfgIrVariable {
                //     name: unique_name,
                //     var_type: param.1.clone(),
                // });
            }
            let method_info = CfgIrMethodInformation {
                name: method.name.clone(),
                args,
                result_type: method.descriptor.return_type.clone(),
            };

            self.build_cfg_block(&method.body, 0, Some(&method_info))?;
            self.methods
                .insert(method.name.clone(), (method_block_index, method_info));
            self.method_ordered_list
                .push((method.name.clone(), method_block_index));
            if method.name == "main" {
                main_block_index = method_block_index;
                break;
            }
        }
        self.blocks
            .get_mut(&1)
            .unwrap()
            .instructions
            .push(CfgIrInstruction::Jump(CfgIrJump {
                target: main_block_index,
            }));
        self.blocks.get_mut(&1).unwrap().next_true_block_index = main_block_index; // parse the program
        self.annotate_method_blocks();
        // self.process_blocks();
        self.collect_all_allocations_in_program()?;
        // self.clean_cfg();
        self.add_jumps_to_blocks();
        self.process_blocks();
        // self.clean_cfg();
        Ok(())
    }

    pub fn process_blocks(&mut self) {
        self.processed_blocks.clear();
        for (&index, block) in &self.blocks {
            let mut args = Vec::new();
            let mut variable_allocations = Vec::new();
            let mut instructions = Vec::new();

            // Get allocations from method_allocations if this block belongs to a method
            if !block.method_name.is_empty()
                && self.is_first_block(block.method_name.clone(), index)
            {
                if let Some(allocations) = self.method_allocations.get(&block.method_name) {
                    for allocation in allocations {
                        match allocation {
                            CfgIrInstruction::AllocateArgument(_) => {
                                args.push(allocation.clone());
                            }
                            CfgIrInstruction::AllocVariable(_)
                            | CfgIrInstruction::AllocArray(_) => {
                                variable_allocations.push(allocation.clone());
                            }
                            _ => {}
                        }
                    }
                }
            }

            // Add remaining instructions
            for instruction in &block.instructions {
                instructions.push(instruction.clone());
            }

            // Create processed block with separated instructions
            let processed_block = CfgBlockProcessed {
                args,
                variable_allocations,
                instructions,
                true_parent_blocks: block.true_parent_blocks.clone(),
                false_parent_blocks: block.false_parent_blocks.clone(),
                method_name: block.method_name.clone(),
                method_index: block.method_index,
                next_true_block_index: block.next_true_block_index,
                next_false_block_index: block.next_false_block_index,
                block_index: index,
            };

            self.processed_blocks.insert(index, processed_block);
        }
    }

    fn annotate_method_blocks(&mut self) {
        // Process each method in the ordered list
        for (method_name, method_entry_index) in &self.method_ordered_list {
            // Create a queue of blocks to process for this method
            let mut queue = Vec::new();
            let mut visited = std::collections::HashSet::new();

            // Start with the method entry block
            queue.push(*method_entry_index);
            visited.insert(*method_entry_index);

            // Process all blocks reachable from the method entry
            while let Some(block_index) = queue.pop() {
                // Skip the exit block (block 0)
                if block_index == 0 {
                    continue;
                }

                // Annotate this block with the method name
                if let Some(block) = self.blocks.get_mut(&block_index) {
                    block.method_name = method_name.clone();

                    // Check if this block has exit block (0) as a child
                    if block.next_true_block_index == 0 || block.next_false_block_index == Some(0) {
                        // Find the method descriptor to check return type
                        if let Some((_, method)) = self.methods.get(method_name) {
                            // If method returns void, add a return instruction
                            if method.result_type == IrReturnType::Void {
                                block
                                    .instructions
                                    .push(CfgIrInstruction::Return(CfgIrReturn {
                                        value: None,
                                        result_type: method.result_type.clone(),
                                    }));
                            } else {
                                // Otherwise, add a control dropped error
                                block
                                    .instructions
                                    .push(CfgIrInstruction::ControlDroppedError(
                                        CfgIrControlDroppedError {
                                            method_name: method_name.clone(),
                                        },
                                    ));
                            }
                        }
                    }

                    // Add true branch to queue if not visited
                    let true_target = block.next_true_block_index;
                    if true_target != 0 && !visited.contains(&true_target) {
                        queue.push(true_target);
                        visited.insert(true_target);
                    }

                    // Add false branch to queue if it exists and not visited
                    if let Some(false_target) = block.next_false_block_index {
                        if false_target != 0 && !visited.contains(&false_target) {
                            queue.push(false_target);
                            visited.insert(false_target);
                        }
                    }
                }
            }
        }
    }

    fn add_jumps_to_blocks(&mut self) {
        // Get all block indices to avoid borrowing conflicts
        let block_indices: Vec<usize> = self.blocks.keys().cloned().collect();

        for block_idx in block_indices {
            if let Some(block) = self.blocks.get_mut(&block_idx) {
                // Check if the block has any instructions
                if !block.instructions.is_empty() {
                    // Get the last instruction
                    let last_instruction = block.instructions.last().unwrap();

                    // Check if the last instruction is not a jump or jump conditional
                    match last_instruction {
                        CfgIrInstruction::Jump(_)
                        | CfgIrInstruction::JumpConditional(_)
                        | CfgIrInstruction::Return(_)
                        | CfgIrInstruction::ControlDroppedError(_)
                        | CfgIrInstruction::Exit => {
                            // Already has a jump, return, or error - no need to add a jump
                        }
                        _ => {
                            // Add a jump to the next_true_block_index
                            let jump = CfgIrInstruction::Jump(CfgIrJump {
                                target: block.next_true_block_index,
                            });
                            block.instructions.push(jump);
                        }
                    }
                } else {
                    // Empty block, add a jump to the next_true_block_index
                    let jump = CfgIrInstruction::Jump(CfgIrJump {
                        target: block.next_true_block_index,
                    });
                    block.instructions.push(jump);
                }
            }
        }
    }

    fn collect_all_allocations_in_program(&mut self) -> Result<(), String> {
        // First collect all method names to avoid borrowing conflict
        let method_names: Vec<String> = self.methods.keys().cloned().collect();

        // Now iterate over the collected names
        for method_name in method_names {
            self.collect_all_allocations_in_method(&method_name)?;
        }
        Ok(())
    }

    fn collect_all_allocations_in_method(&mut self, method_name: &str) -> Result<(), String> {
        // Initialize an empty vector for this method's variables if it doesn't exist
        self.method_allocations
            .entry(method_name.to_string())
            .or_default();

        // First pass: collect all variables
        for block in self.blocks.values() {
            // Skip blocks that don't belong to this method
            if block.method_name != method_name {
                continue;
            }

            // Process all instructions to collect variables
            for instruction in &block.instructions {
                match instruction {
                    CfgIrInstruction::AllocVariable(_alloc) => {
                        // println!("{:?}", instruction);
                        // Add the variable allocation to the method's allocations list
                        self.method_allocations
                            .entry(method_name.to_string())
                            .or_default()
                            .push(instruction.clone());
                    }
                    CfgIrInstruction::AllocArray(_alloc) => {
                        // println!("{:?}", instruction);
                        // Add the array allocation to the method's allocations list
                        self.method_allocations
                            .entry(method_name.to_string())
                            .or_default()
                            .push(instruction.clone());
                    }
                    CfgIrInstruction::AllocateArgument(_alloc) => {
                        // println!("{:?}", instruction);
                        // Add the argument allocation to the method's allocations list
                        self.method_allocations
                            .entry(method_name.to_string())
                            .or_default()
                            .push(instruction.clone());
                    }
                    _ => {} // Ignore other instruction types
                }
            }
        }

        // Second pass: remove allocation instructions
        let block_indices: Vec<usize> = self
            .blocks
            .iter()
            .filter(|(_, block)| block.method_name == method_name)
            .map(|(&idx, _)| idx)
            .collect();

        for block_index in block_indices {
            if let Some(block) = self.blocks.get_mut(&block_index) {
                // Filter out allocation instructions
                block.instructions.retain(|instruction| {
                    !matches!(
                        instruction,
                        CfgIrInstruction::AllocVariable(_)
                            | CfgIrInstruction::AllocArray(_)
                            | CfgIrInstruction::AllocateArgument(_)
                    )
                });
            }
        }

        Ok(())
    }

    fn clean_cfg(&mut self) {
        // Populate true_parent_blocks and false_parent_blocks for all blocks
        let mut true_parents = HashMap::new();
        let mut false_parents = HashMap::new();

        // First collect all parent-child relationships
        for (&index, block) in self.blocks.iter() {
            // Add true branch parent
            let true_target = block.next_true_block_index;
            true_parents
                .entry(true_target)
                .or_insert_with(Vec::new)
                .push(index);

            // Add false branch parent if it exists
            if let Some(false_target) = block.next_false_block_index {
                false_parents
                    .entry(false_target)
                    .or_insert_with(Vec::new)
                    .push(index);
            }
        }

        // Then update all blocks with their parent information
        for (&index, block) in self.blocks.iter_mut() {
            // Set true parents
            if let Some(parents) = true_parents.get(&index) {
                block.true_parent_blocks = parents.clone();
            }

            // Set false parents
            if let Some(parents) = false_parents.get(&index) {
                block.false_parent_blocks = parents.clone();
            }
        }
        // merge empty blocks that go directly to next block with said next block
        // First collect all empty blocks and their next targets
        let mut empty_blocks = Vec::new();
        for (&index, block) in self.blocks.iter() {
            if block.instructions.is_empty() && block.next_false_block_index.is_none() {
                // println!("Block {} is empty and has next true block {}", index, block.next_true_block_index);
                empty_blocks.push(index);
            }
        }

        // Then update all parent blocks to point directly to the targets
        for empty_index in empty_blocks {
            let next_index = self.blocks.get(&empty_index).unwrap().next_true_block_index;
            // println!("Empty block {} has next true block {}, currently getting removed", empty_index, next_index);

            // Get all parent blocks of this empty block
            let mut true_parents = Vec::new();
            let mut false_parents = Vec::new();

            // We need to collect parents before modifying the blocks
            if let Some(empty_block) = self.blocks.get(&empty_index) {
                true_parents = empty_block.true_parent_blocks.clone();
                false_parents = empty_block.false_parent_blocks.clone();
            }

            // Update true parent blocks to point to the target
            for parent_index in &true_parents {
                if let Some(parent_block) = self.blocks.get_mut(parent_index) {
                    parent_block.next_true_block_index = next_index;
                    // println!("Block {} now has next true block {}", parent_index, parent_block.next_true_block_index);
                }
            }
            // println!("Block 37 now has next true block {}... i am confused", self.blocks.get(&37).unwrap().next_true_block_index);

            // Update false parent blocks to point to the target
            for parent_index in &false_parents {
                if let Some(parent_block) = self.blocks.get_mut(parent_index) {
                    parent_block.next_false_block_index = Some(next_index);
                }
            }

            // Update the target block's parent lists
            if let Some(target_block) = self.blocks.get_mut(&next_index) {
                // println!("currently updating parents of block {}", next_index);
                // Remove the empty block from the target's parent lists
                target_block
                    .true_parent_blocks
                    .retain(|&idx| idx != empty_index);
                target_block
                    .false_parent_blocks
                    .retain(|&idx| idx != empty_index);

                // Add the empty block's parents to the target's parent lists
                for &parent_idx in &true_parents {
                    if !target_block.true_parent_blocks.contains(&parent_idx) {
                        target_block.true_parent_blocks.push(parent_idx);
                    }
                }

                for &parent_idx in &false_parents {
                    if !target_block.false_parent_blocks.contains(&parent_idx) {
                        target_block.false_parent_blocks.push(parent_idx);
                    }
                }
            }
        }
    }

    fn build_cfg_block(
        &mut self,
        ir_block: &IrBlock,
        end_index: usize,
        method_info: Option<&CfgIrMethodInformation>,
    ) -> Result<(), String> {
        /*
        let mut block = match self.blocks.get_mut(&self.current_block) {
            Some(block) => block,
            None => return Err(format!("Block with index {} not found", self.current_block)),
        };
        */
        let instructions = self.add_field_allocation(&ir_block.local_symbols, method_info)?;
        self.blocks
            .get_mut(&self.current_block)
            .unwrap()
            .instructions
            .extend(instructions);
        for statement in ir_block.clone().statements {
            // make sure we're updating the correct block (current_block may have been changed by statements)
            /*
            block = match self.blocks.get_mut(&self.current_block) {
                Some(block) => block,
                None => return Err(format!("Block with index {} not found", self.current_block)),
            };
            */
            match statement {
                IrStatement::Assignment(assignment) => {
                    // add assignment to block after linearizing
                    let instructions = self.compute_linearized_assignment(&assignment)?;
                    self.blocks
                        .get_mut(&self.current_block)
                        .unwrap()
                        .instructions
                        .extend(instructions);
                }
                IrStatement::MethodCall(method_call) => {
                    // emit method call primitive, making sure right reference is used
                    self.add_method_call(&method_call, None, self.current_block)?;
                }
                IrStatement::IfElse(if_else) => {
                    self.build_if_else_cfg(&if_else, self.current_block)?;
                }
                IrStatement::ForLoop(for_loop) => {
                    self.build_for_loop_cfg(&for_loop, self.current_block)?;
                }
                IrStatement::WhileLoop(while_loop) => {
                    self.build_while_loop_cfg(&while_loop, self.current_block)?;
                }
                IrStatement::Return(return_statement) => {
                    match return_statement.resolved_type {
                        IrReturnType::Void => {
                            // For void returns, just add a return instruction with no value
                            self.blocks
                                .get_mut(&self.current_block)
                                .unwrap()
                                .instructions
                                .push(CfgIrInstruction::Return(CfgIrReturn {
                                    value: None,
                                    result_type: IrReturnType::Void,
                                }));
                        }
                        _ => {
                            // For returns with values, linearize the expression and add a return instruction
                            if let Some(expr) = &return_statement.value {
                                let temp_var = CfgIrVariable {
                                    origin: CfgIrVarOrigin::Temp,
                                    id: self.next_temp_id,
                                    var_type: return_statement.resolved_type.to_var_type(),
                                };
                                // let temp_var = CfgIrVariable {
                                //     name: format!("t{}", self.next_temp_id),
                                //     var_type: return_statement.resolved_type.to_var_type(),
                                // };
                                self.next_temp_id += 1;

                                let instructions = self
                                    .compute_instructions_for_expression(expr, temp_var.clone())?;
                                let block = self.blocks.get_mut(&self.current_block).unwrap();
                                // println!(
                                //     "HERE I AM! Allocating temp variable for return with index {}",
                                //     self.next_temp_id
                                // );
                                block.instructions.push(CfgIrInstruction::AllocVariable(
                                    CfgIrAllocVariable {
                                        variable: temp_var.clone(),
                                        var_type: return_statement.resolved_type.to_var_type(),
                                    },
                                ));
                                block.instructions.extend(instructions);
                                block
                                    .instructions
                                    .push(CfgIrInstruction::Return(CfgIrReturn {
                                        value: Some(CfgIrValue::Variable(temp_var)),
                                        result_type: return_statement.resolved_type,
                                    }));
                            } else {
                                return Err(
                                    "Non-void return statement missing return value".to_string()
                                );
                            }
                        }
                    }
                    // For return statements, set the next true block to be 0 (exit block)
                    let block = self.blocks.get_mut(&self.current_block).unwrap();
                    block.next_true_block_index = 0; // Exit block

                    // Create a new block after the return
                    let new_block_index = *self.blocks.keys().max().unwrap_or(&0) + 1;
                    self.blocks.insert(new_block_index, CfgBlock::new());

                    // Set the new block as the current block
                    self.current_block = new_block_index;
                }
                IrStatement::Break => {
                    let instruction = self.add_break();
                    self.blocks
                        .get_mut(&self.current_block)
                        .unwrap()
                        .instructions
                        .push(instruction);
                    // Set the next true block to be self.break_to
                    let block = self.blocks.get_mut(&self.current_block).unwrap();
                    block.next_true_block_index = self.break_to;

                    // Create a new block after the break
                    let new_block_index = *self.blocks.keys().max().unwrap_or(&0) + 1;
                    self.blocks.insert(new_block_index, CfgBlock::new());

                    // Set the new block as the current block
                    self.current_block = new_block_index;
                }

                IrStatement::Continue => {
                    let instruction = self.add_continue();
                    self.blocks
                        .get_mut(&self.current_block)
                        .unwrap()
                        .instructions
                        .push(instruction);
                    // Set the next true block to be self.continue_to
                    let block = self.blocks.get_mut(&self.current_block).unwrap();
                    block.next_true_block_index = self.continue_to;

                    // Create a new block after the continue
                    let new_block_index = *self.blocks.keys().max().unwrap_or(&0) + 1;
                    self.blocks.insert(new_block_index, CfgBlock::new());

                    // Set the new block as the current block
                    self.current_block = new_block_index;
                }
            }
        }
        let block = self.blocks.get_mut(&self.current_block).unwrap();
        block.next_true_block_index = end_index;
        Ok(())
    }

    fn add_field_allocation(
        &mut self,
        symbol_table: &SymbolTable,
        method_info: Option<&CfgIrMethodInformation>,
    ) -> Result<Vec<CfgIrInstruction>, String> {
        let mut instructions = Vec::new();
        // let mut imports = Vec::new();
        let mut variables = Vec::new();
        for (name, symbol) in symbol_table.symbols.iter() {
            match symbol {
                Symbol::Import(_, _) => {
                    // imports are handled in the imports block
                    // no need to add imports actually
                    /*
                    imports.push(CfgIrInstruction::Import(CfgIrImport {
                        name: name.clone(),
                    }));
                    */
                }
                Symbol::Variable(descriptor, unique_id) => {
                    // add allocation to block
                    if descriptor.is_array {
                        variables.push(CfgIrInstruction::AllocArray(CfgIrAllocArray {
                            array: CfgIrVariable {
                                origin: CfgIrVarOrigin::Canonical(name.clone()),
                                id: *unique_id,
                                var_type: descriptor.var_type.clone(),
                            },
                            // array: CfgIrVariable {
                            //     name: format!("{}_{}", name, unique_id),
                            //     var_type: descriptor.var_type.clone(),
                            // },
                            var_type: descriptor.var_type.clone(),
                            size: descriptor.array_size.unwrap(),
                        }));
                    } else {
                        // Check if this variable is a method parameter
                        let is_method_param = if let Some(method_info) = method_info {
                            // Find the index of this variable in the method arguments
                            let arg_index = method_info
                                .args
                                .iter()
                                // .position(|arg| arg.name == format!("{}_{}", name, unique_id));
                                .position(|arg| matches!(arg.origin.clone(), CfgIrVarOrigin::Canonical(canon_name) if canon_name == *name) && arg.id == *unique_id);

                            if let Some(index) = arg_index {
                                // This is a method parameter, use AllocateArgument
                                variables.push(CfgIrInstruction::AllocateArgument(
                                    CfgIrAllocateArgument {
                                        // dest: CfgIrVariable {
                                        //     name: format!("{}_{}", name, unique_id),
                                        //     var_type: descriptor.var_type.clone(),
                                        // },
                                        dest: CfgIrVariable {
                                            origin: CfgIrVarOrigin::Canonical(name.clone()),
                                            id: *unique_id,
                                            var_type: descriptor.var_type.clone(),
                                        },
                                        arg_index: index,
                                        result_type: descriptor.var_type.clone(),
                                    },
                                ));
                                true
                            } else {
                                false
                            }
                        } else {
                            false
                        };

                        // If not a method parameter, use regular variable allocation
                        if !is_method_param {
                            variables.push(CfgIrInstruction::AllocVariable(CfgIrAllocVariable {
                                // variable: CfgIrVariable {
                                //     name: format!("{}_{}", name, unique_id),
                                //     var_type: descriptor.var_type.clone(),
                                // },
                                variable: CfgIrVariable {
                                    origin: CfgIrVarOrigin::Canonical(name.clone()),
                                    id: *unique_id,
                                    var_type: descriptor.var_type.clone(),
                                },
                                var_type: descriptor.var_type.clone(),
                            }));
                        }
                    }
                }
                _ => {}
            }
        }
        // instructions.extend(imports);
        instructions.extend(variables);

        Ok(instructions)
    }

    fn compute_linearized_binary_expression(
        &mut self,
        expression: &IrExpression,
        result_var: CfgIrVariable,
    ) -> Result<Vec<CfgIrInstruction>, String> {
        match expression {
            IrExpression::BinaryOp {
                op,
                left,
                right,
                resolved_type,
            } => {
                let mut instructions = Vec::new();

                // Linearize left side
                let left_value = self.linearize_subexpression(left, &mut instructions)?;

                // Linearize right side
                let right_value = self.linearize_subexpression(right, &mut instructions)?;

                // Add the binary operation instruction
                instructions.push(CfgIrInstruction::BinaryOp(CfgIrBinaryOp {
                    dest: result_var,
                    op: op.clone(),
                    left: left_value,
                    right: right_value,
                    result_type: resolved_type.clone(),
                }));

                Ok(instructions)
            }
            _ => Err(format!("Expected binary expression, got {:?}", expression)),
        }
    }

    fn linearize_subexpression(
        &mut self,
        expr: &IrExpression,
        instructions: &mut Vec<CfgIrInstruction>,
    ) -> Result<CfgIrValue, String> {
        match expr {
            IrExpression::BinaryOp {
                op: _,
                left: _,
                right: _,
                resolved_type,
            } => {
                // Create new temp variable for this subexpression
                // let temp_var = CfgIrVariable {
                //     name: format!("t{}", self.next_temp_id),
                //     var_type: resolved_type.clone(),
                // };
                let temp_var = CfgIrVariable {
                    origin: CfgIrVarOrigin::Temp,
                    id: self.next_temp_id,
                    var_type: resolved_type.clone(),
                };
                // println!(
                //     "HERE I AM! binary op Allocating temp variable for return with index {}",
                //     self.next_temp_id
                // );
                self.next_temp_id += 1;

                // Add allocation for the temp variable
                instructions.push(CfgIrInstruction::AllocVariable(CfgIrAllocVariable {
                    variable: temp_var.clone(),
                    var_type: resolved_type.clone(),
                }));

                // Recursively linearize the binary operation
                let sub_instructions =
                    self.compute_linearized_binary_expression(expr, temp_var.clone())?;
                instructions.extend(sub_instructions);
                Ok(CfgIrValue::Variable(temp_var))
            }
            IrExpression::Literal(literal) => {
                // Check if the literal value is a string. If it is, store it in a variable declared in the top block
                if let IrValue::String(string_value) = &literal.value {
                    // let temp_var = CfgIrVariable {
                    //     name: format!("t{}", self.next_temp_id),
                    //     var_type: literal.resolved_type.clone(),
                    // };
                    let str_var = CfgIrVariable {
                        origin: CfgIrVarOrigin::String,
                        id: self.get_next_fmt_str_id(),
                        var_type: literal.resolved_type.clone(),
                    };
                    // println!("HERE I AM! Literal Allocating temp variable for return with index {} and value {}", self.next_temp_id, string_value);
                    // self.next_temp_id += 1;
                    // First, create the instruction
                    let string_assign = CfgIrInstruction::StringAssign(CfgIrStringAssign {
                        dest: str_var.clone(),
                        value: string_value.clone(),
                    });
                    // Then push to block 1
                    self.blocks
                        .get_mut(&1)
                        .unwrap()
                        .instructions
                        .push(string_assign);

                    return Ok(CfgIrValue::Variable(str_var));
                }
                // println!(
                //     "variable was a literal with type {:?}",
                //     literal.resolved_type
                // );
                Ok(CfgIrValue::Literal(CfgIrLiteral {
                    value: literal.value.clone(),
                    var_type: literal.resolved_type.clone(),
                }))
            }
            IrExpression::Location(location) => {
                // Handle array access if this is an array location
                match location {
                    IrLocation::Variable {
                        name,
                        id,
                        // unique_name,
                        descriptor,
                        // } => Ok(CfgIrValue::Variable(CfgIrVariable {
                        //     name: unique_name.clone(),
                        //     var_type: descriptor.var_type.clone(),
                        // })),
                    } => Ok(CfgIrValue::Variable(CfgIrVariable {
                        origin: CfgIrVarOrigin::Canonical(name.clone()),
                        id: *id,
                        var_type: descriptor.var_type.clone(),
                    })),
                    IrLocation::Array {
                        name,
                        id,
                        // unique_name,
                        index,
                        descriptor,
                    } => {
                        let index_value = self.linearize_subexpression(index, instructions)?;
                        // Create a temporary variable for the array element
                        // let temp_var = CfgIrVariable {
                        //     name: format!("t{}", self.next_temp_id),
                        //     var_type: descriptor.var_type.clone(),
                        // };
                        let temp_var = CfgIrVariable {
                            origin: CfgIrVarOrigin::Temp,
                            id: self.next_temp_id,
                            var_type: descriptor.var_type.clone(),
                        };
                        self.next_temp_id += 1;
                        // println!("HERE I AM! Array access Allocating temp variable for return with index {}", self.next_temp_id);
                        // Add allocation for the temp variable
                        instructions.push(CfgIrInstruction::AllocVariable(CfgIrAllocVariable {
                            variable: temp_var.clone(),
                            var_type: descriptor.var_type.clone(),
                        }));

                        // Add array access instruction
                        instructions.push(CfgIrInstruction::ArrayRead(CfgIrArrayRead {
                            dest: temp_var.clone(),
                            array: CfgIrVariable {
                                origin: CfgIrVarOrigin::Canonical(name.clone()),
                                id: id.clone(),
                                var_type: descriptor.var_type.clone(),
                            },
                            // array_name: unique_name.clone(),
                            index: index_value,
                            result_type: descriptor.var_type.clone(),
                        }));
                        Ok(CfgIrValue::Variable(temp_var))
                    }
                }
            }
            IrExpression::MethodCall(method_call) => {
                // let temp_var = CfgIrVariable {
                //     name: format!("t_methodcall{}", self.next_temp_id),
                //     var_type: method_call.resolved_type.clone().to_var_type(),
                // };
                let temp_var = CfgIrVariable {
                    origin: CfgIrVarOrigin::Temp,
                    id: self.next_temp_id,
                    var_type: method_call.resolved_type.clone().to_var_type(),
                };
                self.next_temp_id += 1;
                // println!(
                //     "HERE I AM! Method call Allocating temp variable for return with index {}",
                //     self.next_temp_id
                // );
                // Add allocation for the temp variable
                instructions.push(CfgIrInstruction::AllocVariable(CfgIrAllocVariable {
                    variable: temp_var.clone(),
                    var_type: method_call.resolved_type.clone().to_var_type(),
                }));

                // Add method call instruction
                instructions.extend(self.compute_method_call(method_call, Some(temp_var.clone()))?);
                Ok(CfgIrValue::Variable(temp_var))
            }
            IrExpression::Length { descriptor, .. } => Ok(CfgIrValue::Literal(CfgIrLiteral {
                value: IrValue::Int(descriptor.array_size.unwrap() as i32),
                var_type: IrVarType::Int,
            })),
            IrExpression::Cast { expr, to_type, .. } => {
                // Create temp variable for cast result
                // let temp_var = CfgIrVariable {
                //     name: format!("t{}", self.next_temp_id),
                //     var_type: to_type.clone(),
                // };
                let temp_var = CfgIrVariable {
                    origin: CfgIrVarOrigin::Temp,
                    id: self.next_temp_id,
                    var_type: to_type.clone(),
                };
                self.next_temp_id += 1;
                // println!(
                //     "HERE I AM! Cast Allocating temp variable for return with index {}",
                //     self.next_temp_id
                // );
                // Add allocation for the temp variable
                instructions.push(CfgIrInstruction::AllocVariable(CfgIrAllocVariable {
                    variable: temp_var.clone(),
                    var_type: to_type.clone(),
                }));

                // Linearize the expression being cast
                let expr_value = self.linearize_subexpression(expr, instructions)?;

                // Add cast instruction
                instructions.push(CfgIrInstruction::Cast(CfgIrCast {
                    dest: temp_var.clone(),
                    source: expr_value.clone(),
                    source_type: match &expr_value {
                        CfgIrValue::Variable(var) => var.var_type.clone(),
                        CfgIrValue::Literal(lit) => lit.var_type.clone(),
                    },
                    target_type: to_type.clone(),
                }));

                Ok(CfgIrValue::Variable(temp_var))
            }
        }
    }

    // TODO: be careful, i think this code gives one too many instructions?
    fn compute_instructions_for_expression(
        &mut self,
        expression: &IrExpression,
        result_var: CfgIrVariable,
    ) -> Result<Vec<CfgIrInstruction>, String> {
        let mut instructions = Vec::new();

        // Add allocation for the result variable
        /*
        // THIS MIGHT BE IMPORTANT?
        instructions.push(CfgIrInstruction::AllocVariable(CfgIrAllocVariable {
            variable: result_var.clone(),
            var_type: result_var.var_type.clone(),
        }));
        */

        match expression {
            IrExpression::BinaryOp {
                op,
                left,
                right,
                resolved_type,
            } => {
                instructions
                    .extend(self.compute_linearized_binary_expression(expression, result_var)?);
            }
            _ => {
                // For non-binary expressions, just linearize and assign to result
                let value = self.linearize_subexpression(expression, &mut instructions)?;
                instructions.push(CfgIrInstruction::Assign(CfgIrAssign {
                    dest: result_var.clone(),
                    source: value,
                    result_type: result_var.var_type.clone(),
                }));
            }
        }

        Ok(instructions)
    }

    fn compute_linearized_assignment(
        &mut self,
        assignment: &IrAssignment,
    ) -> Result<Vec<CfgIrInstruction>, String> {
        match assignment {
            IrAssignment::EqualAssignment(equal_assignment) => {
                return self.compute_linearized_equal_assignment(equal_assignment)
            }
            IrAssignment::AugmentedAssignment(augmented_assignment) => {
                return self.compute_linearized_augmented_assignment(augmented_assignment)
            }
        }
    }

    fn compute_linearized_augmented_assignment(
        &mut self,
        assignment: &IrAugmentedAssignment,
    ) -> Result<Vec<CfgIrInstruction>, String> {
        let mut instructions = Vec::new();
        match &assignment.target {
            IrLocation::Variable {
                name,
                id,
                // unique_name,
                descriptor,
            } => {
                // For variable assignments, create a CfgIrVariable for the target
                let target_var = CfgIrVariable {
                    origin: CfgIrVarOrigin::Canonical(name.clone()),
                    id: id.clone(),
                    // name: unique_name.clone(),
                    var_type: descriptor.var_type.clone(),
                };

                // let temp_var = CfgIrVariable {
                //     name: format!("t{}", self.next_temp_id),
                //     var_type: descriptor.var_type.clone(),
                // };
                let temp_var = CfgIrVariable {
                    origin: CfgIrVarOrigin::Temp,
                    id: self.next_temp_id,
                    var_type: descriptor.var_type.clone(),
                };
                self.next_temp_id += 1;
                instructions.push(CfgIrInstruction::AllocVariable(CfgIrAllocVariable {
                    variable: temp_var.clone(),
                    var_type: descriptor.var_type.clone(),
                }));

                // Compute instructions for the expression, storing result in target variable
                instructions.extend(
                    self.compute_instructions_for_expression(&assignment.value, temp_var.clone())?,
                );

                let modify_instruction = CfgIrInstruction::BinaryOp(CfgIrBinaryOp {
                    dest: target_var.clone(),
                    op: assignment.operation.clone(),
                    left: CfgIrValue::Variable(target_var.clone()),
                    right: CfgIrValue::Variable(temp_var),
                    result_type: descriptor.var_type.clone(),
                });
                instructions.push(modify_instruction)
            }
            IrLocation::Array {
                name,
                id,
                // unique_name,
                index,
                descriptor,
            } => {
                // Create a temp variable for the index
                // let index_temp_var = CfgIrVariable {
                //     name: format!("t{}", self.next_temp_id),
                //     var_type: IrVarType::Int, // Array indices are integers
                // };
                let index_temp_var = CfgIrVariable {
                    origin: CfgIrVarOrigin::Temp,
                    id: self.next_temp_id,
                    var_type: IrVarType::Int,
                };
                self.next_temp_id += 1;
                // println!(
                //     "HERE I AM! Array assignment Allocating temp variable for return with index {}",
                //     self.next_temp_id
                // );
                instructions.push(CfgIrInstruction::AllocVariable(CfgIrAllocVariable {
                    variable: index_temp_var.clone(),
                    var_type: IrVarType::Int,
                }));

                // Compute instructions for the index expression, storing result in index_temp_var
                instructions.extend(
                    self.compute_instructions_for_expression(index, index_temp_var.clone())?,
                );

                // for array assignments, store the current value of the array in a temp variable
                // let array_temp_var = CfgIrVariable {
                //     name: format!("t{}", self.next_temp_id),
                //     var_type: descriptor.var_type.clone(),
                // };
                let array_temp_var = CfgIrVariable {
                    origin: CfgIrVarOrigin::Temp,
                    id: self.next_temp_id,
                    var_type: descriptor.var_type.clone(),
                };
                self.next_temp_id += 1;
                instructions.push(CfgIrInstruction::AllocVariable(CfgIrAllocVariable {
                    variable: array_temp_var.clone(),
                    var_type: descriptor.var_type.clone(),
                }));

                instructions.push(CfgIrInstruction::ArrayRead(CfgIrArrayRead {
                    dest: array_temp_var.clone(),
                    // array_name: unique_name.clone(),
                    array: CfgIrVariable {
                        origin: CfgIrVarOrigin::Canonical(name.clone()),
                        id: id.clone(),
                        var_type: descriptor.var_type.clone(),
                    },
                    index: CfgIrValue::Variable(index_temp_var.clone()),
                    result_type: descriptor.var_type.clone(),
                }));

                // For array assignments, create a temporary variable for the value
                // let temp_var = CfgIrVariable {
                //     name: format!("t{}", self.next_temp_id),
                //     var_type: descriptor.var_type.clone(),
                // };
                let temp_var = CfgIrVariable {
                    origin: CfgIrVarOrigin::Temp,
                    id: self.next_temp_id,
                    var_type: descriptor.var_type.clone(),
                };
                self.next_temp_id += 1;
                // println!(
                //     "HERE I AM! Array assignment Allocating temp variable for return with index {}",
                //     self.next_temp_id
                // );
                instructions.push(CfgIrInstruction::AllocVariable(CfgIrAllocVariable {
                    variable: temp_var.clone(),
                    var_type: descriptor.var_type.clone(),
                }));

                // Compute instructions for the expression, storing result in temp variable

                instructions.extend(
                    self.compute_instructions_for_expression(&assignment.value, temp_var.clone())?,
                );

                // create a new temp variable for the array value op right hand value
                // let array_value_temp_var = CfgIrVariable {
                //     name: format!("t{}", self.next_temp_id),
                //     var_type: descriptor.var_type.clone(),
                // };
                let array_value_temp_var = CfgIrVariable {
                    origin: CfgIrVarOrigin::Temp,
                    id: self.next_temp_id,
                    var_type: descriptor.var_type.clone(),
                };
                self.next_temp_id += 1;
                instructions.push(CfgIrInstruction::AllocVariable(CfgIrAllocVariable {
                    variable: array_value_temp_var.clone(),
                    var_type: descriptor.var_type.clone(),
                }));

                instructions.push(CfgIrInstruction::BinaryOp(CfgIrBinaryOp {
                    dest: array_value_temp_var.clone(),
                    op: assignment.operation.clone(),
                    left: CfgIrValue::Variable(array_temp_var),
                    right: CfgIrValue::Variable(temp_var),
                    result_type: descriptor.var_type.clone(),
                }));
                // Add array write instruction
                instructions.push(CfgIrInstruction::ArrayWrite(CfgIrArrayWrite {
                    // array_name: unique_name.clone(),
                    array: CfgIrVariable {
                        origin: CfgIrVarOrigin::Canonical(name.clone()),
                        id: id.clone(),
                        var_type: descriptor.var_type.clone(),
                    },
                    index: CfgIrValue::Variable(index_temp_var.clone()),
                    value: CfgIrValue::Variable(array_value_temp_var),
                }));
            }
        }

        Ok(instructions)
    }

    fn compute_linearized_equal_assignment(
        &mut self,
        assignment: &IrEqualAssignment,
    ) -> Result<Vec<CfgIrInstruction>, String> {
        let mut instructions = Vec::new();
        match &assignment.target {
            IrLocation::Variable {
                name,
                id,
                // unique_name,
                descriptor,
            } => {
                // For variable assignments, create a CfgIrVariable for the target
                // let target_var = CfgIrVariable {
                //     name: unique_name.clone(),
                //     var_type: descriptor.var_type.clone(),
                // };
                let target_var = CfgIrVariable {
                    origin: CfgIrVarOrigin::Canonical(name.clone()),
                    id: id.clone(),
                    var_type: descriptor.var_type.clone(),
                };

                // Compute instructions for the expression, storing result in target variable
                instructions.extend(
                    self.compute_instructions_for_expression(&assignment.value, target_var)?,
                );
            }
            IrLocation::Array {
                name,
                id,
                // unique_name,
                index,
                descriptor,
            } => {
                // Create a temp variable for the index
                // let index_temp_var = CfgIrVariable {
                //     name: format!("t{}", self.next_temp_id),
                //     var_type: IrVarType::Int, // Array indices are integers
                // };
                let index_temp_var = CfgIrVariable {
                    origin: CfgIrVarOrigin::Temp,
                    id: self.next_temp_id,
                    var_type: IrVarType::Int,
                };
                self.next_temp_id += 1;
                // println!(
                //     "HERE I AM! Array assignment Allocating temp variable for return with index {}",
                //     self.next_temp_id
                // );
                instructions.push(CfgIrInstruction::AllocVariable(CfgIrAllocVariable {
                    variable: index_temp_var.clone(),
                    var_type: IrVarType::Int,
                }));

                // Compute instructions for the index expression, storing result in index_temp_var
                instructions.extend(
                    self.compute_instructions_for_expression(index, index_temp_var.clone())?,
                );

                // For array assignments, create a temporary variable for the value
                // let temp_var = CfgIrVariable {
                //     name: format!("t{}", self.next_temp_id),
                //     var_type: descriptor.var_type.clone(),
                // };
                let temp_var = CfgIrVariable {
                    origin: CfgIrVarOrigin::Temp,
                    id: self.next_temp_id,
                    var_type: descriptor.var_type.clone(),
                };
                self.next_temp_id += 1;
                // println!(
                //     "HERE I AM! Array assignment Allocating temp variable for return with index {}",
                //     self.next_temp_id
                // );
                instructions.push(CfgIrInstruction::AllocVariable(CfgIrAllocVariable {
                    variable: temp_var.clone(),
                    var_type: descriptor.var_type.clone(),
                }));

                // Compute instructions for the expression, storing result in temp variable

                instructions.extend(
                    self.compute_instructions_for_expression(&assignment.value, temp_var.clone())?,
                );

                // Add array write instruction
                instructions.push(CfgIrInstruction::ArrayWrite(CfgIrArrayWrite {
                    array: CfgIrVariable {
                        origin: CfgIrVarOrigin::Canonical(name.clone()),
                        id: id.clone(),
                        var_type: descriptor.var_type.clone(),
                    },
                    // array_name: unique_name.clone(),
                    index: CfgIrValue::Variable(index_temp_var),
                    value: CfgIrValue::Variable(temp_var),
                }));
            }
        }

        Ok(instructions)
    }

    fn add_method_call(
        &mut self,
        method_call: &IrMethodCall,
        store_location: Option<CfgIrVariable>,
        current_block_index: usize,
    ) -> Result<(), String> {
        // Create a new CfgIrMethodCall

        // println!("method call: {:?}", method_call);
        let method_instructions = self.compute_method_call(method_call, store_location)?;
        let current_block = self.blocks.get_mut(&current_block_index).unwrap();
        // Add the method call instruction to the current block
        current_block.instructions.extend(method_instructions);
        Ok(())
    }

    fn compute_method_call(
        &mut self,
        method_call: &IrMethodCall,
        store_location: Option<CfgIrVariable>,
    ) -> Result<Vec<CfgIrInstruction>, String> {
        let mut instructions = Vec::new();

        let mut cfg_method_call = CfgIrMethodCall {
            dest: store_location.clone(),
            name: method_call.name.clone(),
            args: Vec::new(),
            result_type: method_call.resolved_type.clone(),
        };

        // Process each argument
        for arg in &method_call.args {
            // Linearize the argument expression
            let mut arg_instructions = Vec::new();
            let arg_value = self.linearize_subexpression(arg, &mut arg_instructions)?;
            instructions.extend(arg_instructions);

            // Add the linearized argument to the method call
            cfg_method_call.args.push(arg_value);
        }

        // println!("CfgMethodCall args = {:?}", cfg_method_call.args.clone());

        // Create the method call instruction
        let call_instruction = CfgIrInstruction::Call(cfg_method_call);
        instructions.push(call_instruction);

        return Ok(instructions);
    }

    fn add_break(&mut self) -> CfgIrInstruction {
        // println!(
        //     "Adding break to block {}, jumping to {}",
        //     self.current_block, self.break_to
        // );
        let jump = CfgIrJump {
            target: self.break_to,
        };
        CfgIrInstruction::Jump(jump)
    }

    fn add_continue(&mut self) -> CfgIrInstruction {
        // println!(
        //     "Adding continue to block {}, jumping to {}",
        //     self.current_block, self.continue_to
        // );
        let jump = CfgIrJump {
            target: self.continue_to,
        };
        CfgIrInstruction::Jump(jump)
    }

    fn build_if_else_cfg(
        &mut self,
        if_else: &IrIfElse,
        current_block_index: usize,
    ) -> Result<(), String> {
        // Header is where the
        let header_index = *self.blocks.keys().max().unwrap_or(&0) + 1;
        self.blocks.insert(header_index, CfgBlock::new());
        let current_block = self.blocks.get_mut(&current_block_index).unwrap();
        current_block.next_true_block_index = header_index;

        // println!(
        //     "Created if-condition header block with index {}",
        //     header_index
        // );

        let true_index = header_index + 1;
        self.blocks.insert(true_index, CfgBlock::new());

        let false_index = true_index + 1;
        self.blocks.insert(false_index, CfgBlock::new());
        // println!("Created if-false block with index {}", false_index);

        let after_index = if if_else.else_block.is_some() {
            false_index + 1
        } else {
            false_index
        };
        self.blocks.insert(after_index, CfgBlock::new());
        // println!("Created if-after block with index {}", after_index);

        // construct blocks for the short circuiting
        // call build_short_circuit_cfg thing
        let _ =
            self.build_short_circuit_cfg(&if_else.condition, header_index, true_index, false_index);
        // recursively build cfg for true block
        self.current_block = true_index;
        self.build_cfg_block(&if_else.if_block, after_index, None)?;

        if let Some(else_block) = &if_else.else_block {
            self.current_block = false_index;
            self.build_cfg_block(&else_block, after_index, None)?;
        }

        // continue building the cfg for the block
        self.current_block = after_index;
        Ok(())
    }

    fn build_while_loop_cfg(
        &mut self,
        while_loop: &IrWhileLoop,
        current_block_index: usize,
    ) -> Result<(), String> {
        let header_index = *self.blocks.keys().max().unwrap_or(&0) + 1;
        self.blocks.insert(header_index, CfgBlock::new());
        let current_block = self.blocks.get_mut(&current_block_index).unwrap();
        current_block.next_true_block_index = header_index;

        self.break_stack.push(self.break_to);
        self.continue_stack.push(self.continue_to);
        // println!(
        //     "Created while-condition header block with index {}",
        //     header_index
        // );

        let true_index = header_index + 1;
        self.blocks.insert(true_index, CfgBlock::new());
        // println!("Created while-body block with index {}", true_index);

        let after_index = header_index + 2;
        self.blocks.insert(after_index, CfgBlock::new());
        // println!("Created while-after block with index {}", after_index);

        self.build_short_circuit_cfg(&while_loop.condition, header_index, true_index, after_index)?;
        self.current_block = true_index;
        self.break_to = after_index;
        self.continue_to = header_index;
        // println!(
        //     "Setting break to after index {}, and continue to {}",
        //     self.break_to, self.continue_to
        // );
        self.build_cfg_block(&while_loop.body, header_index, None)?;
        self.current_block = after_index;
        self.break_to = self.break_stack.pop().unwrap_or(0);
        self.continue_to = self.continue_stack.pop().unwrap_or(0);
        Ok(())
    }

    fn build_for_loop_cfg(
        &mut self,
        for_loop: &IrForLoop,
        current_block_index: usize,
    ) -> Result<(), String> {
        let header_index = *self.blocks.keys().max().unwrap_or(&0) + 1;
        self.blocks.insert(header_index, CfgBlock::new());
        self.blocks
            .get_mut(&current_block_index)
            .unwrap()
            .next_true_block_index = header_index;
        // println!(
        //     "Created for-condition header block with index {}",
        //     header_index
        // );

        self.break_stack.push(self.break_to);
        self.continue_stack.push(self.continue_to);
        let true_index = header_index + 1;
        self.blocks.insert(true_index, CfgBlock::new());
        // println!("Created for-body block with index {}", true_index);

        let after_index = header_index + 2;
        self.blocks.insert(after_index, CfgBlock::new());
        // println!("Created for-after block with index {}", after_index);

        // Store the loop variable information for later use
        let loop_var_info = match &for_loop.loop_var {
            IrLocation::Variable {
                name,
                id,
                // unique_name,
                descriptor,
            } => (name.clone(), id.clone(), descriptor.clone()),
            IrLocation::Array {
                name,
                id,
                // unique_name,
                descriptor,
                ..
            } => (name.clone(), id.clone(), descriptor.clone()),
        };

        // loop_var_is_array should be false
        let loop_variable = CfgIrVariable {
            origin: CfgIrVarOrigin::Canonical(loop_var_info.0.clone()),
            id: loop_var_info.1.clone(),
            var_type: loop_var_info.2.var_type.clone(),
        };

        let instructions =
            self.compute_instructions_for_expression(&for_loop.initial_val, loop_variable.clone())?;
        self.blocks
            .get_mut(&current_block_index)
            .unwrap()
            .instructions
            .extend(instructions);
        self.build_short_circuit_cfg(&for_loop.condition, header_index, true_index, after_index)?;

        let update_index = *self.blocks.keys().max().unwrap_or(&0) + 1;
        let mut update_block = CfgBlock::new();
        let update_instructions = self.compute_linearized_assignment(&for_loop.update)?;
        update_block.instructions.extend(update_instructions);
        update_block.next_true_block_index = header_index;
        self.blocks.insert(update_index, update_block);
        // println!("Created for-update block with index {}", update_index);

        self.current_block = true_index;
        self.break_to = after_index;
        self.continue_to = update_index;
        // println!(
        //     "Setting break to after index {}, and continue to {}",
        //     self.break_to, self.continue_to
        // );
        self.build_cfg_block(&for_loop.body, update_index, None)?;

        self.current_block = after_index;
        self.break_to = self.break_stack.pop().unwrap_or(0);
        self.continue_to = self.continue_stack.pop().unwrap_or(0);

        Ok(())
    }

    fn build_short_circuit_cfg(
        &mut self,
        boolean_expression: &IrExpression,
        header_index: usize, // Where
        true_index: usize,
        false_index: usize,
    ) -> Result<(), String> {
        // First collect all the blocks we need to create
        let mut blocks_to_create = Vec::new();
        // println!(
        //     "Building short-circuit cfg for boolean expression at header index {}",
        //     header_index
        // );
        self.plan_short_circuit_blocks(
            boolean_expression,
            header_index,
            true_index,
            false_index,
            &mut blocks_to_create,
        )?;

        // Now create all the blocks
        for (index, block) in blocks_to_create {
            self.blocks.insert(index, block);
        }

        Ok(())
    }

    fn plan_short_circuit_blocks(
        &mut self,
        boolean_expression: &IrExpression,
        current_index: usize,
        true_index: usize,
        false_index: usize,
        blocks: &mut Vec<(usize, CfgBlock)>,
    ) -> Result<(), String> {
        let mut current_block = CfgBlock::new();

        match boolean_expression {
            IrExpression::BinaryOp {
                op,
                left,
                right,
                resolved_type,
            } => {
                match op {
                    IrBinaryOperator::Logical(logical_op) => {
                        match logical_op {
                            IrLogicalOp::And => {
                                // Create block for right expression
                                let right_expr_index = *self.blocks.keys().max().unwrap_or(&0) + 1;

                                // Left expression result
                                // let temp_var = CfgIrVariable {
                                //     name: format!("t{}", self.next_temp_id),
                                //     var_type: resolved_type.clone(),
                                // };
                                let temp_var = CfgIrVariable {
                                    origin: CfgIrVarOrigin::Temp,
                                    id: self.next_temp_id,
                                    var_type: resolved_type.clone(),
                                };
                                // println!("HERE I AM! Allocating temp variable for AND return with index {}", self.next_temp_id);
                                self.next_temp_id += 1;
                                current_block
                                    .instructions
                                    .push(CfgIrInstruction::AllocVariable(CfgIrAllocVariable {
                                        variable: temp_var.clone(),
                                        var_type: resolved_type.clone(),
                                    }));

                                // Evaluate left expression
                                current_block.instructions.extend(
                                    self.compute_instructions_for_expression(
                                        &left,
                                        temp_var.clone(),
                                    )?,
                                );

                                // Add conditional jump
                                current_block.next_true_block_index = right_expr_index;
                                current_block.next_false_block_index = Some(false_index);
                                current_block
                                    .instructions
                                    .push(CfgIrInstruction::JumpConditional(
                                        CfgIrJumpConditional {
                                            variable: temp_var,
                                            true_target: right_expr_index,
                                            false_target: false_index,
                                        },
                                    ));
                                blocks.push((current_index, current_block));
                                // println!("Created short-circuit evaluation block for right AND expression with index {}", current_index);

                                // Plan right expression block
                                self.plan_short_circuit_blocks(
                                    right,
                                    right_expr_index,
                                    true_index,
                                    false_index,
                                    blocks,
                                )?;
                            }
                            IrLogicalOp::Or => {
                                // Create block for right expression
                                let right_expr_index = *self.blocks.keys().max().unwrap_or(&0) + 1;
                                self.next_temp_id += 1;

                                // Left expression result
                                // let temp_var = CfgIrVariable {
                                //     name: format!("t{}", self.next_temp_id),
                                //     var_type: resolved_type.clone(),
                                // };
                                let temp_var = CfgIrVariable {
                                    origin: CfgIrVarOrigin::Temp,
                                    id: self.next_temp_id,
                                    var_type: resolved_type.clone(),
                                };
                                self.next_temp_id += 1;
                                // println!("HERE I AM! Allocating temp variable for OR return with index {}", self.next_temp_id);
                                current_block
                                    .instructions
                                    .push(CfgIrInstruction::AllocVariable(CfgIrAllocVariable {
                                        variable: temp_var.clone(),
                                        var_type: resolved_type.clone(),
                                    }));

                                // Evaluate left expression
                                current_block.instructions.extend(
                                    self.compute_instructions_for_expression(
                                        left,
                                        temp_var.clone(),
                                    )?,
                                );

                                // Add conditional jump
                                current_block.next_true_block_index = true_index;
                                current_block.next_false_block_index = Some(right_expr_index);
                                current_block
                                    .instructions
                                    .push(CfgIrInstruction::JumpConditional(
                                        CfgIrJumpConditional {
                                            variable: temp_var,
                                            true_target: true_index,
                                            false_target: right_expr_index,
                                        },
                                    ));
                                blocks.push((current_index, current_block));
                                // println!("Created short-circuit evaluation block ffor right OR expression with index {}", current_index);

                                // Plan right expression block
                                self.plan_short_circuit_blocks(
                                    right,
                                    right_expr_index,
                                    true_index,
                                    false_index,
                                    blocks,
                                )?;
                            }
                        }
                    }
                    _ => {
                        // Regular binary operation - evaluate and jump based on result
                        // let temp_var = CfgIrVariable {
                        //     name: format!("t{}", self.next_temp_id),
                        //     var_type: resolved_type.clone(),
                        // };
                        let temp_var = CfgIrVariable {
                            origin: CfgIrVarOrigin::Temp,
                            id: self.next_temp_id,
                            var_type: resolved_type.clone(),
                        };
                        self.next_temp_id += 1;
                        // println!("HERE I AM! Allocating temp variable for binary op return with index {}", self.next_temp_id);
                        current_block
                            .instructions
                            .push(CfgIrInstruction::AllocVariable(CfgIrAllocVariable {
                                variable: temp_var.clone(),
                                var_type: resolved_type.clone(),
                            }));
                        current_block.instructions.extend(
                            self.compute_instructions_for_expression(
                                boolean_expression,
                                temp_var.clone(),
                            )?,
                        );

                        current_block
                            .instructions
                            .push(CfgIrInstruction::JumpConditional(CfgIrJumpConditional {
                                variable: temp_var,
                                true_target: true_index,
                                false_target: false_index,
                            }));

                        current_block.next_true_block_index = true_index;
                        current_block.next_false_block_index = Some(false_index);
                        blocks.push((current_index, current_block));
                        // println!("Created short-circuit evaluation block for regular binary operation with index {}", current_index);
                    }
                }
            }
            _ => {
                // Non-binary expression - evaluate and jump based on result
                // Extract the resolved type from the expression
                let resolved_type = match boolean_expression {
                    IrExpression::BinaryOp { resolved_type, .. } => resolved_type.clone(),
                    IrExpression::Literal(lit) => lit.resolved_type.clone(),
                    IrExpression::Location(loc) => match loc {
                        IrLocation::Variable { descriptor, .. } => descriptor.var_type.clone(),
                        IrLocation::Array { descriptor, .. } => descriptor.var_type.clone(),
                    },
                    IrExpression::MethodCall(call) => match call.resolved_type {
                        IrReturnType::Int => IrVarType::Int,
                        IrReturnType::Long => IrVarType::Long,
                        IrReturnType::Bool => IrVarType::Bool,
                        IrReturnType::Void => IrVarType::None,
                    },
                    IrExpression::Length { .. } => IrVarType::Int,
                    IrExpression::Cast { to_type, .. } => to_type.clone(),
                };

                // let temp_var = CfgIrVariable {
                //     name: format!("t{}", self.next_temp_id),
                //     var_type: resolved_type.clone(),
                // };
                let temp_var = CfgIrVariable {
                    origin: CfgIrVarOrigin::Temp,
                    id: self.next_temp_id,
                    var_type: resolved_type.clone(),
                };
                self.next_temp_id += 1;
                // println!("HERE I AM! Allocating temp variable for short-circuit evaluation with index {}", self.next_temp_id);
                current_block
                    .instructions
                    .push(CfgIrInstruction::AllocVariable(CfgIrAllocVariable {
                        variable: temp_var.clone(),
                        var_type: resolved_type.clone(),
                    }));

                current_block.instructions.extend(
                    self.compute_instructions_for_expression(boolean_expression, temp_var.clone())?,
                );

                current_block
                    .instructions
                    .push(CfgIrInstruction::JumpConditional(CfgIrJumpConditional {
                        variable: temp_var,
                        true_target: true_index,
                        false_target: false_index,
                    }));

                current_block.next_true_block_index = true_index;
                current_block.next_false_block_index = Some(false_index);
                blocks.push((current_index, current_block));
                // println!(
                //     "Created short-circuit evaluation block with index {}",
                //     current_index
                // );
            }
        }

        Ok(())
    }
}
