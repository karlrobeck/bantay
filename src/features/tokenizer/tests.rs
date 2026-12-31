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

fn slice_of(source: &str, span: Span) -> &str {
    &source[span.start.offset..span.end.offset]
}

fn position_at(source: &str, offset: usize) -> Position {
    let mut line = 1;
    let mut column = 1;
    for (index, ch) in source.char_indices() {
        if index >= offset {
            break;
        }
        if ch == '\n' {
            line += 1;
            column = 1;
        } else {
            column += 1;
        }
    }
    Position::new(offset, line, column)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PayloadKind {
    Escape,
    UnicodeEscape,
    Metavar,
    Placeholder,
}

/// Asserts a payload-carrying lexical error of the exact variant whose payload equals its span.
fn assert_payload_error(source: &str, mode: LexMode, kind: PayloadKind, payload: &str) -> LexError {
    let error = lex_error(source, mode);
    let actual = match (&error.kind, kind) {
        (LexErrorKind::InvalidEscape(raw), PayloadKind::Escape)
        | (LexErrorKind::InvalidUnicodeEscape(raw), PayloadKind::UnicodeEscape)
        | (LexErrorKind::InvalidMetavar(raw), PayloadKind::Metavar)
        | (LexErrorKind::InvalidPlaceholder(raw), PayloadKind::Placeholder) => raw.as_str(),
        other => panic!("expected {kind:?} payload error, got {other:?}"),
    };
    assert_eq!(actual, payload);
    assert_eq!(slice_of(source, error.span), payload);
    assert_eq!(
        error.span.start,
        position_at(source, error.span.start.offset)
    );
    assert_eq!(error.span.end, position_at(source, error.span.end.offset));
    error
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
#[case("", LexMode::Rule)]
#[case("", LexMode::Test)]
fn empty_input_yields_only_eof(#[case] source: &str, #[case] mode: LexMode) {
    let tokens = tokens(source, mode);
    assert_eq!(tokens.len(), 1);
    assert_eq!(tokens[0].kind, TokenKind::Eof);
    assert_eq!(
        tokens[0].span,
        Span::new(Position::new(0, 1, 1), Position::new(0, 1, 1))
    );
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
#[case("yaml\"x\"", "yaml")]
#[case("toml\"x\"", "toml")]
#[case("xml\"x\"", "xml")]
#[case("html\"x\"", "html")]
fn data_and_markup_language_ids_do_not_form_snippets(#[case] source: &str, #[case] word: &str) {
    assert_eq!(kinds(source, LexMode::Rule), vec![ident(word), string("x")]);
}

#[rstest]
#[case("r \"x\"", "r")]
#[case("p \"x\"", "p")]
#[case("jp \"x\"", "jp")]
#[case("xp \"x\"", "xp")]
fn prefix_words_without_immediate_quote_lex_as_identifiers(
    #[case] source: &str,
    #[case] word: &str,
) {
    assert_eq!(kinds(source, LexMode::Rule), vec![ident(word), string("x")]);
}

#[rstest]
#[case("xpx", "xpx")]
#[case("jpeg", "jpeg")]
#[case("parse", "parse")]
#[case("x\"y\"", "x")]
fn x_prefixed_identifiers_fall_back_to_identifiers(#[case] source: &str, #[case] word: &str) {
    let expected = if word == "x" {
        vec![ident(word), string("y")]
    } else {
        vec![ident(word)]
    };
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
#[case(r#""\u{10FFFF}""#, "\u{10FFFF}")]
#[case(r#""\u{00F1}""#, "ñ")]
#[case("\"héllo\"", "héllo")]
fn lexes_string_literals(#[case] source: &str, #[case] expected: &str) {
    assert_eq!(kinds(source, LexMode::Rule), vec![string(expected)]);
}

#[rstest]
#[case(r#""hello""#, "hello")]
#[case(r#""""#, "")]
#[case(r#""a\nb""#, "a\nb")]
fn lexes_string_literals_in_test_mode(#[case] source: &str, #[case] expected: &str) {
    assert_eq!(kinds(source, LexMode::Test), vec![string(expected)]);
}

#[test]
fn lexes_shared_tokens_in_test_mode() {
    assert_eq!(
        kinds("foo 1 \"x\" @{p} ()", LexMode::Test),
        vec![
            ident("foo"),
            number("1"),
            string("x"),
            param("p"),
            TokenKind::LParen,
            TokenKind::RParen,
        ]
    );
}

#[rstest]
#[case(r"`a + b`", "a + b")]
#[case("`line1\nline2`", "line1\nline2")]
#[case(r"`console.log($message)`", "console.log($message)")]
#[case(r"`a \` b \$ c \\ d \n`", r"a \` b \$ c \\ d \n")]
#[case("`a \\\nb`", "a \\\nb")]
#[case("``", "")]
#[case("`$x ${y} $_ $...`", "$x ${y} $_ $...")]
#[case(r"`\$name`", r"\$name")]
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
    r#"a \"b\" \$x \\ c"#
)]
#[case(r#"rust"a \n b""#, SnippetLanguage::Rust, r"a \n b")]
#[case(r#"rust"${name} $_ $...""#, SnippetLanguage::Rust, "${name} $_ $...")]
#[case(r#"rust"\$name""#, SnippetLanguage::Rust, r"\$name")]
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
#[case("`$1`", "$1")]
#[case("`$1a`", "$1a")]
#[case("`${_}`", "${_}")]
#[case("`${1}`", "${1}")]
#[case("`${1x}`", "${1x}")]
#[case("`${}`", "${}")]
#[case("`${x`", "${x")]
#[case("`${`", "${")]
#[case("`$`", "$")]
#[case("`$;`", "$")]
#[case("`$..`", "$..")]
#[case(r#"rust"$1""#, "$1")]
#[case(r#"rust"${_}""#, "${_}")]
#[case(r#"rust"${1x}""#, "${1x}")]
#[case(r#"rust"${""#, "${")]
#[case(r#"typescript"$""#, "$")]
fn rejects_invalid_snippet_metavariables(#[case] source: &str, #[case] payload: &str) {
    assert_payload_error(source, LexMode::Rule, PayloadKind::Metavar, payload);
}

#[rstest]
#[case(r#"r"^a.*$""#, regex("^a.*$"))]
#[case(r#"r"a\"b""#, regex("a\"b"))]
#[case(r#"r"a\db""#, regex("a\\db"))]
#[case(r#"r"""#, regex(""))]
#[case(
    r#"p"src/features/{feature}/**""#,
    path_pattern("src/features/{feature}/**")
)]
#[case(r#"p"a\*b\?c""#, path_pattern("a\\*b\\?c"))]
#[case(r#"p"a\"b""#, path_pattern("a\"b"))]
#[case(r#"p"a\\b""#, path_pattern("a\\\\b"))]
#[case(r#"p"a\{b\}c\[d\]e""#, path_pattern("a\\{b\\}c\\[d\\]e"))]
#[case(r#"p"""#, path_pattern(""))]
#[case(
    r#"jp"$.paths.*[?(@property == 'get')]""#,
    jsonpath("$.paths.*[?(@property == 'get')]")
)]
#[case(r#"jp"a\"b""#, jsonpath("a\"b"))]
#[case(r#"jp"""#, jsonpath(""))]
#[case(r#"xp"//img[@alt]""#, xpath("//img[@alt]"))]
#[case(r#"xp"a\wb""#, xpath("a\\wb"))]
#[case(r#"xp"""#, xpath(""))]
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
#[case("a // trailing", vec![ident("a")])]
#[case("a /* x /* y */ b", vec![ident("a"), ident("b")])]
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
#[case("\"\"\"\"\"\"", "")]
#[case("\"\"\"\n  a\n  b\n\"\"\"", "  a\n  b\n")]
#[case("\"\"\"\n\nx\"\"\"", "\nx")]
#[case("\"\"\"a \\n $x @{p}\"\"\"", "a \\n $x @{p}")]
#[case("'''\nline\n'''", "line\n")]
#[case("'''a\nb'''", "a\nb")]
fn lexes_raw_text_tokens(#[case] source: &str, #[case] expected: &str) {
    assert_eq!(kinds(source, LexMode::Test), vec![raw_text(expected)]);
}

