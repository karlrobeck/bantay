use rstest::rstest;

use crate::features::path_pattern::error::PathPatternErrorKind;
use crate::features::path_pattern::{Bindings, CaptureMode, PathPattern};
use crate::features::tokenizer::token::{LexMode, TokenKind};
use crate::features::tokenizer::tokenize;
use crate::shared::span::{Position, Span};

fn literal_span() -> Span {
    Span::new(Position::new(10, 2, 5), Position::new(20, 2, 15))
}

fn compile(text: &str) -> PathPattern {
    PathPattern::compile(text, literal_span(), CaptureMode::Allow).expect("pattern should compile")
}

fn matched(pattern: &str, path: &str) -> Option<Bindings> {
    compile(pattern).match_path(path, &Bindings::new())
}

fn bindings(pairs: &[(&str, &str)]) -> Bindings {
    pairs
        .iter()
        .map(|(name, value)| ((*name).to_owned(), (*value).to_owned()))
        .collect()
}

fn pattern_token(source: &str) -> String {
    let tokens = tokenize(source, LexMode::Rule).expect("source should tokenize");
    match tokens.first().map(|token| &token.kind) {
        Some(TokenKind::PathPattern(text)) => text.clone(),
        other => panic!("expected a path pattern token, got {other:?}"),
    }
}

fn invalid_capture(name: &str) -> PathPatternErrorKind {
    PathPatternErrorKind::InvalidCaptureName(name.to_owned())
}

fn reserved_capture(name: &str) -> PathPatternErrorKind {
    PathPatternErrorKind::ReservedCaptureName(name.to_owned())
}

#[rstest]
#[case::root("AGENTS.md", "AGENTS.md", true)]
#[case::nested("AGENTS.md", "packages/app/AGENTS.md", false)]
#[case::case_sensitive("src/App.ts", "src/app.ts", false)]
#[case::case_sensitive_reverse("src/app.ts", "src/App.ts", false)]
fn literal_patterns_match_the_whole_path(
    #[case] pattern: &str,
    #[case] path: &str,
    #[case] expected: bool,
) {
    assert_eq!(matched(pattern, path).is_some(), expected);
}

#[rstest]
#[case::one_segment("*.log", "app.log", true)]
#[case::zero_characters("*.log", ".log", true)]
#[case::dots_inside_segment("src/*", "src/a.b.c", true)]
#[case::leading_dot("src/*", "src/.hidden", true)]
#[case::does_not_cross_segments("src/*.ts", "src/a/b.ts", false)]
#[case::adjacent_literals("a*b", "ab", true)]
fn star_matches_within_one_segment(
    #[case] pattern: &str,
    #[case] path: &str,
    #[case] expected: bool,
) {
    assert_eq!(matched(pattern, path).is_some(), expected);
}

#[rstest]
#[case::one_character("a?.ts", "ab.ts", true)]
#[case::needs_a_character("a?.ts", "a.ts", false)]
#[case::needs_exactly_one_character("a?.ts", "abc.ts", false)]
#[case::does_not_cross_segments("a?.ts", "a/.ts", false)]
#[case::matches_dot("a?.ts", "a..ts", true)]
#[case::unicode_scalar("?", "é", true)]
fn question_matches_exactly_one_character_in_a_segment(
    #[case] pattern: &str,
    #[case] path: &str,
    #[case] expected: bool,
) {
    assert_eq!(matched(pattern, path).is_some(), expected);
}

#[rstest]
#[case::suffix_zero_segments("src/**", "src", true)]
#[case::suffix_many_segments("src/**", "src/a/b/c.ts", true)]
#[case::suffix_wrong_prefix("src/**", "srcs/app.ts", false)]
#[case::middle_zero_segments("src/**/*.log", "src/app.log", true)]
#[case::middle_many_segments("src/**/*.log", "src/a/b/app.log", true)]
#[case::middle_other_extension("src/**/*.log", "src/app.txt", false)]
#[case::leading_zero_segments("**/AGENTS.md", "AGENTS.md", true)]
#[case::leading_many_segments("**/AGENTS.md", "a/b/AGENTS.md", true)]
#[case::only_double_star("**", "anything/at/all", true)]
#[case::middle_path_zero_segments("src/**/app.ts", "src/app.ts", true)]
#[case::inline_double_star_is_star("src/**.ts", "src/app.ts", true)]
#[case::inline_double_star_stays_in_segment("src/**.ts", "src/a/b.ts", false)]
#[case::inline_stars_match_any("src/a**b.ts", "src/axxb.ts", true)]
#[case::inline_stars_match_empty("src/a**b.ts", "src/ab.ts", true)]
fn double_star_matches_zero_or_more_segments(
    #[case] pattern: &str,
    #[case] path: &str,
    #[case] expected: bool,
) {
    assert_eq!(matched(pattern, path).is_some(), expected);
}

