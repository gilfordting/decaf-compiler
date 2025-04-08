#!/bin/bash

# Color codes
BLUE='\033[0;34m'
RED='\033[0;31m'
NC='\033[0m' # No Color

# Test files
TEST_DIR="tests/codegen/public"
INPUT_DIR="$TEST_DIR/input"
ASSEMBLY_DIR="$TEST_DIR/actual/asm"

# Create necessary directories if they don't exist
mkdir -p "$ASSEMBLY_DIR"

# Build the compiler once
echo -e "${BLUE}Building compiler...${NC}"
cargo build
if [ $? -ne 0 ]; then
    echo -e "${RED}Error:${NC} Failed to build compiler"
    exit 1
fi

# Function to generate assembly for a single file
generate_assembly() {
    local SOURCE_FILE=$1
    local FILENAME=$(basename "$SOURCE_FILE" .dcf)
    local ASM_FILE="$ASSEMBLY_DIR/${FILENAME}.S"

    echo -e "\n${BLUE}Generating assembly for${NC} $SOURCE_FILE..."

    # Generate assembly
    target/debug/team13_compiler -t assembly "$SOURCE_FILE" -o "$ASM_FILE"

    # Check if assembly generation was successful
    if [ $? -ne 0 ]; then
        echo -e "${RED}Error:${NC} Failed to generate assembly for $SOURCE_FILE"
        return 1
    fi

    echo -e "${BLUE}Successfully generated${NC} $ASM_FILE"
    return 0
}

# Check if a specific file was provided
if [ $# -eq 1 ]; then
    generate_assembly "$1"
else
    # Loop over all .dcf files in the input directory
    for SOURCE_FILE in "$INPUT_DIR"/*.dcf; do
        if [ -f "$SOURCE_FILE" ]; then
            generate_assembly "$SOURCE_FILE"
        fi
    done
fi 