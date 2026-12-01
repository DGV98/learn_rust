# Chapter 1

## Installation

``` bash
curl --proto '=https' --tlsv1.2 https://sh.rustup.rs -sSf | sh
rustc --version
```

## Updating

``` bash
rustup update
```

## Docs

This command will open a browser locally and serve the documentation
``` bash
rustup doc
```

## Compilation and Cargo

You can compile new programs using `rustc <program>`. You would typically use 
this to compile simple programs, this should not be used for projects. For 
projects it is easier to use cargo. Cargo is Rust's build system and package manager.
It makes adding dependencies much easier.

``` bash
cargo new <project_name>
```
This command can be used to create a new rust project, set up with a git repo and 
cargo.toml. cargo.toml is used to list dependencies. `[package]` is a section 
heading that indicates that the following statements are configuring a package.
`[dependencies]` is used for you to list any of the projects dependencies. Packages of
code are referred to as ***crates***. To build a cargo project, run `cargo build`.

When running `cargo build`, it creates an executable file in **./target/debug/{project_name}**.
The default build is the debug build. Cargo build also creates the *cargo.lock* file which is 
the file that keeps track of the exact versions of deps in your project. Instead of building
and then running the project, you can just run `cargo run` within the project directory. 

Cargo also provides `cargo check`, which quickly checks your code to make sure it compiles,
but does not produce an executable.

### Summary
- `cargo new`: Create a new project
- `cargo build`: Compiles and creates executable file, builds the project.
- `cargo run`: Compiles code, creates executable, and runs the executable
- `cargo check`: Quickly checks code to make sure it compiles, but does not produce an executable
- `cargo build --release`: Builds project with optimizations with executable under ./target/release