#[rstest]
#[case::first_branch("src/*.{ts,tsx}", "src/a.ts", true)]
#[case::second_branch("src/*.{ts,tsx}", "src/a.tsx", true)]
#[case::neither_branch("src/*.{ts,tsx}", "src/a.js", false)]
#[case::directory_first("src/{features,shared}/**", "src/features/a/b", true)]
#[case::directory_second_zero("src/{features,shared}/**", "src/shared", true)]
#[case::directory_other("src/{features,shared}/**", "src/other/a", false)]
#[case::dots_in_alternative("*.{tar.gz,zip}", "x.tar.gz", true)]
#[case::escaped_star_in_alternative("src/{a\\*b,c}", "src/a*b", true)]
#[case::escaped_close_brace_in_alternative("src/{a\\}b,c}", "src/a}b", true)]
#[case::alternation_order_does_not_block("src/{a,ab}", "src/ab", true)]
fn alternations_match_literal_options(
    #[case] pattern: &str,
    #[case] path: &str,
    #[case] expected: bool,
) {
    assert_eq!(matched(pattern, path).is_some(), expected);
}

#[test]
fn feature_naming_example_binds_and_rejects_mismatches() {
    let pattern = compile("src/features/{feature}/{feature}.{type}.{ext}");
    let result = pattern
        .match_path(
            "src/features/billing/billing.component.tsx",
            &Bindings::new(),
        )
        .expect("example path should match");
    assert_eq!(
        result,
        bindings(&[
            ("feature", "billing"),
            ("type", "component"),
            ("ext", "tsx"),
        ])
    );
    assert!(
        pattern
            .match_path("src/features/billing/index.ts", &Bindings::new())
            .is_none()
    );
    assert!(
        pattern
            .match_path("src/features/billing/other.component.tsx", &Bindings::new())
            .is_none()
    );
}

#[rstest]
#[case::excludes_dot("{name}", "a.b", false)]
#[case::requires_character("{name}.ts", ".ts", false)]
#[case::stops_at_dot("{name}.{type}", "a.b", true)]
#[case::allows_hyphen("{name}", "a-b", true)]
fn captures_exclude_dots_and_need_a_character(
    #[case] pattern: &str,
    #[case] path: &str,
    #[case] expected: bool,
) {
    assert_eq!(matched(pattern, path).is_some(), expected);
}

#[test]
fn captures_are_greedy_and_backtrack_for_backreferences() {
    let backreference = compile("{a}-{a}");
    assert_eq!(
        backreference.match_path("x-x", &Bindings::new()),
        Some(bindings(&[("a", "x")]))
    );
    assert!(
        backreference
            .match_path("x-x-x", &Bindings::new())
            .is_none()
    );

    let adjacent = compile("{a}{b}");
    assert_eq!(
        adjacent.match_path("abc", &Bindings::new()),
        Some(bindings(&[("a", "ab"), ("b", "c")]))
    );
    assert!(adjacent.match_path("a", &Bindings::new()).is_none());
}

#[rstest]
#[case::underscore("_")]
#[case::leading_underscore("_x")]
#[case::digits_after_first("a1_b2")]
#[case::contextual_test("test")]
#[case::contextual_file("file")]
fn valid_capture_names_compile_and_bind(#[case] name: &str) {
    let pattern = compile(&format!("src/{{{name}}}"));
    let path = format!("src/{name}");
    let result = pattern
        .match_path(&path, &Bindings::new())
        .expect("path should match");
    assert_eq!(result, bindings(&[(name, name)]));
}

#[test]
fn double_star_is_greedy() {
    let pattern = compile("**/{name}/**");
    let result = pattern
        .match_path("x/y", &Bindings::new())
        .expect("path should match");
    assert_eq!(result, bindings(&[("name", "y")]));
}

#[test]
fn prebound_scope_values_must_match_and_only_pattern_names_are_returned() {
    let pattern = compile("src/{feature}/**");
    let scope = bindings(&[("feature", "billing"), ("unused", "value")]);
    let result = pattern
        .match_path("src/billing/app.ts", &scope)
        .expect("path should match");
    assert_eq!(result, bindings(&[("feature", "billing")]));
    assert!(pattern.match_path("src/other/app.ts", &scope).is_none());
}