#[rstest]
#[case("@{name}", "name")]
#[case("@{row_1}", "row_1")]
#[case("@{_x}", "_x")]
#[case("@{file}", "file")]
#[case("@{test}", "test")]
#[case("@{entries}", "entries")]
#[allow(clippy::literal_string_with_formatting_args)]
fn lexes_placeholders(#[case] source: &str, #[case] name: &str) {
    assert_eq!(kinds(source, LexMode::Test), vec![param(name)]);
}

#[rstest]
#[case("$1", "$1")]
#[case("$1a", "$1a")]
#[case("$", "$")]
#[case("${}", "${}")]
#[case("${1}", "${1}")]
#[case("${1x}", "${1x}")]
#[case("${_}", "${_}")]
#[case("${x", "${x")]
#[case("${", "${")]
#[case("$.", "$.")]
#[case("$..", "$..")]
fn rejects_invalid_metavariables(#[case] source: &str, #[case] payload: &str) {
    assert_payload_error(source, LexMode::Rule, PayloadKind::Metavar, payload);
}

#[rstest]
#[case(r#""\q""#, "\\q")]
#[case(r#""\x41""#, "\\x")]
#[case(r#"p"\d""#, "\\d")]
#[case(r#"p"\n""#, "\\n")]
fn rejects_invalid_escapes(#[case] source: &str, #[case] expected_raw: &str) {
    assert_payload_error(source, LexMode::Rule, PayloadKind::Escape, expected_raw);
}

