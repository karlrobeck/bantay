//! Infrastructure shared across feature slices.

pub mod keywords;
#[cfg_attr(
    not(test),
    allow(
        dead_code,
        reason = "consumed by configuration (#21), UAST (#25), and later slices"
    )
)]
pub mod language;
pub mod span;
