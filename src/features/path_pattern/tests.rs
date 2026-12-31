use rstest::rstest;

use crate::features::path_pattern::error::PathPatternErrorKind;
use crate::features::path_pattern::{Bindings, CaptureMode, PathPattern};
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
#[case::emoji_scalar("?", "😀", true)]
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
#[case::inline_triple_star_is_star("***", "abc", true)]
#[case::inline_triple_star_stays_in_segment("***", "a/b", false)]
#[case::multiple_double_stars("**/**", "a/b", true)]
#[case::multiple_double_stars_single_segment("**/**", "a", true)]
#[case::double_star_between_literals("**/a/**/b/**", "a/b", true)]
#[case::double_star_between_literals_middle("**/a/**/b/**", "a/x/b", true)]
#[case::double_star_between_literals_deep("**/a/**/b/**", "x/a/y/b/z", true)]
fn double_star_matches_zero_or_more_segments(
    #[case] pattern: &str,
    #[case] path: &str,
    #[case] expected: bool,
) {
    assert_eq!(matched(pattern, path).is_some(), expected);
}

#[test]
fn adjacent_wildcards_are_collapsed() {
    assert_eq!(compile("**/**/x"), compile("**/x"));
    assert_eq!(compile("a**b"), compile("a*b"));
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
#[case::unicode_first("src/{é,ñ}", "src/é", true)]
#[case::unicode_second("src/{é,ñ}", "src/ñ", true)]
#[case::unicode_other("src/{é,ñ}", "src/n", false)]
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

#[test]
fn captures_bind_exact_values() {
    assert_eq!(matched("{name}", "a-b"), Some(bindings(&[("name", "a-b")])));
    assert_eq!(
        matched("{name}.{type}", "a.b"),
        Some(bindings(&[("name", "a"), ("type", "b")]))
    );
}

#[rstest]
#[case::excludes_dot("{name}", "a.b", false)]
#[case::excludes_leading_dot("{name}", ".hidden", false)]
#[case::excludes_slash("{name}", "a/b", false)]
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
fn captures_backtrack_across_segments() {
    let backtracking = compile("{a}{b}/{a}");
    assert_eq!(
        backtracking.match_path("abc/a", &Bindings::new()),
        Some(bindings(&[("a", "a"), ("b", "bc")]))
    );

    let star_backreference = compile("*{name}/{name}");
    assert_eq!(
        star_backreference.match_path("xfoo/foo", &Bindings::new()),
        Some(bindings(&[("name", "foo")]))
    );

    let across_double_star = compile("{x}/**/{x}");
    assert_eq!(
        across_double_star.match_path("x/y/x", &Bindings::new()),
        Some(bindings(&[("x", "x")]))
    );
    assert!(
        across_double_star
            .match_path("x/y/z", &Bindings::new())
            .is_none()
    );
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
    assert!(backreference.match_path("x-y", &Bindings::new()).is_none());

    let adjacent_same = compile("{a}{a}");
    assert_eq!(
        adjacent_same.match_path("aa", &Bindings::new()),
        Some(bindings(&[("a", "a")]))
    );
    assert!(adjacent_same.match_path("aaa", &Bindings::new()).is_none());

    let adjacent_same_literal = compile("{a}{a}b");
    assert_eq!(
        adjacent_same_literal.match_path("aab", &Bindings::new()),
        Some(bindings(&[("a", "a")]))
    );

    let adjacent = compile("{a}{b}");
    assert_eq!(
        adjacent.match_path("abc", &Bindings::new()),
        Some(bindings(&[("a", "ab"), ("b", "c")]))
    );
    assert!(adjacent.match_path("a", &Bindings::new()).is_none());
}

#[rstest]
#[case::star_before_capture("a*{name}", "abc", "name", "c")]
#[case::star_after_capture("{name}*c", "abc", "name", "ab")]
#[case::star_around_dot("*.{ext}", "a.b.ts", "ext", "ts")]
#[case::star_after_capture_dot("{name}*", "a.b", "name", "a")]
fn captures_backtrack_around_stars(
    #[case] pattern: &str,
    #[case] path: &str,
    #[case] capture: &str,
    #[case] value: &str,
) {
    assert_eq!(matched(pattern, path), Some(bindings(&[(capture, value)])));
}

#[test]
fn double_star_is_greedy() {
    let pattern = compile("**/{name}/**");
    let result = pattern
        .match_path("x/y", &Bindings::new())
        .expect("path should match");
    assert_eq!(result, bindings(&[("name", "y")]));

    let zero_both_sides = compile("**/{a}/**");
    assert_eq!(
        zero_both_sides.match_path("x", &Bindings::new()),
        Some(bindings(&[("a", "x")]))
    );

    let suffix = compile("{a}/**");
    assert_eq!(
        suffix.match_path("x", &Bindings::new()),
        Some(bindings(&[("a", "x")]))
    );

    let leading = compile("**/{a}");
    assert_eq!(
        leading.match_path("x", &Bindings::new()),
        Some(bindings(&[("a", "x")]))
    );
    assert_eq!(
        leading.match_path("x/y", &Bindings::new()),
        Some(bindings(&[("a", "y")]))
    );

    let before_literal = compile("**/{a}/x");
    assert_eq!(
        before_literal.match_path("a/b/x", &Bindings::new()),
        Some(bindings(&[("a", "b")]))
    );
    assert_eq!(
        before_literal.match_path("a/x", &Bindings::new()),
        Some(bindings(&[("a", "a")]))
    );
    assert!(before_literal.match_path("x", &Bindings::new()).is_none());
}

#[rstest]
#[case::underscore("_")]
#[case::underscore_digit("_1")]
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
fn unicode_values_match_as_scalar_values() {
    assert_eq!(matched("é", "é"), Some(Bindings::new()));
    assert_eq!(matched("é?", "éé"), Some(Bindings::new()));
    assert_eq!(matched("?é", "aé"), Some(Bindings::new()));
    assert_eq!(
        matched("{name}", "café"),
        Some(bindings(&[("name", "café")]))
    );
    assert_eq!(matched("{a}é", "xé"), Some(bindings(&[("a", "x")])));

    let repeated = compile("{a}/{a}");
    assert_eq!(
        repeated.match_path("café/café", &Bindings::new()),
        Some(bindings(&[("a", "café")]))
    );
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

    let repeated = compile("{feature}/{feature}");
    assert_eq!(
        repeated.match_path("billing/billing", &scope),
        Some(bindings(&[("feature", "billing")]))
    );

    let unicode_pattern = compile("src/{feature}/**");
    let unicode_scope = bindings(&[("feature", "café")]);
    assert_eq!(
        unicode_pattern.match_path("src/café/app.ts", &unicode_scope),
        Some(bindings(&[("feature", "café")]))
    );
}

#[rstest]
#[case::prefix_short("bill", "src/billing/app.ts")]
#[case::prefix_longer("billing2", "src/billing/app.ts")]
#[case::suffix("billing", "src/billing2/app.ts")]
#[case::longer_than_segment("billing-extra", "src/billing/app.ts")]
fn prebound_values_must_match_whole_segments(#[case] bound: &str, #[case] path: &str) {
    let pattern = compile("src/{value}/**");
    let scope = bindings(&[("value", bound)]);
    assert!(pattern.match_path(path, &scope).is_none());
}

#[rstest]
#[case::dot("src/{value}/**", "src/a.b/x.ts", "a.b")]
#[case::empty_discriminating("src/{value}*", "src/a", "")]
fn prebound_values_that_cannot_be_captures_do_not_match(
    #[case] pattern: &str,
    #[case] path: &str,
    #[case] bound: &str,
) {
    let compiled = compile(pattern);
    let scope = bindings(&[("value", bound)]);
    assert!(compiled.match_path(path, &scope).is_none());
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
    assert_eq!(error.span, literal_span());
}

#[test]
fn no_capture_mode_accepts_globs_and_alternations() {
    let pattern = PathPattern::compile(
        "src/{features,shared}/**/*.{ts,tsx}",
        literal_span(),
        CaptureMode::Forbid,
    )
    .expect("pattern should compile without captures");
    assert_eq!(
        pattern.match_path("src/features/a/b.ts", &Bindings::new()),
        Some(Bindings::new())
    );
    assert_eq!(pattern.match_path("src/other/a.ts", &Bindings::new()), None);
}

#[rstest]
#[case::invalid_name("{Name}", invalid_capture("Name"))]
#[case::reserved("{rule}", reserved_capture("rule"))]
#[case::empty_braces("{}", PathPatternErrorKind::EmptyBraces)]
fn no_capture_mode_validates_name_before_mode(
    #[case] pattern: &str,
    #[case] expected: PathPatternErrorKind,
) {
    let error = PathPattern::compile(pattern, literal_span(), CaptureMode::Forbid)
        .expect_err("pattern should be rejected");
    assert_eq!(error.kind, expected);
    assert_eq!(error.span, literal_span());
}

#[rstest]
#[case::escaped_star_question("a\\*b\\?c", "a*b?c", true)]
#[case::escaped_star_is_literal("a\\*b\\?c", "axb?c", false)]
#[case::escaped_question_is_literal("a\\?c", "abc", false)]
#[case::escaped_star_is_literal_alone("a\\*b", "axb", false)]
#[case::escaped_backslash("a\\\\b", r"a\b", true)]
#[case::escaped_braces("a\\{b\\}c", "a{b}c", true)]
#[case::escaped_brackets("a\\[b\\]c", "a[b]c", true)]
#[case::literal_brackets("a[b]c", "a[b]c", true)]
#[case::escaped_quote("a\\\"b", "a\"b", true)]
#[case::escaped_quote_in_alternation("a{\\\"b,c}", "a\"b", true)]
fn escapes_are_interpreted(#[case] pattern: &str, #[case] path: &str, #[case] expected: bool) {
    let expected_bindings = if expected {
        Some(Bindings::new())
    } else {
        None
    };
    assert_eq!(matched(pattern, path), expected_bindings);
}

#[rstest]
#[case::empty("", PathPatternErrorKind::Empty)]
#[case::absolute("/src", PathPatternErrorKind::AbsolutePath)]
#[case::absolute_beats_trailing("/src/", PathPatternErrorKind::AbsolutePath)]
#[case::absolute_double_slash("//", PathPatternErrorKind::AbsolutePath)]
#[case::trailing_slash("src/", PathPatternErrorKind::TrailingSlash)]
#[case::trailing_slash_before_empty_segment("src//", PathPatternErrorKind::TrailingSlash)]
#[case::dot_trailing_slash("./", PathPatternErrorKind::TrailingSlash)]
#[case::empty_segment("src//app.ts", PathPatternErrorKind::EmptySegment)]
#[case::dot_segment(".", PathPatternErrorKind::DotSegment)]
#[case::dot_segment_nested("src/./app.ts", PathPatternErrorKind::DotSegment)]
#[case::dotdot_segment("..", PathPatternErrorKind::DotDotSegment)]
#[case::dotdot_segment_nested("src/../app.ts", PathPatternErrorKind::DotDotSegment)]
#[case::dot_alternative("src/{.,..}/x", PathPatternErrorKind::DotSegment)]
#[case::dotdot_alternative("src/{a,..}", PathPatternErrorKind::DotDotSegment)]
#[case::dot_in_alternation("{.,a}", PathPatternErrorKind::DotSegment)]
#[case::upper_capture("{Feature}", invalid_capture("Feature"))]
#[case::digit_capture("{1name}", invalid_capture("1name"))]
#[case::hyphen_capture("{na-me}", invalid_capture("na-me"))]
#[case::star_capture("{a*b}", invalid_capture("a*b"))]
#[case::slash_capture("{a/b}", invalid_capture("a/b"))]
#[case::unicode_capture("{é}", invalid_capture("é"))]
#[case::mixed_unicode_capture("{aé}", invalid_capture("aé"))]
#[case::mixed_case_capture("{aB}", invalid_capture("aB"))]
#[case::dot_capture("{a.b}", invalid_capture("a.b"))]
#[case::space_capture("{a b}", invalid_capture("a b"))]
#[case::active_reserved_capture("{rule}", reserved_capture("rule"))]
#[case::root_reserved_capture("{program}", reserved_capture("program"))]
#[case::future_reserved_capture("{macro}", reserved_capture("macro"))]
#[case::empty_braces("{}", PathPatternErrorKind::EmptyBraces)]
#[case::empty_alt_left("{,b}", PathPatternErrorKind::EmptyAlternation)]
#[case::empty_alt_right("{a,}", PathPatternErrorKind::EmptyAlternation)]
#[case::empty_alt_both("{,}", PathPatternErrorKind::EmptyAlternation)]
#[case::star_in_alt("{a,*}", PathPatternErrorKind::InvalidAlternation)]
#[case::question_in_alt("{a,?}", PathPatternErrorKind::InvalidAlternation)]
#[case::nested_brace_in_alt("{a,{b}}", PathPatternErrorKind::InvalidAlternation)]
#[case::slash_in_alt("{a,b/c}", PathPatternErrorKind::InvalidAlternation)]
#[case::unclosed_brace("{a,b", PathPatternErrorKind::UnclosedBrace)]
#[case::unclosed_brace_trailing_comma("{a,x", PathPatternErrorKind::UnclosedBrace)]
#[case::unclosed_brace_before_name("{Name", PathPatternErrorKind::UnclosedBrace)]
#[case::unclosed_brace_before_mode("{a", PathPatternErrorKind::UnclosedBrace)]
#[case::trailing_escape_in_brace("{a\\", PathPatternErrorKind::InvalidEscape("\\".to_owned()))]
#[case::unmatched_close("a}", PathPatternErrorKind::UnmatchedBrace)]
#[case::trailing_escape("a\\", PathPatternErrorKind::InvalidEscape("\\".to_owned()))]
#[case::unknown_escape("a\\xb", PathPatternErrorKind::InvalidEscape("\\x".to_owned()))]
#[case::unknown_escape_slash("a\\/b", PathPatternErrorKind::InvalidEscape("\\/".to_owned()))]
#[case::unknown_escape_dot("a\\.b", PathPatternErrorKind::InvalidEscape("\\.".to_owned()))]
#[case::unknown_escape_space("a\\ b", PathPatternErrorKind::InvalidEscape("\\ ".to_owned()))]
#[case::unknown_escape_unicode("a\\éb", PathPatternErrorKind::InvalidEscape("\\é".to_owned()))]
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
    "capture name `rule` is a reserved word"
)]
#[case::capture_not_allowed(
    PathPatternErrorKind::CaptureNotAllowed("feature".to_owned()),
    "capture `{feature}` is not allowed in this path pattern"
)]
#[case::empty_braces(
    PathPatternErrorKind::EmptyBraces,
    "path pattern braces cannot be empty"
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
fn errors_carry_the_literal_span_and_display_message() {
    let span = literal_span();
    let error =
        PathPattern::compile("", span, CaptureMode::Allow).expect_err("empty pattern should fail");
    assert_eq!(error.span, span);
    assert_eq!(error.kind, PathPatternErrorKind::Empty);
    assert_eq!(error.to_string(), "path pattern cannot be empty");
}

