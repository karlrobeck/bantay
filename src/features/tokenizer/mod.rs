//! Tokenizer for the v0.1.0 `.bantay` rule and `*.test.bantay` test grammars.

pub mod error;
pub mod keywords;
mod lexer;
pub mod token;

#[cfg(test)]
mod proptests;
#[cfg(test)]
mod tests;

pub use lexer::tokenize;
