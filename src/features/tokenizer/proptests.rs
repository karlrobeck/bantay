use proptest::prelude::*;

use crate::features::tokenizer::keywords;
use crate::features::tokenizer::token::{LexMode, SnippetLanguage, Token, TokenKind};
use crate::features::tokenizer::tokenize;
use crate::shared::span::Span;

#[derive(Clone, Debug)]
struct Sample {
    source: String,
    kind: TokenKind,
}

fn ident_sample() -> impl Strategy<Value = Sample> {
    "[A-Za-z_][A-Za-z0-9_]{0,5}".prop_map(|word| Sample {
        source: word.clone(),
        kind: TokenKind::Ident(word),
    })
}

fn keyword_sample() -> impl Strategy<Value = Sample> {
    prop::sample::select(vec!["true", "false", "null"]).prop_map(|word| Sample {
        source: word.to_owned(),
        kind: TokenKind::Ident(word.to_owned()),
    })
}

fn number_sample() -> impl Strategy<Value = Sample> {
    "[0-9]{1,3}(\\.[0-9]{1,2})?".prop_map(|text| Sample {
        source: text.clone(),
        kind: TokenKind::Number(text),
    })
}

fn parts(component: impl Strategy<Value = String> + Clone) -> impl Strategy<Value = String> {
    prop::collection::vec(component, 0..5).prop_map(|parts| parts.concat())
}

fn safe_string_value() -> impl Strategy<Value = String> {
    parts(prop_oneof![
        prop::char::range('a', 'z').prop_map(|ch| ch.to_string()),
        Just("\n".to_owned()),
        Just("\r".to_owned()),
        Just("\t".to_owned()),
        Just("\"".to_owned()),
        Just("\\".to_owned()),
        Just("\0".to_owned()),
        Just("é".to_owned()),
    ])
}

fn escape_string(value: &str) -> String {
    let mut out = String::from("\"");
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\0' => out.push_str("\\0"),
            other => out.push(other),
        }
    }
    out.push('"');
    out
}

fn string_sample() -> impl Strategy<Value = Sample> {
    safe_string_value().prop_map(|value| Sample {
        source: escape_string(&value),
        kind: TokenKind::String(value),
    })
}

fn snippet_value() -> impl Strategy<Value = String> {
    parts(prop_oneof![
        prop::char::range('a', 'z').prop_map(|ch| ch.to_string()),
        Just("\n".to_owned()),
        Just("`".to_owned()),
        Just("$".to_owned()),
        Just("\\".to_owned()),
    ])
}

fn escape_snippet_body(value: &str) -> String {
    let mut out = String::new();
    for ch in value.chars() {
        match ch {
            '`' => out.push_str("\\`"),
            '$' => out.push_str("\\$"),
            '\\' => out.push_str("\\\\"),
            other => out.push(other),
        }
    }
    out
}

fn snippet_sample() -> impl Strategy<Value = Sample> {
    snippet_value().prop_map(|value| {
        let body = escape_snippet_body(&value);
        Sample {
            source: format!("`{body}`"),
            kind: TokenKind::Snippet(body),
        }
    })
}

fn snippet_placeholder_sample() -> impl Strategy<Value = Sample> {
    let body = "a $name ${b} $_ $... z";
    Just(Sample {
        source: format!("`{body}`"),
        kind: TokenKind::Snippet(body.to_owned()),
    })
}

fn language_snippet_placeholder_sample() -> impl Strategy<Value = Sample> {
    let body = "log($name, ${other}, $_, $...)";
    Just(Sample {
        source: format!("typescript\"{body}\""),
        kind: TokenKind::LanguageSnippet {
            language: SnippetLanguage::TypeScript,
            text: body.to_owned(),
        },
    })
}

fn language_snippet_value() -> impl Strategy<Value = String> {
    parts(prop_oneof![
        prop::char::range('a', 'z').prop_map(|ch| ch.to_string()),
        Just("\"".to_owned()),
        Just("$".to_owned()),
        Just("\\".to_owned()),
    ])
}

