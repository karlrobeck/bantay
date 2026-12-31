//! UAST node model and UAST 0.2 catalogue.
//!
//! The node model is the shared representation for code and document rules. It defines the
//! envelope fields (`kind`, `fields`, `span`, `language`, optional `native_kind`), typed field
//! values, catalogue-validated builders, and the registry used by node-pattern validation.

pub mod catalogue;
pub mod error;
pub mod node;

#[cfg(test)]
mod tests;

#[allow(
    unused_imports,
    reason = "slice surface consumed by lowering and matching slices (#26-#37)"
)]
pub use catalogue::{Catalogue, FieldInfo, FieldShape, KindConstraint};
#[allow(
    unused_imports,
    reason = "slice surface consumed by lowering and matching slices (#26-#37)"
)]
pub use error::BuildError;
#[allow(
    unused_imports,
    reason = "slice surface consumed by lowering and matching slices (#26-#37)"
)]
pub use node::{FieldValue, Kind, Node, NodeBuilder, Number, Primitive};
