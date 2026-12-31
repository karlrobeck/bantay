//! Validation errors for path patterns.

use std::fmt;

use crate::shared::span::Span;

/// A path-pattern validation error carrying the span of the source literal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathPatternError {
    pub(crate) span: Span,
    pub(crate) kind: PathPatternErrorKind,
}

impl PathPatternError {
    pub(crate) const fn new(span: Span, kind: PathPatternErrorKind) -> Self {
        Self { span, kind }
    }
}

impl fmt::Display for PathPatternError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.kind.fmt(f)
    }
}

/// The semantic error found while validating a path pattern.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PathPatternErrorKind {
    /// The pattern text is empty.
    Empty,
    /// The pattern starts with `/`.
    AbsolutePath,
    /// The pattern ends with `/`.
    TrailingSlash,
    /// The pattern contains an empty segment (`//`).
    EmptySegment,
    /// The pattern contains a `.` segment.
    DotSegment,
    /// The pattern contains a `..` segment.
    DotDotSegment,
    /// A `{name}` capture does not match `[a-z_][a-z0-9_]*`.
    InvalidCaptureName(String),
    /// A `{name}` capture uses an active or future-reserved word.
    ReservedCaptureName(String),
    /// A `{name}` capture appears where captures are forbidden.
    CaptureNotAllowed(String),
    /// A brace construct has no content (`{}`).
    EmptyBraces,
    /// An alternation contains an empty alternative.
    EmptyAlternation,
    /// An alternation contains something other than literal alternatives.
    InvalidAlternation,
    /// A `{` is not closed.
    UnclosedBrace,
    /// A `}` has no matching `{`.
    UnmatchedBrace,
    /// A backslash escape is not one of the recognized path-pattern escapes.
    InvalidEscape(String),
}

impl fmt::Display for PathPatternErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => f.write_str("path pattern cannot be empty"),
            Self::AbsolutePath => f.write_str("path pattern cannot start with `/`"),
            Self::TrailingSlash => f.write_str("path pattern cannot end with `/`"),
            Self::EmptySegment => f.write_str("path pattern cannot contain an empty segment"),
            Self::DotSegment => f.write_str("path pattern cannot contain a `.` segment"),
            Self::DotDotSegment => f.write_str("path pattern cannot contain a `..` segment"),
            Self::InvalidCaptureName(name) => write!(f, "invalid capture name `{name}`"),
            Self::ReservedCaptureName(name) => {
                write!(f, "capture name `{name}` is a reserved word")
            }
            Self::CaptureNotAllowed(name) => {
                write!(
                    f,
                    "capture `{{{name}}}` is not allowed in this path pattern"
                )
            }
            Self::EmptyBraces => f.write_str("path pattern braces cannot be empty"),
            Self::EmptyAlternation => {
                f.write_str("path pattern alternation cannot have empty alternatives")
            }
            Self::InvalidAlternation => {
                f.write_str("path pattern alternation must contain only literal alternatives")
            }
            Self::UnclosedBrace => f.write_str("unterminated `{` in path pattern"),
            Self::UnmatchedBrace => f.write_str("unmatched `}` in path pattern"),
            Self::InvalidEscape(sequence) => {
                write!(f, "invalid escape sequence `{sequence}`")
            }
        }
    }
}
