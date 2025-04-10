# 6.110 Compiler Project

To run the compiler on a specific input file, run `cargo run -- -t <phase> <source file> -o <output file>`!

All unit tests have been integrated into Cargo using `cargo test`. To run all tests for non-assembly phases, simply use `cargo test`. In order to run tests for codegen phases, however, you must be on a Linux machine with GCC (we are using Athena).

If you're using Athena, you should do the following steps:

-   Set your Rust environment variables to point to your user folder; otherwise, it will attempt to install relative to the global root folder and give you permission errors. Specifically, you need to add the following to your `~/.bashrc` (after creating the requisite folders in your root folder):
    -   `export RUSTUP_HOME=$HOME/rust/rustup`
    -   `export CARGO_HOME=$HOME/rust/cargo`
-   Install Rust using this command: `curl https://sh.rustup.rs -sSf | sh`
-   Remove the local copy of rust-docs; it's quite large and you will probably run up against the disk quota limit during compilation if you don't get rid of it. Just run `rustup component remove rust-docs` and it'll free up a bunch of space.
-   You may have to remove other folders in Athena from time to time, depending on what you already have in there. Run `du -sh * .[!.]* 2>/dev/null | sort -hr` to get a list of the folders/files in your workspace, including hidden dotfiles and sorted by size. This command may hang for a bit; that's normal.

`cargo test` generates a bunch of output files, especially for the code generation phases; these are often found in the `actual` folder of a given phase. All files in these folders get `gitignore`d, but they will populate after you run `cargo test`. You can inspect intermediate results, like the x86 assembly before it was turned into an executable, or any messages printed to standard error.
