#!/bin/bash

# Color codes
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Test files
TEST_DIR="tests/codegen/public"
ASSEMBLY_DIR="$TEST_DIR/actual/asm"
EXPECTED_OUTPUT_DIR="$TEST_DIR/output"
ACTUAL_OUTPUT_DIR="$TEST_DIR/actual/output"

# Create necessary directories if they don't exist
mkdir -p "$ACTUAL_OUTPUT_DIR"

# Initialize counters
TOTAL=0
PASSED=0
FAILED=0
FAILED_TESTS=()  # Array to store names of failed tests

# Function to run a single test
run_test() {
    local ASM_FILE=$1
    local FILENAME=$(basename "$ASM_FILE" .S)
    local EXECUTABLE="$ASSEMBLY_DIR/${FILENAME}"
    local EXPECTED_OUTPUT="$EXPECTED_OUTPUT_DIR/${FILENAME}.dcf.out"
    local ACTUAL_OUTPUT="$ACTUAL_OUTPUT_DIR/${FILENAME}.dcf.out"

    echo -e "\n${BLUE}Testing${NC} $ASM_FILE..."

    # Compile assembly to executable
    echo -e "${BLUE}Compiling assembly...${NC}"
    gcc -O0 -no-pie "$ASM_FILE" -o "$EXECUTABLE"

    # Check if compilation was successful
    if [ $? -ne 0 ]; then
        echo -e "${RED}Error:${NC} Failed to compile assembly"
        FAILED_TESTS+=("$FILENAME (compilation failed)")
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
        FAILED_TESTS+=("$FILENAME")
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
    # Loop over all .S files in the assembly directory
    for ASM_FILE in "$ASSEMBLY_DIR"/*.S; do
        if [ -f "$ASM_FILE" ]; then
            if run_test "$ASM_FILE"; then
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

# Print failed test names if any
if [ ${#FAILED_TESTS[@]} -gt 0 ]; then
    echo -e "\n${RED}Failed Tests:${NC}"
    for test in "${FAILED_TESTS[@]}"; do
        echo -e "${RED}✗${NC} $test"
    done
fi

# Exit with failure if any tests failed
[ $FAILED -eq 0 ] 