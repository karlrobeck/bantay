# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Added

- TOML configuration loading and validation for `bantay.toml`, including repository-root
  discovery, defaults, typed configuration values, located errors, schema mappings, and import
  aliases (#21).
- UAST node model and UAST 0.2 catalogue, including code, extension, and document kinds, typed
  field access, catalogue-checked builders, child iteration, and registry lookups for validation
  and node patterns (#25).
- Initial repository setup: Cargo configuration, formatting and lint rules, CI, the cargo-dist
  release pipeline, branch rulesets, and project documentation.
- Tokenizer and AST parser for the v0.1.0 `.bantay` rule and `*.test.bantay` test grammars,
  exposed through the `bantay ast <file>` CLI subcommand, with `rstest` table tests and `proptest`
  property suites for valid and invalid syntax.
- Path-pattern engine (`p"..."`) with validation, captures, backreferences, and matching.
