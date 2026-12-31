use std::fmt;

use crate::features::tokenizer::error::LexError;
use crate::shared::span::Span;

/// A parse failure: either a lexical error found while tokenizing or a syntax error.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ParseError {
    Lex(LexError),
    Syntax(SyntaxError),
}

impl ParseError {
    pub(crate) const fn span(&self) -> Span {
        match self {
            Self::Lex(error) => error.span,
            Self::Syntax(error) => error.span,
        }
    }
}

impl From<LexError> for ParseError {
    fn from(error: LexError) -> Self {
        Self::Lex(error)
    }
}

/// A grammar error at the first token that does not fit the expected construct.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SyntaxError {
    pub(crate) span: Span,
    pub(crate) expected: &'static str,
    pub(crate) found: String,
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Lex(error) => error.fmt(f),
            Self::Syntax(error) => {
                write!(f, "expected {}, found {}", error.expected, error.found)
            }
        }
    }
}
