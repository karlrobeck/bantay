//! Feature slices of the bantay binary: tokenizer, parser, path patterns, and CLI.

pub mod cli;
pub mod parser;
// Consumed by configuration, repository selection, and rulebase validation (#21-#24).
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "consumed by #21-#24; remove then")
)]
pub mod path_pattern;
pub mod tokenizer;

#[cfg(test)]
mod tests;
