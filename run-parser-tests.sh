#!/bin/bash

# Create outputs directory if it doesn't exist
rm -r ./outputs
mkdir -p ./outputs
mkdir -p ./outputs/legal
mkdir -p ./outputs/illegal

for input_file in ../public-tests/phase1-parser/public/illegal/*.dcf; do
    # Get the base filename without path and extension
    filename=$(basename "$input_file" .dcf)
    
    # Create output path
    output_file="./outputs/illegal/${filename}.out"
    
    # Run the command with -o flag
    echo "Processing $filename..."
    cargo run -- "$input_file" --target parse -o "$output_file"
done

# Process each .dcf file in the input directory
for input_file in ../public-tests/phase1-parser/public/legal/*.dcf; do
    # Get the base filename without path and extension
    filename=$(basename "$input_file" .dcf)
    
    # Create output path
    output_file="./outputs/legal/${filename}.out"
    
    # Run the command with -o flag
    echo "Processing $filename..."
    cargo run -- "$input_file" --target parse -o "$output_file"
done

echo "Done!"