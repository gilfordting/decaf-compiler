#!/bin/bash

# Colors for output
GREEN='\033[0;32m'
RED='\033[0;31m'
NC='\033[0m' # No Color

# Build the project
cargo build

# Check if build was successful
if [ $? -ne 0 ]; then
    echo -e "${RED}Build failed. Exiting.${NC}"
    exit 1
fi

# Directory containing test files
TEST_DIR="tests"
LEGAL_DIR="$TEST_DIR/legal"
ILLEGAL_DIR="$TEST_DIR/illegal"

# Count total and failed tests
TOTAL=0
FAILED=0
PASSED=0

# Process legal test files (should pass)
echo "Testing legal programs..."
for test_file in "$LEGAL_DIR"/*.dcf; do
    if [ -f "$test_file" ]; then
        TOTAL=$((TOTAL + 1))
        base_name=$(basename "$test_file" .dcf)
        
        # Run the test with the inter flag
        ./target/debug/decaf --inter "$test_file" > "output.txt" 2>&1
        
        # This test should pass
        if [ $? -eq 0 ]; then
            echo -e "${GREEN}PASS${NC}: $base_name"
            PASSED=$((PASSED + 1))
        else
            echo -e "${RED}FAIL${NC}: $base_name"
            FAILED=$((FAILED + 1))
            echo "Output:"
            cat "output.txt"
        fi
    fi
done

# Process illegal test files (should fail)
echo -e "\nTesting illegal programs..."
for test_file in "$ILLEGAL_DIR"/*.dcf; do
    if [ -f "$test_file" ]; then
        TOTAL=$((TOTAL + 1))
        base_name=$(basename "$test_file" .dcf)
        
        # Run the test with the inter flag
        ./target/debug/decaf --inter "$test_file" > "output.txt" 2>&1
        
        # This test should fail
        if [ $? -ne 0 ]; then
            echo -e "${GREEN}PASS${NC}: $base_name (expected failure)"
            PASSED=$((PASSED + 1))
        else
            echo -e "${RED}FAIL${NC}: $base_name (unexpected success)"
            FAILED=$((FAILED + 1))
        fi
    fi
done

# Clean up
rm -f "output.txt"

# Print summary
echo -e "\n-----------------------------"
echo "Total tests: $TOTAL"
echo -e "${GREEN}Passed: $PASSED${NC}"
echo -e "${RED}Failed: $FAILED${NC}"

# Exit with failure if any tests failed
if [ $FAILED -gt 0 ]; then
    exit 1
fi

exit 0 