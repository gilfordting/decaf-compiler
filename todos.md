# Parser

-   Add back InvalidBinaryOp error
-   Change binary ops from left-associative to right-associative

# Semantic checker

-   general refactoring
-   integrate handwritten tests into `cargo test`
-   break down invalid tests into finer granularity
-   Move around files and reorganize
-   types should be int long bool int[] long[] bool[]
-   types-11: c \*= x; // int[] and long gives "Cannot access non-array variable 'c' with index"
-   types-13: n %= b; // bool[] and int gives "Cannot access non-array variable 'n' with index" (similar for 16)
-   types-14: c++; // location is int[] gives Invalid operation '++' for type 'int', should be int[]
-   types-20: b = a[a]; // cannot use int[] as index gives Method 'main' parameter 'a' cannot be an array
-   types-31: errors here should be int[], long[] etc