fn escape_language_snippet_body(value: &str) -> String {
    let mut out = String::new();
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '$' => out.push_str("\\$"),
            '\\' => out.push_str("\\\\"),
            other => out.push(other),
        }
    }
    out
}

fn language_snippet_sample() -> impl Strategy<Value = Sample> {
    (0u8..3, language_snippet_value()).prop_map(|(index, value)| {
        let language = match index {
            0 => SnippetLanguage::Rust,
            1 => SnippetLanguage::TypeScript,
            _ => SnippetLanguage::JavaScript,
        };
        let body = escape_language_snippet_body(&value);
        Sample {
            source: format!("{}\"{body}\"", language.as_str()),
            kind: TokenKind::LanguageSnippet {
                language,
                text: body,
            },
        }
    })
}

fn path_sample() -> impl Strategy<Value = Sample> {
    let simple = "[a-z0-9_./*?{},-]{0,8}".prop_map(|text| Sample {
        source: format!("p\"{text}\""),
        kind: TokenKind::PathPattern(text),
    });
    let escaped = prop::sample::select(vec![
        (r#"p"a\"b""#, "a\"b"),
        (r#"p"a\\b""#, "a\\\\b"),
        (r#"p"a\*b""#, "a\\*b"),
        (r#"p"a\?b""#, "a\\?b"),
        (r#"p"a\{b\}""#, "a\\{b\\}"),
        (r#"p"a\[b\]""#, "a\\[b\\]"),
        (r#"p"""#, ""),
    ])
    .prop_map(|(source, text)| Sample {
        source: source.to_owned(),
        kind: TokenKind::PathPattern(text.to_owned()),
    });
    prop_oneof![simple, escaped]
}

fn regex_sample() -> impl Strategy<Value = Sample> {
    let simple = "[a-zA-Z0-9 .*+?$()|/_-]{0,8}".prop_map(|text| Sample {
        source: format!("r\"{text}\""),
        kind: TokenKind::Regex(text),
    });
    let escaped = prop::sample::select(vec![
        (r#"r"a\"b""#, "a\"b"),
        (r#"r"a\db""#, "a\\db"),
        (r#"r"""#, ""),
    ])
    .prop_map(|(source, text)| Sample {
        source: source.to_owned(),
        kind: TokenKind::Regex(text.to_owned()),
    });
    prop_oneof![simple, escaped]
}

fn jsonpath_sample() -> impl Strategy<Value = Sample> {
    let simple = "[a-zA-Z0-9 .*@()=:_-]{0,8}".prop_map(|text| Sample {
        source: format!("jp\"{text}\""),
        kind: TokenKind::JsonPath(text),
    });
    let escaped = prop::sample::select(vec![(r#"jp"a\"b""#, "a\"b"), (r#"jp"a\\b""#, "a\\\\b")])
        .prop_map(|(source, text)| Sample {
            source: source.to_owned(),
            kind: TokenKind::JsonPath(text.to_owned()),
        });
    prop_oneof![simple, escaped]
}

fn xpath_sample() -> impl Strategy<Value = Sample> {
    let simple = "[a-zA-Z0-9 .*@()=:_/-]{0,8}".prop_map(|text| Sample {
        source: format!("xp\"{text}\""),
        kind: TokenKind::XPath(text),
    });
    let escaped = prop::sample::select(vec![(r#"xp"a\"b""#, "a\"b"), (r#"xp"a\wb""#, "a\\wb")])
        .prop_map(|(source, text)| Sample {
            source: source.to_owned(),
            kind: TokenKind::XPath(text.to_owned()),
        });
    prop_oneof![simple, escaped]
}

fn metavar_sample() -> impl Strategy<Value = Sample> {
    "[A-Za-z_][A-Za-z0-9_]{0,4}".prop_map(|word| {
        if word == "_" {
            Sample {
                source: "$_".to_owned(),
                kind: TokenKind::AnonMetavar,
            }
        } else {
            Sample {
                source: format!("${word}"),
                kind: TokenKind::Metavar(word),
            }
        }
    })
}

fn braced_metavar_sample() -> impl Strategy<Value = Sample> {
    "[A-Za-z_][A-Za-z0-9_]{0,4}"
        .prop_filter(
            "anonymous name is not valid in braced metavariables",
            |word| word != "_",
        )
        .prop_map(|word| Sample {
            source: format!("${{{word}}}"),
            kind: TokenKind::Metavar(word),
        })
}

fn spread_metavar_sample() -> impl Strategy<Value = Sample> {
    Just(Sample {
        source: "$...".to_owned(),
        kind: TokenKind::SpreadMetavar,
    })
}

fn punctuation_sample() -> impl Strategy<Value = Sample> {
    prop::sample::select(vec![
        ("(", TokenKind::LParen),
        (")", TokenKind::RParen),
        ("{", TokenKind::LBrace),
        ("}", TokenKind::RBrace),
        ("[", TokenKind::LBracket),
        ("]", TokenKind::RBracket),
        (",", TokenKind::Comma),
        (".", TokenKind::Dot),
        ("=>", TokenKind::FatArrow),
        ("<:", TokenKind::MatchOp),
        ("=", TokenKind::Eq),
        ("+=", TokenKind::PlusEq),
        ("!", TokenKind::Bang),
        ("-", TokenKind::Minus),
    ])
    .prop_map(|(source, kind)| Sample {
        source: source.to_owned(),
        kind,
    })
}

fn text_sample() -> impl Strategy<Value = Sample> {
    let first = prop::char::range('a', 'z').prop_map(|ch| ch.to_string());
    let rest = prop::collection::vec(
        prop_oneof![
            prop::char::range('a', 'z').prop_map(|ch| ch.to_string()),
            Just(" ".to_owned()),
            Just("\n".to_owned()),
            Just("\t".to_owned()),
        ],
        0..5,
    )
    .prop_map(|parts| parts.concat());
    (first, rest).prop_map(|(first, rest)| {
        let value = format!("{first}{rest}");
        Sample {
            source: format!("\"\"\"{value}\"\"\""),
            kind: TokenKind::Text(value),
        }
    })
}

fn param_sample() -> impl Strategy<Value = Sample> {
    "[a-z][a-z0-9_]{0,5}"
        .prop_filter("placeholder names cannot be reserved keywords", |word| {
            !keywords::is_reserved(word)
        })
        .prop_map(|name| Sample {
            source: format!("@{{{name}}}"),
            kind: TokenKind::Param(name),
        })
}

fn sample_strategy() -> impl Strategy<Value = Sample> {
    prop_oneof![
        ident_sample(),
        keyword_sample(),
        number_sample(),
        string_sample(),
        snippet_sample(),
        language_snippet_sample(),
        snippet_placeholder_sample(),
        language_snippet_placeholder_sample(),
        path_sample(),
        regex_sample(),
        jsonpath_sample(),
        xpath_sample(),
        metavar_sample(),
        braced_metavar_sample(),
        spread_metavar_sample(),
        punctuation_sample(),
    ]
}

fn test_sample_strategy() -> impl Strategy<Value = Sample> {
    prop_oneof![sample_strategy(), text_sample(), param_sample()]
}

fn trivia() -> impl Strategy<Value = String> {
    prop_oneof![
        Just(" ".to_owned()),
        Just("  ".to_owned()),
        Just("\n".to_owned()),
        Just("\t".to_owned()),
        Just(" // note\n".to_owned()),
        Just(" /* note */ ".to_owned()),
    ]
}

fn garbage_strategy() -> impl Strategy<Value = String> {
    prop::collection::vec(
        prop_oneof![
            sample_strategy().prop_map(|sample| sample.source),
            Just("$".to_owned()),
            Just("@".to_owned()),
            Just("\\".to_owned()),
            Just("\"".to_owned()),
            Just("`".to_owned()),
            Just("/*".to_owned()),
            Just("*/".to_owned()),
            Just("'".to_owned()),
            Just("\r".to_owned()),
            Just("\n".to_owned()),
            Just("\\u{".to_owned()),
            Just("\\u{110000}".to_owned()),
            any::<char>().prop_map(|ch| ch.to_string()),
        ],
        0..12,
    )
    .prop_map(|pieces| pieces.concat())
}

fn position_at(source: &str, offset: usize) -> (usize, usize) {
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
    (line, column)
}

fn check_span_bounds(source: &str, span: Span) {
    assert!(span.start.offset <= span.end.offset);
    assert!(span.end.offset <= source.len());
    assert!(source.is_char_boundary(span.start.offset));
    assert!(source.is_char_boundary(span.end.offset));
    let (start_line, start_column) = position_at(source, span.start.offset);
    assert_eq!(span.start.line, start_line);
    assert_eq!(span.start.column, start_column);
    let (end_line, end_column) = position_at(source, span.end.offset);
    assert_eq!(span.end.line, end_line);
    assert_eq!(span.end.column, end_column);
}

fn check_token_stream(source: &str, tokens: &[Token]) {
    let last = tokens.last().expect("token stream is not empty");
    assert!(matches!(last.kind, TokenKind::Eof));
    assert_eq!(last.span.start.offset, source.len());
    assert_eq!(last.span.end.offset, source.len());
    let mut previous_end = 0;
    for token in tokens {
        check_span_bounds(source, token.span);
        assert!(previous_end <= token.span.start.offset);
        previous_end = token.span.end.offset;
    }
}

fn check_sequence(source: &str, samples: &[Sample], tokens: &[Token]) {
    let last = tokens.last().expect("token stream is not empty");
    assert!(matches!(last.kind, TokenKind::Eof));
    let actual = &tokens[..tokens.len() - 1];
    assert_eq!(actual.len(), samples.len());
    for (token, sample) in actual.iter().zip(samples.iter()) {
        assert_eq!(token.kind, sample.kind);
        let text = &source[token.span.start.offset..token.span.end.offset];
        assert_eq!(text, sample.source);
    }
    check_token_stream(source, tokens);
}

fn build_sequence(leading: &str, samples: &[Sample], separators: &[String]) -> String {
    let mut source = leading.to_owned();
    for (index, sample) in samples.iter().enumerate() {
        source.push_str(&sample.source);
        let separator = separators.get(index).map_or(" ", String::as_str);
        source.push_str(separator);
    }
    source
}

proptest! {
    #[test]
    fn tokenizes_generated_rule_token_sequences(
        samples in prop::collection::vec(sample_strategy(), 0..8),
        separators in prop::collection::vec(trivia(), 0..8),
        leading in trivia(),
    ) {
        let source = build_sequence(&leading, &samples, &separators);
        let tokens = tokenize(&source, LexMode::Rule)
            .expect("generated rule token sequence should tokenize");
        check_sequence(&source, &samples, &tokens);
    }

    #[test]
    fn tokenizes_generated_test_token_sequences(
        samples in prop::collection::vec(test_sample_strategy(), 0..8),
        separators in prop::collection::vec(trivia(), 0..8),
        leading in trivia(),
    ) {
        let source = build_sequence(&leading, &samples, &separators);
        let tokens = tokenize(&source, LexMode::Test)
            .expect("generated test token sequence should tokenize");
        check_sequence(&source, &samples, &tokens);
    }

    #[test]
    fn tokenizer_is_total_on_arbitrary_text(source in any::<String>()) {
        for mode in [LexMode::Rule, LexMode::Test] {
            match tokenize(&source, mode) {
                Ok(tokens) => check_token_stream(&source, &tokens),
                Err(error) => check_span_bounds(&source, error.span),
            }
        }
    }

    #[test]
    fn tokenizer_is_total_on_structured_garbage(source in garbage_strategy()) {
        for mode in [LexMode::Rule, LexMode::Test] {
            match tokenize(&source, mode) {
                Ok(tokens) => check_token_stream(&source, &tokens),
                Err(error) => check_span_bounds(&source, error.span),
            }
        }
    }
}
