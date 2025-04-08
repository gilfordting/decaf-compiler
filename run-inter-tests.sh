#!/bin/bash

# Colors for output
GREEN='\033[0;32m'
RED='\033[0;31m'
NC='\033[0m' # No Color

# Directory containing test files
TEST_DIR="tests/inputs/ir"
LEGAL_DIR="$TEST_DIR/legal"
ILLEGAL_DIR="$TEST_DIR/illegal"

# Output directories
OUTPUT_DIR="tests/inputs/ir/output"
LEGAL_OUTPUT_DIR="$OUTPUT_DIR/legal"
ILLEGAL_OUTPUT_DIR="$OUTPUT_DIR/illegal"

# Create output directories if they don't exist
mkdir -p "$LEGAL_OUTPUT_DIR"
mkdir -p "$ILLEGAL_OUTPUT_DIR"

# Debug information
echo "Looking for tests in:"
echo "Legal tests: $LEGAL_DIR"
echo "Illegal tests: $ILLEGAL_DIR"

# Check if directories exist
if [ ! -d "$LEGAL_DIR" ]; then
    echo -e "${RED}Legal tests directory not found: $LEGAL_DIR${NC}"
fi

if [ ! -d "$ILLEGAL_DIR" ]; then
    echo -e "${RED}Illegal tests directory not found: $ILLEGAL_DIR${NC}"
fi

# List files in directories
echo "Legal test files:"
# ls -la "$LEGAL_DIR" 2>/dev/null || echo "No files found or directory doesn't exist"

echo "Illegal test files:"
# ls -la "$ILLEGAL_DIR" 2>/dev/null || echo "No files found or directory doesn't exist"

# Count total and failed tests
TOTAL=0
FAILED=0
PASSED=0
FAILED_TESTS=()

# Build the compiler once
echo -e "${BLUE}Building compiler...${NC}"
cargo build
if [ $? -ne 0 ]; then
    echo -e "${RED}Error:${NC} Failed to build compiler"
    exit 1
fi

# Function to run test and filter out warnings
run_test() {
    local test_file=$1
    local output_dir=$2
    local base_name=$(basename "$test_file" .dcf)
    local output_file="$output_dir/$base_name.out"
    target/debug/team13_compiler -t inter "$test_file" -o "$output_file" > /dev/null 2> /dev/null
    return $?
}

# Process legal test files (should pass)
echo -e "\nTesting legal programs..."
for test_file in "$LEGAL_DIR"/*.dcf; do
    if [ -f "$test_file" ]; then
        TOTAL=$((TOTAL + 1))
        base_name=$(basename "$test_file" .dcf)
        
        echo "Running test: $base_name"
        # Run the test with warnings suppressed
        run_test "$test_file" "$LEGAL_OUTPUT_DIR"
        
        # This test should pass
        if [ $? -eq 0 ]; then
            echo -e "${GREEN}PASS${NC}: $base_name"
            PASSED=$((PASSED + 1))
        else
            echo -e "${RED}FAIL${NC}: $base_name"
            FAILED=$((FAILED + 1))
            FAILED_TESTS+=("$base_name (legal)")
        fi
    fi
done

# Process illegal test files (should fail)
echo -e "\nTesting illegal programs..."
for test_file in "$ILLEGAL_DIR"/*.dcf; do
    if [ -f "$test_file" ]; then
        TOTAL=$((TOTAL + 1))
        base_name=$(basename "$test_file" .dcf)
        
        echo "Running test: $base_name"
        # Run the test with warnings suppressed
        run_test "$test_file" "$ILLEGAL_OUTPUT_DIR"
        
        # This test should fail
        if [ $? -ne 0 ]; then
            echo -e "${GREEN}PASS${NC}: $base_name (expected failure)"
            PASSED=$((PASSED + 1))
        else
            echo -e "${RED}FAIL${NC}: $base_name (unexpected success)"
            FAILED=$((FAILED + 1))
            FAILED_TESTS+=("$base_name (illegal)")
        fi
    fi
done

# Print summary
echo -e "\n-----------------------------"
echo "Total tests: $TOTAL"
echo -e "${GREEN}Passed: $PASSED${NC}"
echo -e "${RED}Failed: $FAILED${NC}"

# Print failed tests if any
if [ $FAILED -gt 0 ]; then
    echo -e "\nFailed tests:"
    for test in "${FAILED_TESTS[@]}"; do
        echo -e "${RED}$test${NC}"
    done
fi

# Exit with failure if any tests failed
if [ $FAILED -gt 0 ]; then
    exit 1
fi

exit 0 