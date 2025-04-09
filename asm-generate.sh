#!/bin/bash

# Color codes
BLUE='\033[0;34m'
RED='\033[0;31m'
NC='\033[0m' # No Color

# Test directories
PUBLIC_DIR="tests/codegen/public"
CUSTOM_DIR="tests/codegen/custom"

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
    local TEST_DIR=$(dirname $(dirname "$SOURCE_FILE"))
    local FILENAME=$(basename "$SOURCE_FILE" .dcf)
    local ASM_DIR="$TEST_DIR/actual/asm"
    local ASM_FILE="$ASM_DIR/${FILENAME}.S"
    local STDERR_DIR="$TEST_DIR/actual/stderr"
    local STDERR_FILE="$STDERR_DIR/${FILENAME}.txt"

    # Create assembly directory if it doesn't exist
    mkdir -p "$ASM_DIR"
    # Create stderr directory if it doesn't exist
    mkdir -p "$STDERR_DIR"

    echo -e "\n${BLUE}Generating assembly for${NC} $SOURCE_FILE..."

    # Generate assembly, capturing stderr
    STDERR_OUTPUT=$(target/debug/team13_compiler -t assembly "$SOURCE_FILE" -o "$ASM_FILE" 2>&1 >/dev/null)
    RETURN_CODE=$?

    # Only write stderr file if there was output
    if [ ! -z "$STDERR_OUTPUT" ]; then
        echo "$STDERR_OUTPUT" > "$STDERR_FILE"
        echo -e "${RED}Error:${NC} Compilation failed for $SOURCE_FILE"
        # Remove the ASM file if it was created
        rm -f "$ASM_FILE"
        return 1
    fi

    # Check if assembly generation was successful
    if [ $RETURN_CODE -ne 0 ]; then
        echo -e "${RED}Error:${NC} Failed to generate assembly for $SOURCE_FILE"
        return 1
    fi

    echo -e "${BLUE}Successfully generated${NC} $ASM_FILE"
    return 0
}

# Function to process all files in a directory
process_directory() {
    local DIR=$1
    local INPUT_DIR="$DIR/input"
    
    # Skip if input directory doesn't exist
    if [ ! -d "$INPUT_DIR" ]; then
        return 0
    fi

    for SOURCE_FILE in "$INPUT_DIR"/*.dcf; do
        if [ -f "$SOURCE_FILE" ]; then
            generate_assembly "$SOURCE_FILE"
        fi
    done
}

# Check if a specific file was provided
if [ $# -eq 1 ]; then
    generate_assembly "$1"
else
    # Process both public and custom test directories
    process_directory "$PUBLIC_DIR"
    process_directory "$CUSTOM_DIR"
fi