//! Infrastructure shared across feature slices.

pub mod keywords;
// Consumed by configuration and UAST consumers (#21, #25 and later slices); remove once live.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "consumed by configuration (#21) and UAST (#25)")
)]
pub mod language;
pub mod span;
