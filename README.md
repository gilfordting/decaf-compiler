# 6.110 Compiler Project

To run the compiler on specified input files, run `cargo run -- -t <phase> <source file> -o <output file>`.

All unit tests have been integrated into Cargo using `cargo test`. To run all tests for non-assembly phases, simply use `cargo test`. In order to run tests for codegen phases, however, you must be on a Linux machine with GCC (we are using Athena).