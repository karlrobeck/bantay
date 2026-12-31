use std::fmt;
use std::path::{Path, PathBuf};

use crate::features::cli::render;
use crate::features::parser::ParseError;
use crate::features::parser::{parse_rule_file, parse_test_file};
use crate::shared::diagnostic::format_source_error;

/// A failure while running the `ast` subcommand.
#[derive(Debug)]
pub enum CliError {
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

#[derive(Debug)]
pub(super) enum FileError {
    Unsupported,
    Parse(ParseError),
}

/// Parses and renders `source` in rule or test mode based on `file_name`.
pub(super) fn render_source(file_name: &str, source: &str) -> Result<String, FileError> {
    if file_name.ends_with(".test.bantay") {
        parse_test_file(source)
            .map(|file| render::render_test_file(&file))
            .map_err(FileError::Parse)
    } else if file_name.ends_with(".bantay") {
        parse_rule_file(source)
            .map(|file| render::render_rule_file(&file))
            .map_err(FileError::Parse)
    } else {
        Err(FileError::Unsupported)
    }
}

/// Reads `path`, parses it in rule or test mode based on its suffix, and renders its AST.
pub fn execute(path: &Path) -> Result<String, CliError> {
    let source = std::fs::read_to_string(path).map_err(|error| CliError::Read {
        path: path.to_path_buf(),
        message: error.to_string(),
    })?;
    let file_name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or_default();
    match render_source(file_name, &source) {
        Ok(rendered) => Ok(rendered),
        Err(FileError::Unsupported) => Err(CliError::UnsupportedFile {
            path: path.to_path_buf(),
        }),
        Err(FileError::Parse(error)) => Err(CliError::Source {
            path: path.to_path_buf(),
            error,
        }),
    }
}
