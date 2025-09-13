#!/usr/bin/env bash
# plex-init.sh - Fills Plex project structure with starter content

set -e

echo "Initializing Plex project with starter code..."

# --- Root files ---
cat <<EOF > Cargo.toml
[workspace]
members = [
    "crates/plex-cli",
    "crates/plex-compiler",
    "crates/plex-lexer",
    "crates/plex-parser",
    "crates/plex-ast",
    "crates/plex-semantic",
    "crates/plex-codegen",
    "crates/plex-runtime",
    "crates/plex-std",
    "crates/plex-contract"
]
resolver = "2"

[workspace.package]
edition = "2021"

[workspace.dependencies]
clap = { version = "4", features = ["derive"] }
anyhow = "1"
thiserror = "1"
EOF

cat <<EOF > .gitignore
/target
**/*.rs.bk
Cargo.lock
.DS_Store
*.swp
EOF

cat <<EOF > README.md
# Plex Programming Language

Plex is an experimental programming language written in Rust.

## Build
\`\`\`bash
cargo build --workspace
\`\`\`
EOF

cat <<EOF > build.rs
fn main() {
    println!("cargo:rerun-if-changed=build.rs");
}
EOF

echo "Root files filled."

# --- plex-cli ---
cat <<EOF > crates/plex-cli/Cargo.toml
[package]
name = "plex-cli"
version = "0.1.0"
edition = "2021"

[dependencies]
clap = { workspace = true }
anyhow = { workspace = true }
EOF

cat <<EOF > crates/plex-cli/src/main.rs
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "plex")]
#[command(about = "The Plex Programming Language CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    Run { file: String },
    Check { file: String },
    Repl,
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Run { file } => println!("Running {file}"),
        Commands::Check { file } => println!("Checking {file}"),
        Commands::Repl => println!("Starting REPL..."),
    }
    Ok(())
}
EOF

echo "plex-cli filled."

# --- Template for library crates ---
fill_lib_crate () {
crate=$1
cat <<EOF > crates/$crate/Cargo.toml
[package]
name = "$crate"
version = "0.1.0"
edition = "2021"

[dependencies]
anyhow = { workspace = true }
thiserror = { workspace = true }
EOF

cat <<EOF > crates/$crate/src/lib.rs
//! $crate - module of the Plex language

pub fn hello() -> &'static str {
    "Hello from $crate!"
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_hello() {
        assert_eq!(hello(), "Hello from $crate!");
    }
}
EOF
}

for c in plex-compiler plex-lexer plex-parser plex-ast plex-semantic plex-codegen plex-runtime plex-std plex-contract
do
    fill_lib_crate $c
done

echo "Library crates filled."

# --- Tests ---
cat <<EOF > tests/integration/compile_tests.rs
#[test]
fn compile_hello_world() {
    assert_eq!(2 + 2, 4);
}
EOF

# --- Examples ---
echo 'print("Hello, World!")' > examples/hello_world.plex
echo 'fn fib(n) { if n < 2 { n } else { fib(n-1)+fib(n-2) } } print(fib(10))' > examples/fibonacci.plex

# --- Docs ---
cat <<EOF > docs/book/src/SUMMARY.md
# Summary

- [Introduction](introduction.md)
- [Getting Started](getting_started.md)
- [Language Guide](language_guide/README.md)
- [Standard Library](standard_library/README.md)
- [Contracts](contracts/README.md)
EOF

cat <<EOF > docs/book/src/introduction.md
# Introduction

Welcome to the **Plex Programming Language**!
EOF

cat <<EOF > docs/book/src/getting_started.md
# Getting Started

Build Plex with:

\`\`\`bash
cargo build --workspace
\`\`\`
EOF

echo "Docs and examples filled."

echo "✅ Plex project initialized successfully!"
