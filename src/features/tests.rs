//! Cross-slice tests for tokenizer output consumed by path patterns.

use rstest::rstest;

use crate::features::path_pattern::{Bindings, CaptureMode, PathPattern};
use crate::features::tokenizer::token::{LexMode, TokenKind};
use crate::features::tokenizer::tokenize;
use crate::shared::span::{Position, Span};

fn literal_span() -> Span {
    Span::new(Position::new(10, 2, 5), Position::new(20, 2, 15))
}

fn pattern_token(source: &str) -> String {
    let tokens = tokenize(source, LexMode::Rule).expect("source should tokenize");
    assert_eq!(tokens.len(), 2, "expected one path pattern token and EOF");
    assert!(
        matches!(tokens.last().map(|token| &token.kind), Some(TokenKind::Eof)),
        "token stream should end with EOF"
    );
    match &tokens[0].kind {
        TokenKind::PathPattern(text) => text.clone(),
        other => panic!("expected a path pattern token, got {other:?}"),
    }
}

#[rstest]
#[case(r#"p"a\*b\?c""#, r"a\*b\?c")]
#[case(r#"p"a\\b""#, r"a\\b")]
#[case(r#"p"a\{b\}c\[d\]e""#, r"a\{b\}c\[d\]e")]
#[case(r#"p"a\"b""#, "a\"b")]
#[case(r#"p"src/{name}""#, "src/{name}")]
fn tokenizer_preserves_path_pattern_escape_text(#[case] source: &str, #[case] expected: &str) {
    assert_eq!(pattern_token(source), expected);
}

#[rstest]
#[case::escaped_star_question(r#"p"a\*b\?c""#, "a*b?c", true)]
#[case::escaped_star_is_literal(r#"p"a\*b\?c""#, "axb?c", false)]
#[case::escaped_question_is_literal(r#"p"a\?c""#, "abc", false)]
#[case::escaped_braces(r#"p"a\{b\}c""#, "a{b}c", true)]
#[case::escaped_brackets(r#"p"a\[b\]c""#, "a[b]c", true)]
#[case::literal_brackets(r#"p"a[b]c""#, "a[b]c", true)]
#[case::escaped_quote(r#"p"a\"b""#, "a\"b", true)]
fn tokenizer_raw_text_escapes_are_interpreted(
    #[case] source: &str,
    #[case] path: &str,
    #[case] expected: bool,
) {
    let text = pattern_token(source);
    let pattern = PathPattern::compile(&text, literal_span(), CaptureMode::Allow)
        .expect("tokenized pattern should compile");
    let expected_bindings = if expected {
        Some(Bindings::new())
    } else {
        None
    };
    assert_eq!(
        pattern.match_path(path, &Bindings::new()),
        expected_bindings,
        "token text: {text:?}"
    );
}

#[test]
fn tokenizer_raw_text_captures_bind() {
    let text = pattern_token(r#"p"src/features/{feature}/{feature}.{type}.{ext}""#);
    let pattern = PathPattern::compile(&text, literal_span(), CaptureMode::Allow)
        .expect("tokenized pattern should compile");
    let result = pattern
        .match_path(
            "src/features/billing/billing.component.tsx",
            &Bindings::new(),
        )
        .expect("path should match");
    let expected: Bindings = [
        ("feature", "billing"),
        ("type", "component"),
        ("ext", "tsx"),
    ]
    .into_iter()
    .map(|(name, value)| (name.to_owned(), value.to_owned()))
    .collect();
    assert_eq!(result, expected);
}
