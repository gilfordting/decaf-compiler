# Scanner

# Parser

-   [x] Change binary ops from left-associative to right-associative
-   [] Add back InvalidBinaryOp error

# AST

-   [x] Remove hack for left-associativity

# IR, semantic checker

-   [] general refactoring
-   [] break down invalid tests into finer granularity
-   [] Move around files and reorganize
-   [] types should be int long bool int[] long[] bool[]
-   [] types-11: c \*= x; // int[] and long gives "Cannot access non-array variable 'c' with index"
-   [] types-13: n %= b; // bool[] and int gives "Cannot access non-array variable 'n' with index" (similar for 16)
-   [] types-14: c++; // location is int[] gives Invalid operation '++' for type 'int', should be int[]
-   [] types-20: b = a[a]; // cannot use int[] as index gives Method 'main' parameter 'a' cannot be an array
-   [] types-31: errors here should be int[], long[] etc
-   [] numeric negation is 0 - expr
-   [] logical negation is expr == false

# CFG

# Testing infra

-   [] Tests for codegen
-   [] Bring in public tests for previous stages
-   [] Integration with `cargo test`
