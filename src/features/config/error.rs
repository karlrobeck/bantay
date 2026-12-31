//! Located configuration errors.

use std::fmt;
use std::path::{Path, PathBuf};

use crate::features::config::model::SourcePosition;

/// A configuration validation or loading failure, optionally located in `bantay.toml`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConfigError {
    pub(crate) path: Option<PathBuf>,
    pub(crate) position: Option<SourcePosition>,
    pub(crate) message: String,
}

impl ConfigError {
    pub(crate) fn at(path: &Path, position: SourcePosition, message: impl Into<String>) -> Self {
        Self {
            path: Some(path.to_path_buf()),
            position: Some(position),
            message: message.into(),
        }
    }

    pub(crate) fn in_file(path: &Path, message: impl Into<String>) -> Self {
        Self {
            path: Some(path.to_path_buf()),
            position: None,
            message: message.into(),
        }
    }

    pub(crate) fn global(message: impl Into<String>) -> Self {
        Self {
            path: None,
            position: None,
            message: message.into(),
        }
    }

    /// Returns the configuration file path when one is involved.
    pub fn path(&self) -> Option<&Path> {
        self.path.as_deref()
    }

    /// Returns the 1-based line of the error, when available.
    pub fn line(&self) -> Option<usize> {
        self.position.map(SourcePosition::line)
    }

    /// Returns the 1-based column of the error, when available.
    pub fn column(&self) -> Option<usize> {
        self.position.map(SourcePosition::column)
    }

    /// Returns the error message without location or `error:` prefix.
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for ConfigError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if let Some(path) = &self.path {
            write!(f, "{}", path.display())?;
            if let Some(position) = self.position {
                write!(f, ":{}:{}", position.line(), position.column())?;
            }
            write!(f, ": error: {}", self.message)
        } else {
            write!(f, "error: {}", self.message)
        }
    }
}

impl std::error::Error for ConfigError {}
