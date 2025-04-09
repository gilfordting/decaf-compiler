#!/bin/bash

# Colors for output
GREEN='\033[0;32m'
RED='\033[0;31m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Directory containing test files
TEST_DIRS=("tests/semantics/custom/input" "tests/semantics/public/input" "tests/semantics/private/input")
LEGAL_DIRS=()
ILLEGAL_DIRS=()

# Output directories
OUTPUT_DIRS=("tests/semantics/custom/actual" "tests/semantics/public/actual" "tests/semantics/private/actual")
LEGAL_OUTPUT_DIRS=()
ILLEGAL_OUTPUT_DIRS=()

# Set up directories
for i in "${!TEST_DIRS[@]}"; do
    LEGAL_DIRS+=("${TEST_DIRS[$i]}/legal")
    ILLEGAL_DIRS+=("${TEST_DIRS[$i]}/illegal")
    LEGAL_OUTPUT_DIRS+=("${OUTPUT_DIRS[$i]}/legal")
    ILLEGAL_OUTPUT_DIRS+=("${OUTPUT_DIRS[$i]}/illegal")
done

# Debug information
echo "Looking for tests in:"
for dir in "${LEGAL_DIRS[@]}"; do
    echo "Legal tests: $dir"
done
for dir in "${ILLEGAL_DIRS[@]}"; do
    echo "Illegal tests: $dir"
done

# Check if directories exist and create output directories if needed
for dir in "${LEGAL_DIRS[@]}"; do
    if [ ! -d "$dir" ]; then
        echo -e "${RED}Legal tests directory not found: $dir${NC}"
    fi
done

for dir in "${ILLEGAL_DIRS[@]}"; do
    if [ ! -d "$dir" ]; then
        echo -e "${RED}Illegal tests directory not found: $dir${NC}"
    fi
done

for dir in "${LEGAL_OUTPUT_DIRS[@]}"; do
    mkdir -p "$dir"
done

for dir in "${ILLEGAL_OUTPUT_DIRS[@]}"; do
    mkdir -p "$dir"
done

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
    target/debug/team13_compiler -t inter "$test_file" -o "$output_file" 2>&1
    return $?
}

# Process legal test files (should pass)
echo -e "\nTesting legal programs..."
for i in "${!LEGAL_DIRS[@]}"; do
    legal_dir="${LEGAL_DIRS[$i]}"
    for test_file in "$legal_dir"/*.dcf; do
        if [ -f "$test_file" ]; then
            TOTAL=$((TOTAL + 1))
            base_name=$(basename "$test_file" .dcf)
            test_type=$(echo "$legal_dir" | cut -d'/' -f3)
            output_dir="${OUTPUT_DIRS[$i]}/legal"
            
            echo "Running test: $test_type/$base_name"
            # Run the test with warnings suppressed
            run_test "$test_file" "$output_dir"
            
            # This test should pass
            if [ $? -eq 0 ]; then
                echo -e "${GREEN}PASS${NC}: $test_type/$base_name"
                PASSED=$((PASSED + 1))
            else
                echo -e "${RED}FAIL${NC}: $test_type/$base_name"
                FAILED=$((FAILED + 1))
                FAILED_TESTS+=("$test_type/$base_name (legal)")
            fi
        fi
    done
done

# Process illegal test files (should fail)
echo -e "\nTesting illegal programs..."
for i in "${!ILLEGAL_DIRS[@]}"; do
    illegal_dir="${ILLEGAL_DIRS[$i]}"
    for test_file in "$illegal_dir"/*.dcf; do
        if [ -f "$test_file" ]; then
            TOTAL=$((TOTAL + 1))
            base_name=$(basename "$test_file" .dcf)
            test_type=$(echo "$illegal_dir" | cut -d'/' -f3)
            output_dir="${OUTPUT_DIRS[$i]}/illegal"
            
            echo "Running test: $test_type/$base_name"
            # Run the test with warnings suppressed
            run_test "$test_file" "$output_dir"
            
            # This test should fail
            if [ $? -ne 0 ]; then
                echo -e "${GREEN}PASS${NC}: $test_type/$base_name (expected failure)"
                PASSED=$((PASSED + 1))
            else
                echo -e "${RED}FAIL${NC}: $test_type/$base_name (unexpected success)"
                FAILED=$((FAILED + 1))
                FAILED_TESTS+=("$test_type/$base_name (illegal)")
            fi
        fi
    done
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