use rstest::rstest;

use crate::features::tokenizer::error::{LexError, LexErrorKind, Unterminated};
use crate::features::tokenizer::token::{LexMode, SnippetLanguage, Token, TokenKind};
use crate::features::tokenizer::tokenize;
use crate::shared::span::{Position, Span};

fn tokens(source: &str, mode: LexMode) -> Vec<Token> {
    tokenize(source, mode).expect("source should tokenize")
}

fn kinds(source: &str, mode: LexMode) -> Vec<TokenKind> {
    let mut tokens = tokens(source, mode);
    let last = tokens.pop().expect("token stream is not empty");
    assert!(
        matches!(last.kind, TokenKind::Eof),
        "expected Eof, got {:?}",
        last.kind
    );
    tokens.into_iter().map(|token| token.kind).collect()
}

fn lex_error(source: &str, mode: LexMode) -> LexError {
    tokenize(source, mode).expect_err("source should fail to tokenize")
}

fn ident(name: &str) -> TokenKind {
    TokenKind::Ident(name.to_owned())
}

fn string(value: &str) -> TokenKind {
    TokenKind::String(value.to_owned())
}

fn snippet(text: &str) -> TokenKind {
    TokenKind::Snippet(text.to_owned())
}

fn language_snippet(language: SnippetLanguage, text: &str) -> TokenKind {
    TokenKind::LanguageSnippet {
        language,
        text: text.to_owned(),
    }
}

fn regex(text: &str) -> TokenKind {
    TokenKind::Regex(text.to_owned())
}

fn path_pattern(text: &str) -> TokenKind {
    TokenKind::PathPattern(text.to_owned())
}

fn jsonpath(text: &str) -> TokenKind {
    TokenKind::JsonPath(text.to_owned())
}

fn xpath(text: &str) -> TokenKind {
    TokenKind::XPath(text.to_owned())
}

fn raw_text(value: &str) -> TokenKind {
    TokenKind::Text(value.to_owned())
}

fn param(name: &str) -> TokenKind {
    TokenKind::Param(name.to_owned())
}

fn metavar(name: &str) -> TokenKind {
    TokenKind::Metavar(name.to_owned())
}

fn number(text: &str) -> TokenKind {
    TokenKind::Number(text.to_owned())
}

#[rstest]
#[case(
    "(){}[],.",
    vec![
        TokenKind::LParen,
        TokenKind::RParen,
        TokenKind::LBrace,
        TokenKind::RBrace,
        TokenKind::LBracket,
        TokenKind::RBracket,
        TokenKind::Comma,
        TokenKind::Dot,
    ]
)]
#[case(
    "= => <: += ! -",
    vec![
        TokenKind::Eq,
        TokenKind::FatArrow,
        TokenKind::MatchOp,
        TokenKind::PlusEq,
        TokenKind::Bang,
        TokenKind::Minus,
    ]
)]
#[case(
    "a==>b",
    vec![
        ident("a"),
        TokenKind::Eq,
        TokenKind::FatArrow,
        ident("b"),
    ]
)]
#[case("a+=b", vec![ident("a"), TokenKind::PlusEq, ident("b")])]
#[case("a<:b", vec![ident("a"), TokenKind::MatchOp, ident("b")])]
fn lexes_punctuation_and_operators(#[case] source: &str, #[case] expected: Vec<TokenKind>) {
    assert_eq!(kinds(source, LexMode::Rule), expected);
}

#[rstest]
#[case("foo _bar Baz123", vec![ident("foo"), ident("_bar"), ident("Baz123")])]
#[case(
    "Rule WHERE Pattern",
    vec![ident("Rule"), ident("WHERE"), ident("Pattern")]
)]
#[case(
    "rule pattern null true",
    vec![ident("rule"), ident("pattern"), ident("null"), ident("true")]
)]
#[case("rust", vec![ident("rust")])]
#[case("rust \"x\"", vec![ident("rust"), string("x")])]
#[case("rust\"x\"", vec![language_snippet(SnippetLanguage::Rust, "x")])]
#[case(
    "typescript\"a\"",
    vec![language_snippet(SnippetLanguage::TypeScript, "a")]
)]
#[case(
    "javascript\"a\"",
    vec![language_snippet(SnippetLanguage::JavaScript, "a")]
)]
#[case("json\"a\"", vec![ident("json"), string("a")])]
#[case("pattern\"x\"", vec![ident("pattern"), string("x")])]
fn lexes_identifiers_and_language_snippets(#[case] source: &str, #[case] expected: Vec<TokenKind>) {
    assert_eq!(kinds(source, LexMode::Rule), expected);
}

