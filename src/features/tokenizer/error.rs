use std::fmt;

use crate::shared::span::Span;

/// A lexical error with the span of the offending source text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LexError {
    pub(crate) span: Span,
    pub(crate) kind: LexErrorKind,
}

/// The literal or comment that reached the end of the file without a closing delimiter.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unterminated {
    BlockComment,
    String,
    Snippet,
    LanguageSnippet,
    Regex,
    PathPattern,
    JsonPath,
    XPath,
    Text,
}

/// Every lexical error listed in the v0.1.0 token reference.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LexErrorKind {
    Unterminated(Unterminated),
    InvalidEscape(String),
    InvalidUnicodeEscape(String),
    InvalidMetavar(String),
    InvalidPlaceholder(String),
    NewlineInLiteral,
    CarriageReturnInTestFile,
    InvalidTextDelimiter,
    ReservedCharacter(char),
    UnexpectedCharacter(char),
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.kind.fmt(f)
    }
}

impl fmt::Display for LexErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Unterminated(reason) => match reason {
                Unterminated::BlockComment => f.write_str("unterminated block comment"),
                Unterminated::String => f.write_str("unterminated string literal"),
                Unterminated::Snippet => f.write_str("unterminated snippet literal"),
                Unterminated::LanguageSnippet => {
                    f.write_str("unterminated language-tagged snippet literal")
                }
                Unterminated::Regex => f.write_str("unterminated regex literal"),
                Unterminated::PathPattern => f.write_str("unterminated path pattern literal"),
                Unterminated::JsonPath => f.write_str("unterminated JSONPath literal"),
                Unterminated::XPath => f.write_str("unterminated XPath literal"),
                Unterminated::Text => f.write_str("unterminated raw text literal"),
            },
            Self::InvalidEscape(sequence) => write!(f, "invalid escape sequence `{sequence}`"),
            Self::InvalidUnicodeEscape(sequence) => {
                write!(f, "invalid Unicode scalar escape `{sequence}`")
            }
            Self::InvalidMetavar(text) => write!(f, "invalid metavariable `{text}`"),
            Self::InvalidPlaceholder(text) => write!(f, "invalid placeholder `{text}`"),
            Self::NewlineInLiteral => f.write_str("raw newline in a single-line literal"),
            Self::CarriageReturnInTestFile => {
                f.write_str("carriage return is not allowed in test files")
            }
            Self::InvalidTextDelimiter => f.write_str(
                "single quotes are only valid as `'''` raw text delimiters in test files",
            ),
            Self::ReservedCharacter(ch) => write!(f, "reserved character `{ch}`"),
            Self::UnexpectedCharacter(ch) => write!(f, "unexpected character `{ch}`"),
        }
    }
}
