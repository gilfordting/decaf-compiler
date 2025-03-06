#!/bin/bash

# Create outputs directory if it doesn't exist
rm -r ./outputs
mkdir -p ./outputs

# Process each .dcf file in the input directory
for input_file in ../public-tests/phase1-scanner/public/input/*.dcf; do
    # Get the base filename without path and extension
    filename=$(basename "$input_file" .dcf)
    
    # Create output path
    output_file="./outputs/${filename}.out"
    
    # Run the command with -o flag
    echo "Processing $filename..."
    cargo run -- "$input_file" --target scan -o "$output_file"
done

echo "Done!"