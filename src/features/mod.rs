//! Feature slices of the bantay binary: tokenizer, parser, and CLI.

pub mod cli;
pub mod parser;
// Consumed by configuration, repository selection, and rulebase validation (#21-#24); remove
// this allow once those slices use the path-pattern API.
#[allow(dead_code)]
pub mod path_pattern;
pub mod tokenizer;
