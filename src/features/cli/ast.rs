//! Implementation of the `bantay ast` subcommand.

use std::fmt;
use std::path::{Path, PathBuf};

use crate::features::cli::render;
use crate::features::parser::ParseError;
use crate::features::parser::{parse_rule_file, parse_test_file};
use crate::shared::span::Span;

#[derive(Clone, Copy, Debug)]
enum FileMode {
    Rule,
    Test,
}

/// A failure while running the `ast` subcommand.
#[derive(Debug)]
pub(super) enum CliError {
    Read { path: PathBuf, message: String },
    UnsupportedFile { path: PathBuf },
    Source { path: PathBuf, error: ParseError },
}

impl fmt::Display for CliError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read { path, message } => {
                write!(f, "{}: error: {message}", path.display())
            }
            Self::UnsupportedFile { path } => write!(
                f,
                "{}: error: expected a .bantay rule file or a .test.bantay test file",
                path.display()
            ),
            Self::Source { path, error } => {
                let display_path = path.display().to_string();
                f.write_str(&format_source_error(
                    &display_path,
                    error.span(),
                    &error.to_string(),
                ))
            }
        }
    }
}

fn format_source_error(path: &str, span: Span, message: &str) -> String {
    format!("{path}:{}:{}: error: {message}", span.line(), span.column())
}

fn mode_for_path(path: &Path) -> Option<FileMode> {
    let name = path.file_name()?.to_string_lossy();
    if name.ends_with(".test.bantay") {
        Some(FileMode::Test)
    } else if name.ends_with(".bantay") {
        Some(FileMode::Rule)
    } else {
        None
    }
}

#[cfg(test)]
fn mode_for_file_name(file_name: &str) -> Option<FileMode> {
    if file_name.ends_with(".test.bantay") {
        Some(FileMode::Test)
    } else if file_name.ends_with(".bantay") {
        Some(FileMode::Rule)
    } else {
        None
    }
}

fn render_with_mode(mode: FileMode, source: &str) -> Result<String, ParseError> {
    match mode {
        FileMode::Rule => parse_rule_file(source).map(|file| render::render_rule_file(&file)),
        FileMode::Test => parse_test_file(source).map(|file| render::render_test_file(&file)),
    }
}

#[cfg(test)]
#[derive(Debug)]
pub(super) enum FileError {
    Unsupported,
    Parse(ParseError),
}

/// Chooses the grammar from `file_name` and renders `source`.
#[cfg(test)]
pub(super) fn render_source(file_name: &str, source: &str) -> Result<String, FileError> {
    let Some(mode) = mode_for_file_name(file_name) else {
        return Err(FileError::Unsupported);
    };
    render_with_mode(mode, source).map_err(FileError::Parse)
}

/// Reads `path`, parses it in rule or test mode based on its suffix, and renders its AST.
pub(super) fn execute(path: &Path) -> Result<String, CliError> {
    let Some(mode) = mode_for_path(path) else {
        return Err(CliError::UnsupportedFile {
            path: path.to_path_buf(),
        });
    };
    let source = std::fs::read_to_string(path).map_err(|error| CliError::Read {
        path: path.to_path_buf(),
        message: error.to_string(),
    })?;
    render_with_mode(mode, &source).map_err(|error| CliError::Source {
        path: path.to_path_buf(),
        error,
    })
}
