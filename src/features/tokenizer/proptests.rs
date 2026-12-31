use proptest::prelude::*;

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

fn escape_snippet(value: &str) -> String {
    let mut out = String::from("`");
    for ch in value.chars() {
        match ch {
            '`' => out.push_str("\\`"),
            '$' => out.push_str("\\$"),
            '\\' => out.push_str("\\\\"),
            other => out.push(other),
        }
    }
    out.push('`');
    out
}

fn snippet_sample() -> impl Strategy<Value = Sample> {
    snippet_value().prop_map(|value| Sample {
        source: escape_snippet(&value),
        kind: TokenKind::Snippet(value),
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

fn escape_language_snippet(value: &str) -> String {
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
        Sample {
            source: format!(
                "{}\"{}\"",
                language.as_str(),
                escape_language_snippet(&value)
            ),
            kind: TokenKind::LanguageSnippet {
                language,
                text: value,
            },
        }
    })
}

fn path_sample() -> impl Strategy<Value = Sample> {
    "[a-z0-9_./*?{},-]{1,8}".prop_map(|text| Sample {
        source: format!("p\"{text}\""),
        kind: TokenKind::PathPattern(text),
    })
}

fn regex_sample() -> impl Strategy<Value = Sample> {
    "[a-zA-Z0-9 .*+?$()|/_-]{1,8}".prop_map(|text| Sample {
        source: format!("r\"{text}\""),
        kind: TokenKind::Regex(text),
    })
}

fn jsonpath_sample() -> impl Strategy<Value = Sample> {
    "[a-zA-Z0-9 .*@()=:_-]{1,8}".prop_map(|text| Sample {
        source: format!("jp\"{text}\""),
        kind: TokenKind::JsonPath(text),
    })
}

fn xpath_sample() -> impl Strategy<Value = Sample> {
    "[a-zA-Z0-9 .*@()=:_/-]{1,8}".prop_map(|text| Sample {
        source: format!("xp\"{text}\""),
        kind: TokenKind::XPath(text),
    })
}

fn metavar_sample() -> impl Strategy<Value = Sample> {
    "[A-Za-z_][A-Za-z0-9_]{0,4}".prop_map(|word| {
        let name = if word == "_" { "x".to_owned() } else { word };
        Sample {
            source: format!("${name}"),
            kind: TokenKind::Metavar(name),
        }
    })
}

fn braced_metavar_sample() -> impl Strategy<Value = Sample> {
    "[A-Za-z_][A-Za-z0-9_]{0,4}".prop_map(|word| {
        let name = if word == "_" { "x".to_owned() } else { word };
        Sample {
            source: format!("${{{name}}}"),
            kind: TokenKind::Metavar(name),
        }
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

fn sample_strategy() -> impl Strategy<Value = Sample> {
    prop_oneof![
        ident_sample(),
        keyword_sample(),
        number_sample(),
        string_sample(),
        snippet_sample(),
        language_snippet_sample(),
        path_sample(),
        regex_sample(),
        jsonpath_sample(),
        xpath_sample(),
        metavar_sample(),
        braced_metavar_sample(),
        punctuation_sample(),
    ]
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

proptest! {
    #[test]
    fn tokenizes_generated_token_sequences(
        samples in prop::collection::vec(sample_strategy(), 0..8),
        separators in prop::collection::vec(trivia(), 0..8),
        leading in trivia(),
    ) {
        let mut source = leading;
        for (index, sample) in samples.iter().enumerate() {
            source.push_str(&sample.source);
            let separator = separators.get(index).map_or(" ", String::as_str);
            source.push_str(separator);
        }
        let tokens = tokenize(&source, LexMode::Rule)
            .expect("generated token sequence should tokenize");
        let last = tokens.last().expect("token stream is not empty");
        prop_assert!(matches!(last.kind, TokenKind::Eof));
        let actual = &tokens[..tokens.len() - 1];
        prop_assert_eq!(actual.len(), samples.len());
        for (token, sample) in actual.iter().zip(samples.iter()) {
            prop_assert_eq!(&token.kind, &sample.kind);
            let text = &source[token.span.start.offset..token.span.end.offset];
            prop_assert_eq!(text, sample.source.as_str());
        }
        check_token_stream(&source, &tokens);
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
}
