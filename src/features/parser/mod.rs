//! AST parser for the v0.1.0 `.bantay` rule and `*.test.bantay` test grammars.

pub mod ast;
mod cursor;
pub mod error;
mod rule;
pub mod test_ast;
mod test_file;

#[cfg(test)]
mod fixtures;
#[cfg(test)]
mod proptests;
#[cfg(test)]
mod tests;

pub use error::ParseError;
pub use rule::parse_rule_file;
pub use test_file::parse_test_file;
