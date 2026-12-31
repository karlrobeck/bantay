//! Command-line interface for `bantay`.

use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

pub mod ast;
pub mod render;

#[cfg(test)]
mod tests;

/// An all-in-one rule enforcer and linter for your codebase, powered by a custom file extension and DSL.
#[derive(Debug, Parser)]
#[command(name = "bantay", version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Parse a .bantay rule file or *.test.bantay test file and print its AST.
    Ast {
        /// Path to the .bantay or .test.bantay file.
        path: PathBuf,
    },
}

/// Parses command-line arguments and runs the selected subcommand.
pub fn run() -> ExitCode {
    let cli = Cli::parse();
    match cli.command {
        Command::Ast { path } => match ast::execute(&path) {
            Ok(rendered) => {
                print!("{rendered}");
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("{error}");
                ExitCode::from(1)
            }
        },
    }
}
