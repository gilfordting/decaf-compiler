#!/bin/bash

# Create outputs directory if it doesn't exist
rm -r ./outputs
mkdir -p ./outputs

# Build the compiler once
echo -e "${BLUE}Building compiler...${NC}"
cargo build
if [ $? -ne 0 ]; then
    echo -e "${RED}Error:${NC} Failed to build compiler"
    exit 1
fi

# Process each .dcf file in the input directory
for input_file in ../public-tests/phase1-scanner/public/input/*.dcf; do
    # Get the base filename without path and extension
    filename=$(basename "$input_file" .dcf)
    
    # Create output path
    output_file="./outputs/${filename}.out"
    
    # Run the command with -o flag
    echo "Processing $filename..."
    target/debug/team13_compiler -t scan "$input_file" -o "$output_file"
done

echo "Done!"