#[rstest]
#[case(r#""\u{}""#, "\\u{}")]
#[case(r#""\u{110000}""#, "\\u{110000}")]
#[case(r#""\u{D800}""#, "\\u{D800}")]
#[case(r#""\u{1234567}""#, "\\u{1234567}")]
#[case(r#""\u{41""#, "\\u{41")]
#[case(r#""\uX""#, "\\uX")]
#[case(r#""\u""#, "\\u")]
fn rejects_invalid_unicode_escapes(#[case] source: &str, #[case] expected_raw: &str) {
    assert_payload_error(
        source,
        LexMode::Rule,
        PayloadKind::UnicodeEscape,
        expected_raw,
    );
}

#[rstest]
#[case("\"open", Unterminated::String)]
#[case("`open", Unterminated::Snippet)]
#[case("`open\\", Unterminated::Snippet)]
#[case(r#"rust"open"#, Unterminated::LanguageSnippet)]
#[case("rust\"open\\", Unterminated::LanguageSnippet)]
#[case(r#"r"open"#, Unterminated::Regex)]
#[case("r\"open\\", Unterminated::Regex)]
#[case(r#"p"open"#, Unterminated::PathPattern)]
#[case("p\"open\\", Unterminated::PathPattern)]
#[case(r#"jp"open"#, Unterminated::JsonPath)]
#[case("jp\"open\\", Unterminated::JsonPath)]
#[case(r#"xp"open"#, Unterminated::XPath)]
#[case("xp\"open\\", Unterminated::XPath)]
#[case("/* open", Unterminated::BlockComment)]
#[case("\"a\\", Unterminated::String)]
fn reports_unterminated_literals(#[case] source: &str, #[case] what: Unterminated) {
    let error = lex_error(source, LexMode::Rule);
    assert_eq!(error.kind, LexErrorKind::Unterminated(what));
    assert_eq!(error.span.start.offset, 0);
    assert_eq!(error.span.end.offset, source.len());
}

#[rstest]
#[case("\"\"\"open")]
#[case("'''open")]
fn reports_unterminated_text(#[case] source: &str) {
    let error = lex_error(source, LexMode::Test);
    assert_eq!(error.kind, LexErrorKind::Unterminated(Unterminated::Text));
    assert_eq!(error.span.start.offset, 0);
    assert_eq!(error.span.end.offset, source.len());
}

#[rstest]
#[case("'x'")]
#[case("'")]
#[case("''")]
fn rejects_stray_single_quotes_in_test_mode(#[case] source: &str) {
    let error = lex_error(source, LexMode::Test);
    assert_eq!(error.kind, LexErrorKind::InvalidTextDelimiter);
    assert_eq!(slice_of(source, error.span), "'");
}

