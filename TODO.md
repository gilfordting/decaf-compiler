# Grammar

-   [ ] prettify grammar

# Scanner

# Parser

-   [x] Change binary ops from left-associative to right-associative
-   [ ] Add back InvalidBinaryOp error

# AST

-   [x] Remove hack for left-associativity
-   [x] Turn NumericalNegate(literal) into literal with negative value
    -   [x] and change the semantic checker to undo any hacking
    -   [x] range check should still pass (fix legal-17)
        -   [x] if there are multiple negations like 2 - - - - -3, it should still work
        -   [x] even if this causes overflow, it's still semantically valid? change ir_builder
            -   note: deleted special case handling and checking of negation overflow

# IR, semantic checker

-   [ ] clean up old files/datatypes that were unused, like Environment
-   [ ] general refactoring
-   [ ] break down invalid tests into finer granularity
-   [ ] Move around files and reorganize
-   [ ] types should be int long bool int[] long[] bool[]
-   [x] types-11: c \*= x; // int[] and long gives "Cannot access non-array variable 'c' with index"
-   [x] types-13: n %= b; // bool[] and int gives "Cannot access non-array variable 'n' with index" (similar for 16)
-   [x] types-14: c++; // location is int[] gives Invalid operation '++' for type 'int', should be int[]
-   [x] types-20: b = a[a]; // cannot use int[] as index gives Method 'main' parameter 'a' cannot be an array
-   [x] types-31: errors here should be int[], long[] etc
-   [x] numeric negation is 0 - expr
-   [ ] logical negation is expr == false

## Testing

-   [x] string of negations should be legal; negation that causes overflow is semantically legal

# CFG

# Codegen

-   [x] runtime errors and non-zero exit codes
-   [ ] how are increments handled?
-   [x] Long immediates are not directly supported; i32 in struct Immediate
-   [ ] where does .globl main go within the program?
-   [ ] might want to separate out `main` from rest of program in datatypes
-   [ ] impl ToX86 for MethodBody
-   [ ] do stuff with caller-saved-registers in impl Assemble for CfgIrMethodCall
-   [ ] don't move stuff if already in the right place; don't do mov %rax, %rax for example
-   [ ] Put two ints in 64 bytes; stop using 64 bytes everywhere (check everywhere QuadWord is used); check factory functions
-   [ ] Condition codes! impl Assemble for CfgIrBinaryOp
-   [ ] Conditional ops use a global counter for labels to give stuff unique names
-   [ ] clean up comments
-   [ ] CfgIrCast is useless rn
-   [ ] do we need BlockLabelMapping at all?
-   [ ] control dropped error; Exit instruction?
-   [ ] caller, callee-saved registers
-   [ ] magic numbers like 8 will mess up the 64-byte change thing later
-   [ ] return statements going to a non-exit block
-   [ ] Optional suffixes?
-   [ ] do we handle out of bounds indexing?
-   [ ] bring back MethodBody?
-   [ ] Saving callee/caller-saved registers will require stack pushes, and we need 16-byte alignment for that

-   [ ] Improve upon:
    -   [ ] saving caller-saved registers
    -   [ ] callee-saved registers as well
    -   [ ] and argument registers
    -   [ ] does liveness info help?
-   [ ] block layout -- no explicit jumps, just fallthrough to next block right below in assembly. either conditional and True or unconditional. DFS?
-   [ ] conditional flags, when encounter an op just check if it matches conditional
-   [ ] int vs long vs bool for register usage; don't do quadword everywhere

## Failing private tests

for all private tests, we have a custom regression capturing the same behavior, which should make it easier to debug

-   [x] x 32 assign order
    -   custom test: assign 6
    -   error here is not evaluating compound assignment statements in the right order; the LHS index expression must be evaluated before the RHS value expression
-   [x] 15 not, 14 shortcircuit, x 30 short circuit methods
    -   custom tests: short circuit 1 and 2
    -   i suspect this is because operators are now left-associative, like previously a+b+c was parsed as a+(b+c), but now it's parsed as (a+b)+c and whatever hack we undid needs to be carried forward to the CFG as well. not entirely sure
-   [x] sp25 14 deeply nested 2
    -   custom test: control flow 6
    -   generate the CFG; there is a cycle, so probably something to do with jump targets
-   [x] x 02 for cond with side effects
    -   custom test: loops 16
    -   in the CFG, the loop condition check needs to be in the same block as all the evaluated subexpressions
-   [x] x 03 unusual increment
    -   custom test: loops 17
    -   like above, the loop variable update needs to be in the same block as all the evaluated subexpressions
-   [x] sp25 11 weird for
    -   i have no idea what is going on here tbh; hopefully it will resolve itself

## Testing

-   [x] Literals
    -   [x] Hex/decimal
    -   [x] Int/long
    -   [x] Lower bound/upper bound
-   [x] Assignments
    -   [x] Regular
    -   [x] Compound
    -   [x] Increment/decrement
-   [x] Operators
    -   [x] Logical
    -   [x] Relational
    -   [x] Numerical
    -   [x] Operator precedence
    -   [x] Operator associativity
-   [x] Arrays
    -   [x] Global vs local
    -   [x] Reads
    -   [x] Writes
    -   [x] Compound reads/writes
-   [ ] Function calls
    -   [x] Method parameters/arguments: <= 6, > 6
    -   [x] number of stack arguments is even vs odd
    -   [x] Return values
    -   [ ] Accessing variables before/after function call (try to break caller/callee saved registers)
-   [x] Stack pointer alignment
    -   [x] Odd number of variables:
        -   [x] Local variable allocations
        -   [x] Local arrays
    -   [x] Stack arguments, > 6
    -   [ ] Caller and callee-saved registers
    -   [x] Different variable types
    -   [x] Nested function calls
-   [ ] Control flow
    -   [x] Loops
        -   [x] For loops
        -   [x] While loops
        -   [x] Breaks and continues, different nesting levels
    -   [ ] If-statements
        -   [ ] Nesting level
    -   [ ] Unreachable breaks and continues
-   [ ] len
-   [x] cast
-   [x] test stuff in error/ (runtime errors, non-zero exit codes)
-   [ ] ignore gitkeep and .DS_Store files
-   [ ] standardize names
-   [ ] combine return, break, and continues

# Dataflow

-   [x] Update gitignore once test folder layout finalized

# Register allocation

-   [ ] better assignment of colors to registers
-   [ ] precoloring?

# Testing infra

-   [-] Tests for codegen
-   [x] Codegen private tests, once they're released
-   [x] Bring in public tests for previous stages
-   [x] Integration with `cargo test`
-   [x] Integrate codegen tests with `cargo test`

# Command-line interface

-   [x] DRY out main.rs
-   [x] `--opt` flag
-   [ ] `--debug` flag

# Repo structure

-   [x] remove rules.txt (after reviewing)
-   [x] docs/ folder