#[rstest]
#[case("0 42 007 3.14", vec![number("0"), number("42"), number("007"), number("3.14")])]
#[case(
    "1..2 .5",
    vec![
        number("1"),
        TokenKind::Dot,
        TokenKind::Dot,
        number("2"),
        TokenKind::Dot,
        number("5"),
    ]
)]
fn lexes_numbers(#[case] source: &str, #[case] expected: Vec<TokenKind>) {
    assert_eq!(kinds(source, LexMode::Rule), expected);
}

#[rstest]
#[case(r#""hello""#, "hello")]
#[case(r#""""#, "")]
#[case(r#""a\nb\tc\r\0\\\"""#, "a\nb\tc\r\0\\\"")]
#[case(r#""\u{41}\u{1F600}\u{0}""#, "A😀\0")]
#[case("\"héllo\"", "héllo")]
fn lexes_string_literals(#[case] source: &str, #[case] expected: &str) {
    assert_eq!(kinds(source, LexMode::Rule), vec![string(expected)]);
}

#[rstest]
#[case(r"`a + b`", "a + b")]
#[case("`line1\nline2`", "line1\nline2")]
#[case(r"`console.log($message)`", "console.log($message)")]
#[case(r"`a \` b \$ c \\ d \n`", "a ` b $ c \\ d \\n")]
fn lexes_snippets(#[case] source: &str, #[case] expected: &str) {
    assert_eq!(kinds(source, LexMode::Rule), vec![snippet(expected)]);
}

#[rstest]
#[case(r#"rust"fn main() {}""#, SnippetLanguage::Rust, "fn main() {}")]
#[case(
    r#"typescript"console.log($m)""#,
    SnippetLanguage::TypeScript,
    "console.log($m)"
)]
#[case(
    r#"javascript"a \"b\" \$x \\ c""#,
    SnippetLanguage::JavaScript,
    "a \"b\" $x \\ c"
)]
#[case(r#"rust"a \n b""#, SnippetLanguage::Rust, "a \\n b")]
fn lexes_language_snippets(
    #[case] source: &str,
    #[case] language: SnippetLanguage,
    #[case] expected: &str,
) {
    assert_eq!(
        kinds(source, LexMode::Rule),
        vec![language_snippet(language, expected)]
    );
}

#[rstest]
#[case(r#"r"^a.*$""#, regex("^a.*$"))]
#[case(r#"r"a\"b""#, regex("a\"b"))]
#[case(r#"r"a\db""#, regex("a\\db"))]
#[case(
    r#"p"src/features/{feature}/**""#,
    path_pattern("src/features/{feature}/**")
)]
#[case(r#"p"a\*b\?c""#, path_pattern("a\\*b\\?c"))]
#[case(
    r#"jp"$.paths.*[?(@property == 'get')]""#,
    jsonpath("$.paths.*[?(@property == 'get')]")
)]
#[case(r#"xp"//img[@alt]""#, xpath("//img[@alt]"))]
#[case(r#"jp"a\"b""#, jsonpath("a\"b"))]
#[case(r#"xp"a\wb""#, xpath("a\\wb"))]
fn lexes_regex_path_and_selector_literals(#[case] source: &str, #[case] expected: TokenKind) {
    assert_eq!(kinds(source, LexMode::Rule), vec![expected]);
}

#[rstest]
#[case("$x", vec![metavar("x")])]
#[case("${x}", vec![metavar("x")])]
#[case("${x}Class", vec![metavar("x"), ident("Class")])]
#[case("$_", vec![TokenKind::AnonMetavar])]
#[case("$...", vec![TokenKind::SpreadMetavar])]
#[case("$_foo", vec![metavar("_foo")])]
#[case(
    "$program $document $filename",
    vec![metavar("program"), metavar("document"), metavar("filename")]
)]
#[case("$...rest", vec![TokenKind::SpreadMetavar, ident("rest")])]
fn lexes_metavariables(#[case] source: &str, #[case] expected: Vec<TokenKind>) {
    assert_eq!(kinds(source, LexMode::Rule), expected);
}

