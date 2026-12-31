//! Path-pattern (`p"..."`) compilation, validation, and matching.
//!
//! A compiled [`PathPattern`] matches normalized repository-relative POSIX paths and reports
//! capture bindings. The pattern language and validation rules are specified in
//! `wiki/language/file-conventions.md`. Matching is deterministic: segments and atoms match left
//! to right, and `*`, `**`, alternations, and captures are greedy with backtracking.

pub mod error;
mod matcher;
mod syntax;

#[cfg(test)]
mod proptests;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, BTreeSet};

pub use error::PathPatternError;

use crate::shared::span::Span;

/// Capture bindings keyed by capture name.
pub type Bindings = BTreeMap<String, String>;

/// Whether a path pattern may contain `{name}` captures.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaptureMode {
    /// Captures are allowed and bound by matching.
    Allow,
    /// Captures are rejected at compile time; globs and alternations remain allowed.
    Forbid,
}

/// A compiled path pattern.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathPattern {
    segments: Vec<syntax::Segment>,
    capture_names: BTreeSet<String>,
}

impl PathPattern {
    /// Compiles and validates `text`.
    ///
    /// Validation errors carry `span`, the span of the source `p"..."` literal.
    pub fn compile(text: &str, span: Span, mode: CaptureMode) -> Result<Self, PathPatternError> {
        let segments = syntax::parse(text, span, mode)?;
        let capture_names = collect_capture_names(&segments);
        Ok(Self {
            segments,
            capture_names,
        })
    }

    /// Matches `path` against this pattern.
    ///
    /// `path` must be a normalized repository-relative POSIX path; a non-normalized path returns
    /// `None`. `scope` supplies values for capture names already bound in the enclosing `where`
    /// scope: an occurrence of such a name must equal the bound value. Returns the bindings for
    /// every capture name in the pattern, or `None` when the pattern does not match.
    pub fn match_path(&self, path: &str, scope: &Bindings) -> Option<Bindings> {
        matcher::match_path(&self.segments, &self.capture_names, path, scope)
    }
}

fn collect_capture_names(segments: &[syntax::Segment]) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    for segment in segments {
        if let syntax::Segment::Atoms(atoms) = segment {
            for atom in atoms {
                if let syntax::Atom::Capture(name) = atom {
                    names.insert(name.clone());
                }
            }
        }
    }
    names
}