#[rstest]
#[case::empty("")]
#[case::root_dot(".")]
#[case::absolute("/src/app.ts")]
#[case::only_slash("/")]
#[case::trailing("src/app.ts/")]
#[case::double_slash("src//app.ts")]
#[case::trailing_double_slash("src//")]
#[case::leading_dot_slash("./src/app.ts")]
#[case::dot_segment("src/./app.ts")]
#[case::trailing_dot_segment("src/.")]
#[case::dotdot_segment("src/../app.ts")]
#[case::trailing_dotdot_segment("src/..")]
#[case::dotdot("..")]
fn non_normalized_paths_never_match(#[case] path: &str) {
    let pattern = compile("**");
    assert!(
        pattern.match_path(path, &Bindings::new()).is_none(),
        "path: {path:?}"
    );
}

#[test]
fn literal_patterns_reject_non_normalized_paths() {
    let pattern = compile("AGENTS.md");
    assert!(
        pattern
            .match_path("./AGENTS.md", &Bindings::new())
            .is_none()
    );
    assert!(pattern.match_path("AGENTS.md/", &Bindings::new()).is_none());
    assert_eq!(
        pattern.match_path("AGENTS.md", &Bindings::new()),
        Some(Bindings::new())
    );
}

#[test]
fn literal_special_characters_and_dots_are_supported() {
    assert_eq!(matched(".gitignore", ".gitignore"), Some(Bindings::new()));
    assert_eq!(matched("**/.env", "config/.env"), Some(Bindings::new()));
    assert_eq!(matched("a b/c d.txt", "a b/c d.txt"), Some(Bindings::new()));
    assert_eq!(matched("...", "..."), Some(Bindings::new()));
    assert_eq!(matched("a..b", "a..b"), Some(Bindings::new()));
    assert_eq!(matched(r"a\\b", r"a\b"), Some(Bindings::new()));
    // A backslash is an ordinary character within a segment, not a separator.
    assert_eq!(matched("**/*.rs", r"src\app.rs"), Some(Bindings::new()));
}

#[test]
fn capture_free_patterns_return_empty_bindings_and_ignore_scope() {
    let scope = bindings(&[("unused", "x")]);
    let pattern = compile("src/**");
    assert_eq!(pattern.match_path("src/a", &scope), Some(Bindings::new()));
    let concrete = compile("AGENTS.md");
    assert_eq!(
        concrete.match_path("AGENTS.md", &scope),
        Some(Bindings::new())
    );
}

#[test]
fn matching_is_deterministic() {
    let pattern = compile("**/*.{ts,tsx}");
    let first = pattern.match_path("src/a.ts", &Bindings::new());
    let second = pattern.match_path("src/a.ts", &Bindings::new());
    assert_eq!(first, Some(Bindings::new()));
    assert_eq!(first, second);
}