#[rstest]
#[case("a // line\nb", vec![ident("a"), ident("b")])]
#[case("a /* block \n comment */ b", vec![ident("a"), ident("b")])]
#[case("/// doc comment\na", vec![ident("a")])]
#[case("a//one\n//two\nb", vec![ident("a"), ident("b")])]
fn skips_trivia(#[case] source: &str, #[case] expected: Vec<TokenKind>) {
    assert_eq!(kinds(source, LexMode::Rule), expected);
}

#[rstest]
#[case("\"\"\"hello\"\"\"", "hello")]
#[case("'''hello'''", "hello")]
#[case("\"\"\"\nline1\nline2\"\"\"", "line1\nline2")]
#[case("\"\"\"line1\n\"\"\"", "line1\n")]
#[case("'''a \"b\" c'''", "a \"b\" c")]
#[case("\"\"\"a ''' b\"\"\"", "a ''' b")]
#[case("\"\"\"\n\"\"\"", "")]
fn lexes_raw_text_tokens(#[case] source: &str, #[case] expected: &str) {
    assert_eq!(kinds(source, LexMode::Test), vec![raw_text(expected)]);
}

#[rstest]
#[case("@{name}", "name")]
#[case("@{row_1}", "row_1")]
#[case("@{_x}", "_x")]
#[allow(clippy::literal_string_with_formatting_args)]
fn lexes_placeholders(#[case] source: &str, #[case] name: &str) {
    assert_eq!(kinds(source, LexMode::Test), vec![param(name)]);
}

#[rstest]
#[case("$1")]
#[case("$")]
#[case("${}")]
#[case("${_}")]
#[case("${x")]
#[case("$.")]
fn rejects_invalid_metavariables(#[case] source: &str) {
    assert!(matches!(
        lex_error(source, LexMode::Rule).kind,
        LexErrorKind::InvalidMetavar(_)
    ));
}

#[rstest]
#[case(r#""\q""#, "\\q")]
#[case(r#""\x41""#, "\\x")]
#[case(r#"p"\d""#, "\\d")]
fn rejects_invalid_escapes(#[case] source: &str, #[case] expected_raw: &str) {
    let error = lex_error(source, LexMode::Rule);
    assert_eq!(
        error.kind,
        LexErrorKind::InvalidEscape(expected_raw.to_owned())
    );
}

#[rstest]
#[case(r#""\u{}""#)]
#[case(r#""\u{110000}""#)]
#[case(r#""\u{D800}""#)]
#[case(r#""\u{1234567}""#)]
#[case(r#""\u{41""#)]
#[case(r#""\uX""#)]
fn rejects_invalid_unicode_escapes(#[case] source: &str) {
    assert!(matches!(
        lex_error(source, LexMode::Rule).kind,
        LexErrorKind::InvalidUnicodeEscape(_)
    ));
}

#[rstest]
#[case("\"open", Unterminated::String)]
#[case("`open", Unterminated::Snippet)]
#[case(r#"rust"open"#, Unterminated::LanguageSnippet)]
#[case(r#"r"open"#, Unterminated::Regex)]
#[case(r#"p"open"#, Unterminated::PathPattern)]
#[case(r#"jp"open"#, Unterminated::JsonPath)]
#[case(r#"xp"open"#, Unterminated::XPath)]
#[case("/* open", Unterminated::BlockComment)]
#[case("\"a\\", Unterminated::String)]
fn reports_unterminated_literals(#[case] source: &str, #[case] what: Unterminated) {
    assert_eq!(
        lex_error(source, LexMode::Rule).kind,
        LexErrorKind::Unterminated(what)
    );
}

#[rstest]
#[case("\"\"\"open")]
#[case("'''open")]
fn reports_unterminated_text(#[case] source: &str) {
    assert_eq!(
        lex_error(source, LexMode::Test).kind,
        LexErrorKind::Unterminated(Unterminated::Text)
    );
}

#[rstest]
#[case("'x'")]
#[case("'")]
fn rejects_stray_single_quotes_in_test_mode(#[case] source: &str) {
    assert_eq!(
        lex_error(source, LexMode::Test).kind,
        LexErrorKind::InvalidTextDelimiter
    );
}

#[rstest]
#[case("@{")]
#[case("@{}")]
#[case("@{1x}")]
#[case("@{name")]
#[case("@{rule}")]
#[case("@{fix}")]
#[case("@name")]
#[case("@")]
fn rejects_invalid_placeholders(#[case] source: &str) {
    assert!(matches!(
        lex_error(source, LexMode::Test).kind,
        LexErrorKind::InvalidPlaceholder(_)
    ));
}