#[rstest]
#[case::dot("a.b", "src/a.b/x.ts")]
#[case::empty("", "src/a/x.ts")]
#[case::slash("a/b", "src/a/x.ts")]
fn prebound_values_that_cannot_be_captures_do_not_match(#[case] bound: &str, #[case] path: &str) {
    let pattern = compile("src/{value}/**");
    let scope = bindings(&[("value", bound)]);
    assert!(pattern.match_path(path, &scope).is_none());
}

#[rstest]
#[case::in_segment("src/{feature}", "feature")]
#[case::whole_segment("{feature}", "feature")]
#[case::after_glob("src/**/{name}.ts", "name")]
#[case::after_prefix("src/{feature}/**", "feature")]
#[allow(clippy::literal_string_with_formatting_args)]
fn no_capture_mode_rejects_captures(#[case] pattern: &str, #[case] name: &str) {
    let error = PathPattern::compile(pattern, literal_span(), CaptureMode::Forbid)
        .expect_err("pattern should reject captures");
    assert_eq!(
        error.kind,
        PathPatternErrorKind::CaptureNotAllowed(name.to_owned())
    );
}

#[test]
fn no_capture_mode_accepts_globs_and_alternations() {
    let pattern = PathPattern::compile(
        "src/{features,shared}/**/*.{ts,tsx}",
        literal_span(),
        CaptureMode::Forbid,
    )
    .expect("pattern should compile without captures");
    assert!(
        pattern
            .match_path("src/features/a/b.ts", &Bindings::new())
            .is_some()
    );
    assert!(
        pattern
            .match_path("src/other/a.ts", &Bindings::new())
            .is_none()
    );
}

#[rstest]
#[case::invalid_name("{Name}", invalid_capture("Name"))]
#[case::reserved("{rule}", reserved_capture("rule"))]
fn no_capture_mode_validates_name_before_mode(
    #[case] pattern: &str,
    #[case] expected: PathPatternErrorKind,
) {
    let error = PathPattern::compile(pattern, literal_span(), CaptureMode::Forbid)
        .expect_err("pattern should be rejected");
    assert_eq!(error.kind, expected);
}

#[rstest]
#[case::escaped_star_question(r#"p"a\*b\?c""#, "a*b?c", true)]
#[case::escaped_star_is_literal(r#"p"a\*b\?c""#, "axb?c", false)]
#[case::escaped_backslash(r#"p"a\\b""#, r"a\b", true)]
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
    assert_eq!(
        pattern.match_path(path, &Bindings::new()).is_some(),
        expected,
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
    assert_eq!(
        result,
        bindings(&[
            ("feature", "billing"),
            ("type", "component"),
            ("ext", "tsx"),
        ])
    );
}

#[rstest]
#[case::empty("", PathPatternErrorKind::Empty)]
#[case::absolute("/src", PathPatternErrorKind::AbsolutePath)]
#[case::trailing_slash("src/", PathPatternErrorKind::TrailingSlash)]
#[case::empty_segment("src//app.ts", PathPatternErrorKind::EmptySegment)]
#[case::dot_segment(".", PathPatternErrorKind::DotSegment)]
#[case::dot_segment_nested("src/./app.ts", PathPatternErrorKind::DotSegment)]
#[case::dotdot_segment("..", PathPatternErrorKind::DotDotSegment)]
#[case::dotdot_segment_nested("src/../app.ts", PathPatternErrorKind::DotDotSegment)]
#[case::upper_capture("{Feature}", invalid_capture("Feature"))]
#[case::digit_capture("{1name}", invalid_capture("1name"))]
#[case::hyphen_capture("{na-me}", invalid_capture("na-me"))]
#[case::star_capture("{a*b}", invalid_capture("a*b"))]
#[case::slash_capture("{a/b}", invalid_capture("a/b"))]
#[case::active_reserved_capture("{rule}", reserved_capture("rule"))]
#[case::root_reserved_capture("{program}", reserved_capture("program"))]
#[case::future_reserved_capture("{macro}", reserved_capture("macro"))]
#[case::empty_braces("{}", PathPatternErrorKind::EmptyAlternation)]
#[case::empty_alt_left("{,b}", PathPatternErrorKind::EmptyAlternation)]
#[case::empty_alt_right("{a,}", PathPatternErrorKind::EmptyAlternation)]
#[case::empty_alt_both("{,}", PathPatternErrorKind::EmptyAlternation)]
#[case::star_in_alt("{a,*}", PathPatternErrorKind::InvalidAlternation)]
#[case::question_in_alt("{a,?}", PathPatternErrorKind::InvalidAlternation)]
#[case::nested_brace_in_alt("{a,{b}}", PathPatternErrorKind::InvalidAlternation)]
#[case::slash_in_alt("{a,b/c}", PathPatternErrorKind::InvalidAlternation)]
#[case::unclosed_brace("{a,b", PathPatternErrorKind::UnclosedBrace)]
#[case::unmatched_close("a}", PathPatternErrorKind::UnmatchedBrace)]
#[case::trailing_escape("a\\", PathPatternErrorKind::InvalidEscape("\\".to_owned()))]
#[case::unknown_escape("a\\xb", PathPatternErrorKind::InvalidEscape("\\x".to_owned()))]
#[case::comma_escape("a\\,b", PathPatternErrorKind::InvalidEscape("\\,".to_owned()))]
fn invalid_patterns_report_expected_kinds(
    #[case] pattern: &str,
    #[case] expected: PathPatternErrorKind,
) {
    let error = PathPattern::compile(pattern, literal_span(), CaptureMode::Allow)
        .expect_err("pattern should be rejected");
    assert_eq!(error.kind, expected, "pattern: {pattern:?}");
    assert_eq!(error.span, literal_span(), "pattern: {pattern:?}");
}

