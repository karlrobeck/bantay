//! Builder errors for UAST nodes.

use std::fmt;

use crate::features::uast::catalogue::FieldInfo;
use crate::features::uast::node::Kind;
use crate::shared::language::LanguageId;

/// A node construction error found by [`crate::features::uast::node::NodeBuilder`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuildError {
    /// The field is not documented for the node kind.
    UnknownField { kind: Kind, field: String },
    /// The field was set more than once.
    DuplicateField { kind: Kind, field: &'static str },
    /// The field value does not match the documented shape or kind constraint.
    WrongShape {
        kind: Kind,
        field: &'static str,
        expected: FieldInfo,
    },
    /// A non-nullable documented field was not set.
    MissingField { kind: Kind, field: &'static str },
    /// The kind is not valid for the node's language family.
    InvalidKindForLanguage { kind: Kind, language: LanguageId },
    /// A field is only valid for another language family.
    FieldNotForFamily {
        kind: Kind,
        field: &'static str,
        language: LanguageId,
    },
    /// `unknown` envelope `native_kind` and its matchable field disagree or are missing.
    NativeKindMismatch {
        kind: Kind,
        envelope: Option<String>,
        field: String,
    },
    /// The root `language` field disagrees with the envelope language.
    LanguageMismatch {
        kind: Kind,
        envelope: LanguageId,
        field: String,
    },
    /// A child node's language disagrees with its parent's language.
    ChildLanguageMismatch {
        expected: LanguageId,
        found: LanguageId,
    },
}

impl fmt::Display for BuildError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownField { kind, field } => {
                write!(f, "unknown field `{field}` on `{}` node", kind.as_str())
            }
            Self::DuplicateField { kind, field } => {
                write!(f, "duplicate field `{field}` on `{}` node", kind.as_str())
            }
            Self::WrongShape {
                kind,
                field,
                expected,
            } => {
                write!(f, "field `{field}` on `{}` node expects ", kind.as_str())?;
                expected.write_type(f)
            }
            Self::MissingField { kind, field } => {
                write!(
                    f,
                    "missing required field `{field}` on `{}` node",
                    kind.as_str()
                )
            }
            Self::InvalidKindForLanguage { kind, language } => {
                write!(
                    f,
                    "`{}` node is not valid for `{language}` language",
                    kind.as_str()
                )
            }
            Self::FieldNotForFamily {
                kind,
                field,
                language,
            } => {
                write!(
                    f,
                    "field `{field}` is not valid on `{}` node for `{language}` language",
                    kind.as_str()
                )
            }
            Self::NativeKindMismatch {
                kind,
                envelope,
                field,
            } => {
                write!(
                    f,
                    "envelope native_kind and `native_kind` field disagree on `{}` node: envelope {envelope:?}, field {field:?}",
                    kind.as_str()
                )
            }
            Self::LanguageMismatch {
                kind,
                envelope,
                field,
            } => {
                write!(
                    f,
                    "`language` field {field:?} disagrees with envelope language `{envelope}` on `{}` node",
                    kind.as_str()
                )
            }
            Self::ChildLanguageMismatch { expected, found } => {
                write!(
                    f,
                    "child node language `{found}` does not match parent language `{expected}`"
                )
            }
        }
    }
}

impl std::error::Error for BuildError {}