#[rstest]
#[case(";")]
#[case(":")]
#[case("?")]
#[case("|")]
#[case("&")]
#[case("#")]
#[case("~")]
#[case("%")]
#[case(">")]
#[case("\\")]
#[case("/")]
#[case("+")]
#[case("<")]
#[case("@")]
#[case("'")]
fn rejects_reserved_characters_in_rule_mode(#[case] source: &str) {
    let ch = source.chars().next().expect("case is non-empty");
    assert_eq!(
        lex_error(source, LexMode::Rule).kind,
        LexErrorKind::ReservedCharacter(ch)
    );
}

#[rstest]
#[case("*", '*')]
#[case("é", 'é')]
fn rejects_unexpected_characters(#[case] source: &str, #[case] ch: char) {
    assert_eq!(
        lex_error(source, LexMode::Rule).kind,
        LexErrorKind::UnexpectedCharacter(ch)
    );
}

#[rstest]
#[case("\"a\nb\"")]
#[case("\"a\rb\"")]
#[case("r\"a\nb\"")]
#[case("jp\"a\nb\"")]
#[case("xp\"a\nb\"")]
#[case("p\"a\nb\"")]
#[case("rust\"a\nb\"")]
#[case("\"a\\\nb\"")]
fn rejects_raw_newlines_in_single_line_literals(#[case] source: &str) {
    assert_eq!(
        lex_error(source, LexMode::Rule).kind,
        LexErrorKind::NewlineInLiteral
    );
}

#[test]
fn treats_carriage_return_as_whitespace_in_rule_mode() {
    let tokens = tokens("a\r\nb", LexMode::Rule);
    assert_eq!(tokens[0].kind, ident("a"));
    assert_eq!(tokens[1].kind, ident("b"));
    assert_eq!(tokens[1].span.start, Position::new(3, 2, 1));
}

#[rstest]
#[case("a\r\nb")]
#[case("// comment\r\n")]
#[case("\"\"\"a\rb\"\"\"")]
fn rejects_carriage_returns_in_test_mode(#[case] source: &str) {
    assert_eq!(
        lex_error(source, LexMode::Test).kind,
        LexErrorKind::CarriageReturnInTestFile
    );
}

#[test]
fn tracks_positions_and_offsets() {
    let tokens = tokens("a\n  b", LexMode::Rule);
    assert_eq!(tokens.len(), 3);
    assert_eq!(
        tokens[0].span,
        Span::new(Position::new(0, 1, 1), Position::new(1, 1, 2))
    );
    assert_eq!(
        tokens[1].span,
        Span::new(Position::new(4, 2, 3), Position::new(5, 2, 4))
    );
    assert_eq!(tokens[2].kind, TokenKind::Eof);
    assert_eq!(
        tokens[2].span,
        Span::new(Position::new(5, 2, 4), Position::new(5, 2, 4))
    );
}

#[test]
fn counts_columns_in_unicode_scalar_values() {
    let tokens = tokens("\"é\" x", LexMode::Rule);
    assert_eq!(
        tokens[0].span,
        Span::new(Position::new(0, 1, 1), Position::new(4, 1, 4))
    );
    assert_eq!(
        tokens[1].span,
        Span::new(Position::new(5, 1, 5), Position::new(6, 1, 6))
    );
}

#[test]
fn error_spans_point_at_offending_text() {
    let error = lex_error("\"abc", LexMode::Rule);
    assert_eq!(error.kind, LexErrorKind::Unterminated(Unterminated::String));
    assert_eq!(
        error.span,
        Span::new(Position::new(0, 1, 1), Position::new(4, 1, 5))
    );

    let error = lex_error(r#""\q""#, LexMode::Rule);
    assert_eq!(
        error.span,
        Span::new(Position::new(1, 1, 2), Position::new(3, 1, 4))
    );

    let error = lex_error("  ;", LexMode::Rule);
    assert_eq!(
        error.span,
        Span::new(Position::new(2, 1, 3), Position::new(3, 1, 4))
    );

    let error = lex_error("a\r\nb", LexMode::Test);
    assert_eq!(error.kind, LexErrorKind::CarriageReturnInTestFile);
    assert_eq!(
        error.span,
        Span::new(Position::new(1, 1, 2), Position::new(2, 1, 3))
    );
}