#[rstest]
#[case::empty(PathPatternErrorKind::Empty, "path pattern cannot be empty")]
#[case::absolute(
    PathPatternErrorKind::AbsolutePath,
    "path pattern cannot start with `/`"
)]
#[case::trailing(
    PathPatternErrorKind::TrailingSlash,
    "path pattern cannot end with `/`"
)]
#[case::empty_segment(
    PathPatternErrorKind::EmptySegment,
    "path pattern cannot contain an empty segment"
)]
#[case::dot(
    PathPatternErrorKind::DotSegment,
    "path pattern cannot contain a `.` segment"
)]
#[case::dotdot(
    PathPatternErrorKind::DotDotSegment,
    "path pattern cannot contain a `..` segment"
)]
#[case::invalid_capture(
    PathPatternErrorKind::InvalidCaptureName("Name".to_owned()),
    "invalid capture name `Name`"
)]
#[case::reserved_capture(
    PathPatternErrorKind::ReservedCaptureName("rule".to_owned()),
    "capture name `rule` is a reserved keyword"
)]
#[case::capture_not_allowed(
    PathPatternErrorKind::CaptureNotAllowed("feature".to_owned()),
    "capture `{feature}` is not allowed in this path pattern"
)]
#[case::empty_alternation(
    PathPatternErrorKind::EmptyAlternation,
    "path pattern alternation cannot have empty alternatives"
)]
#[case::invalid_alternation(
    PathPatternErrorKind::InvalidAlternation,
    "path pattern alternation must contain only literal alternatives"
)]
#[case::unclosed(
    PathPatternErrorKind::UnclosedBrace,
    "unterminated `{` in path pattern"
)]
#[case::unmatched(PathPatternErrorKind::UnmatchedBrace, "unmatched `}` in path pattern")]
#[case::invalid_escape(
    PathPatternErrorKind::InvalidEscape("\\x".to_owned()),
    "invalid escape sequence `\\x`"
)]
fn error_messages_are_stable(#[case] kind: PathPatternErrorKind, #[case] expected: &str) {
    assert_eq!(kind.to_string(), expected);
}

#[test]
fn errors_carry_the_literal_span() {
    let span = literal_span();
    let error =
        PathPattern::compile("", span, CaptureMode::Allow).expect_err("empty pattern should fail");
    assert_eq!(error.span, span);
    assert_eq!(error.kind, PathPatternErrorKind::Empty);
}

#[rstest]
#[case::empty("")]
#[case::absolute("/src/app.ts")]
#[case::trailing("src/app.ts/")]
#[case::double_slash("src//app.ts")]
#[case::leading_dot_slash("./src/app.ts")]
#[case::dot_segment("src/./app.ts")]
#[case::dotdot_segment("src/../app.ts")]
#[case::dotdot("..")]
fn non_normalized_paths_never_match(#[case] path: &str) {
    let pattern = compile("**");
    assert!(
        pattern.match_path(path, &Bindings::new()).is_none(),
        "path: {path:?}"
    );
}

#[test]
fn matching_is_deterministic() {
    let pattern = compile("**/*.{ts,tsx}");
    let first = pattern.match_path("src/a.ts", &Bindings::new());
    let second = pattern.match_path("src/a.ts", &Bindings::new());
    assert_eq!(first, second);
}
