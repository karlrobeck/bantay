//! Builder errors for UAST nodes.

use std::fmt;

use crate::features::uast::catalogue::FieldShape;
use crate::features::uast::node::Kind;

/// A node construction error found by [`crate::features::uast::node::NodeBuilder`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BuildError {
    /// The field is not documented for the node kind.
    UnknownField { kind: Kind, field: String },
    /// The field was set more than once.
    DuplicateField { kind: Kind, field: &'static str },
    /// The field value does not match the documented field shape.
    WrongShape {
        kind: Kind,
        field: &'static str,
        expected: FieldShape,
        nullable: bool,
    },
    /// A non-nullable documented field was not set.
    MissingField { kind: Kind, field: &'static str },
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
                nullable,
            } => {
                write!(
                    f,
                    "field `{field}` on `{}` node expects {expected}",
                    kind.as_str()
                )?;
                if *nullable {
                    f.write_str(" or null")?;
                }
                Ok(())
            }
            Self::MissingField { kind, field } => {
                write!(
                    f,
                    "missing required field `{field}` on `{}` node",
                    kind.as_str()
                )
            }
        }
    }
}

impl std::error::Error for BuildError {}
