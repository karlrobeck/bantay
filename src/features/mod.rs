//! Feature slices of the bantay binary.

pub mod cli;
// Consumed by the CLI and rulebase loading (#22-#24); remove then.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "consumed by #22-#24; remove then")
)]
pub mod config;
pub mod parser;
// Consumed by configuration, repository selection, and rulebase validation (#21-#24).
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "matcher and captures consumed by #22-#24; remove then"
    )
)]
pub mod path_pattern;
pub mod tokenizer;
// Consumed by lowering, pattern matching, and validation slices (#26-#37); remove then.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "consumed by #26-#37; remove then")
)]
pub mod uast;

#[cfg(test)]
mod tests;
