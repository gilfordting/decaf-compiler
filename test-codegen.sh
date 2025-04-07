#!/bin/bash

# Color codes
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Test files
TEST_DIR="tests/inputs/codegen/"
INPUT_DIR="$TEST_DIR/input"
EXPECTED_OUTPUT_DIR="$TEST_DIR/output"

# Intermediates and outputs
ASSEMBLY_DIR="$TEST_DIR/asm"
ACTUAL_OUTPUT_DIR="$TEST_DIR/actual"

# Create necessary directories if they don't exist
mkdir -p tests/inputs/codegen/asm
mkdir -p tests/inputs/codegen/actual

# Initialize counters
TOTAL=0
PASSED=0
FAILED=0

# Function to run a single test
run_test() {
    local SOURCE_FILE=$1
    local FILENAME=$(basename "$SOURCE_FILE" .dcf)
    local ASM_FILE="$ASSEMBLY_DIR/${FILENAME}.S"
    local EXECUTABLE="$ASSEMBLY_DIR/${FILENAME}"
    local EXPECTED_OUTPUT="$EXPECTED_OUTPUT_DIR/${FILENAME}.out"
    local ACTUAL_OUTPUT="$EXPECTED_OUTPUT_DIR/${FILENAME}.out"

    echo -e "\n${BLUE}Testing${NC} $SOURCE_FILE..."

    # Generate assembly
    echo -e "${BLUE}Generating assembly...${NC}"
    cargo run -- -t assembly "$SOURCE_FILE" -o "$ASM_FILE"

    # Check if assembly generation was successful
    if [ $? -ne 0 ]; then
        echo -e "${RED}Error:${NC} Failed to generate assembly"
        return 1
    fi

    # Compile assembly to executable
    echo -e "${BLUE}Compiling assembly...${NC}"
    gcc -O0 -no-pie "$ASM_FILE" -o "$EXECUTABLE"

    # Check if compilation was successful
    if [ $? -ne 0 ]; then
        echo -e "${RED}Error:${NC} Failed to compile assembly"
        return 1
    fi

    # Run the executable and capture output
    echo -e "${BLUE}Running executable...${NC}"
    "$EXECUTABLE" > "$ACTUAL_OUTPUT"

    # Compare outputs
    echo -e "${BLUE}Comparing outputs...${NC}"
    if cmp -s "$EXPECTED_OUTPUT" "$ACTUAL_OUTPUT"; then
        echo -e "${GREEN}✓ Test passed:${NC} Outputs match"
        return 0
    else
        echo -e "${RED}✗ Test failed:${NC} Outputs differ"
        echo -e "\n${YELLOW}Expected output:${NC}"
        cat "$EXPECTED_OUTPUT"
        echo -e "\n${YELLOW}Actual output:${NC}"
        cat "$ACTUAL_OUTPUT"
        return 1
    fi
}

# Check if a specific file was provided
if [ $# -eq 1 ]; then
    if run_test "$1"; then
        PASSED=$((PASSED + 1))
    else
        FAILED=$((FAILED + 1))
    fi
else
    # Loop over all .c files in the input directory
    for SOURCE_FILE in tests/inputs/codegen/input/*.dcf; do
        if [ -f "$SOURCE_FILE" ]; then
            if run_test "$SOURCE_FILE"; then
                PASSED=$((PASSED + 1))
            else
                FAILED=$((FAILED + 1))
            fi
        fi
    done
fi

# Print summary
echo -e "\n${BLUE}Test Summary:${NC}"
echo -e "${GREEN}Passed:${NC} $PASSED"
echo -e "${RED}Failed:${NC} $FAILED"
echo -e "${BLUE}Total:${NC} $((PASSED + FAILED))"

# Exit with failure if any tests failed
[ $FAILED -eq 0 ] 