#[rstest]
#[case("@{", "@{")]
#[case("@{}", "@{}")]
#[case("@{1x}", "@{1x}")]
#[case("@{name", "@{name")]
#[case("@{rule}", "@{rule}")]
#[case("@{fix}", "@{fix}")]
#[case("@name", "@name")]
#[case("@", "@")]
#[case("@-", "@-")]
fn rejects_invalid_placeholders(#[case] source: &str, #[case] payload: &str) {
    assert_payload_error(source, LexMode::Test, PayloadKind::Placeholder, payload);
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
    let error = lex_error(source, LexMode::Rule);
    assert_eq!(error.kind, LexErrorKind::ReservedCharacter(ch));
    assert_eq!(slice_of(source, error.span), source);
    assert_eq!(error.span.start, Position::new(0, 1, 1));
    assert_eq!(error.span.end, Position::new(1, 1, 2));
}

#[rstest]
#[case("*", '*', 1)]
#[case("é", 'é', 2)]
fn rejects_unexpected_characters(#[case] source: &str, #[case] ch: char, #[case] byte_len: usize) {
    let error = lex_error(source, LexMode::Rule);
    assert_eq!(error.kind, LexErrorKind::UnexpectedCharacter(ch));
    assert_eq!(slice_of(source, error.span), source);
    assert_eq!(
        error.span,
        Span::new(Position::new(0, 1, 1), Position::new(byte_len, 1, 2))
    );
}

#[rstest]
#[case("\"a\nb\"", "\n")]
#[case("\"a\rb\"", "\r")]
#[case("r\"a\nb\"", "\n")]
#[case("r\"a\rb\"", "\r")]
#[case("jp\"a\nb\"", "\n")]
#[case("jp\"a\rb\"", "\r")]
#[case("xp\"a\nb\"", "\n")]
#[case("xp\"a\rb\"", "\r")]
#[case("p\"a\nb\"", "\n")]
#[case("p\"a\rb\"", "\r")]
#[case("rust\"a\nb\"", "\n")]
#[case("rust\"a\rb\"", "\r")]
#[case("jp\"a\\\nb\"", "\n")]
#[case("jp\"a\\\rb\"", "\r")]
#[case("xp\"a\\\nb\"", "\n")]
#[case("xp\"a\\\rb\"", "\r")]
#[case("\"a\\\nb\"", "\n")]
#[case("r\"a\\\nb\"", "\n")]
#[case("p\"a\\\nb\"", "\n")]
#[case("rust\"a\\\nb\"", "\n")]
fn rejects_raw_newlines_in_single_line_literals(#[case] source: &str, #[case] newline: &str) {
    let error = lex_error(source, LexMode::Rule);
    assert_eq!(error.kind, LexErrorKind::NewlineInLiteral);
    assert_eq!(slice_of(source, error.span), newline);
}

#[test]
fn treats_carriage_return_as_whitespace_in_rule_mode() {
    let crlf = tokens("a\r\nb", LexMode::Rule);
    assert_eq!(crlf[0].kind, ident("a"));
    assert_eq!(crlf[1].kind, ident("b"));
    assert_eq!(crlf[1].span.start, Position::new(3, 2, 1));

    let bare_cr = tokens("a\rb", LexMode::Rule);
    assert_eq!(bare_cr[0].kind, ident("a"));
    assert_eq!(bare_cr[1].kind, ident("b"));
    assert_eq!(
        bare_cr[0].span,
        Span::new(Position::new(0, 1, 1), Position::new(1, 1, 2))
    );
    assert_eq!(bare_cr[1].span.start, Position::new(2, 1, 3));
}

#[rstest]
#[case("a\r\nb")]
#[case("// comment\r\n")]
#[case("\"\"\"a\rb\"\"\"")]
fn rejects_carriage_returns_in_test_mode(#[case] source: &str) {
    let error = lex_error(source, LexMode::Test);
    assert_eq!(error.kind, LexErrorKind::CarriageReturnInTestFile);
    assert_eq!(slice_of(source, error.span), "\r");
}

#[test]
fn test_mode_carriage_return_span_tracks_lines() {
    let source = "a\nb\r\nc";
    let error = lex_error(source, LexMode::Test);
    assert_eq!(
        error.span,
        Span::new(Position::new(3, 2, 2), Position::new(4, 2, 3))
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
