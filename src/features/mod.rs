//! Feature slices of the bantay binary: tokenizer, parser, path patterns, and CLI.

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

#[cfg(test)]
mod tests;
