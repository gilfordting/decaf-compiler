# 6.110 Compiler Project

To run the compiler on specified input files, run `cargo run -- -t <phase> <source file> -o <output file>`.

All unit tests have been integrated into Cargo using `cargo test`. To run all tests for non-assembly phases, simply use `cargo test`. In order to run tests for codegen phases, however, you must be on a Linux machine with GCC (we are using Athena).
If you're using athena, you may want to remove the local copy of rust-docs; it's quite large and you may run up against the disk quota limit. Running `rustup component remove rust-docs` will free up a bunch of space.
