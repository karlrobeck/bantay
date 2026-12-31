use proptest::prelude::*;

use crate::features::path_pattern::error::PathPatternErrorKind;
use crate::features::path_pattern::{Bindings, CaptureMode, PathPattern};
use crate::shared::keywords;
use crate::shared::span::{Position, Span};

fn literal_span() -> Span {
    Span::new(Position::new(0, 1, 1), Position::new(0, 1, 1))
}

fn pattern_text() -> impl Strategy<Value = String> {
    prop::collection::vec(
        prop_oneof![
            Just("/".to_owned()),
            Just("*".to_owned()),
            Just("?".to_owned()),
            Just("{".to_owned()),
            Just("}".to_owned()),
            Just(",".to_owned()),
            Just("\\".to_owned()),
            Just(".".to_owned()),
            Just("a".to_owned()),
            Just("b".to_owned()),
            Just("_".to_owned()),
            Just("1".to_owned()),
            Just(" ".to_owned()),
            Just("é".to_owned()),
            Just("😀".to_owned()),
            Just("[".to_owned()),
            Just("]".to_owned()),
            Just("\\*".to_owned()),
            Just("\"".to_owned()),
            Just("{a,b}".to_owned()),
            Just("{name}".to_owned()),
            Just("**".to_owned()),
        ],
        0..8,
    )
    .prop_map(|parts| parts.concat())
}

fn path_text() -> impl Strategy<Value = String> {
    prop::collection::vec(
        prop_oneof![
            Just("/".to_owned()),
            Just(".".to_owned()),
            Just("..".to_owned()),
            Just("a".to_owned()),
            Just("b".to_owned()),
            Just("é".to_owned()),
            Just("😀".to_owned()),
            Just(" ".to_owned()),
            Just(".env".to_owned()),
            Just("a-b".to_owned()),
        ],
        0..8,
    )
    .prop_map(|parts| parts.concat())
}

fn is_capture_name(name: &str) -> bool {
    let mut chars = name.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_ascii_lowercase() || first == '_') {
        return false;
    }
    chars.all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '_')
}

#[derive(Clone, Debug)]
enum Step {
    Literal(&'static str),
    Star,
    Question,
    Alternation(&'static str, &'static str),
    DoubleStar(u8),
}

fn matching_case() -> impl Strategy<Value = (String, String)> {
    let step = prop_oneof![
        prop::sample::select(vec!["a", "b", "AGENTS.md", "café", "a-b"]).prop_map(Step::Literal),
        Just(Step::Star),
        Just(Step::Question),
        prop::sample::select(vec![
            ("{a,b}", "a"),
            ("{a,b}", "b"),
            ("{é,ñ}", "ñ"),
            ("{ts,tsx}", "tsx"),
        ])
        .prop_map(|(pattern, path)| Step::Alternation(pattern, path)),
        (0u8..3).prop_map(Step::DoubleStar),
    ];
    prop::collection::vec(step, 1..5).prop_map(|steps| {
        let mut pattern_segments: Vec<String> = Vec::new();
        let mut path_segments: Vec<String> = Vec::new();
        for step in steps {
            match step {
                Step::Literal(value) => {
                    pattern_segments.push(value.to_owned());
                    path_segments.push(value.to_owned());
                }
                Step::Star => {
                    pattern_segments.push("a*b".to_owned());
                    path_segments.push("axxb".to_owned());
                }
                Step::Question => {
                    pattern_segments.push("a?c".to_owned());
                    path_segments.push("abc".to_owned());
                }
                Step::Alternation(pattern, path) => {
                    pattern_segments.push(pattern.to_owned());
                    path_segments.push(path.to_owned());
                }
                Step::DoubleStar(count) => {
                    pattern_segments.push("**".to_owned());
                    for _ in 0..count {
                        path_segments.push("x".to_owned());
                    }
                }
            }
        }
        if path_segments.is_empty() {
            path_segments.push("x".to_owned());
        }
        (pattern_segments.join("/"), path_segments.join("/"))
    })
}

proptest! {
    #[test]
    fn compilation_is_total_and_modes_agree(text in any::<String>()) {
        let span = literal_span();
        let allow = PathPattern::compile(&text, span, CaptureMode::Allow);
        let forbid = PathPattern::compile(&text, span, CaptureMode::Forbid);
        match (&allow, &forbid) {
            (Ok(_), Ok(_)) => {}
            (Ok(_), Err(forbid_error)) => {
                prop_assert_eq!(forbid_error.span, span);
                prop_assert!(matches!(
                    &forbid_error.kind,
                    PathPatternErrorKind::CaptureNotAllowed(_)
                ));
            }
            (Err(allow_error), Err(forbid_error)) => {
                prop_assert_eq!(allow_error.span, span);
                prop_assert_eq!(forbid_error.span, span);
                prop_assert_eq!(&allow_error.kind, &forbid_error.kind);
            }
            (Err(_), Ok(_)) => {
                prop_assert!(false, "Forbid compiled a pattern rejected in Allow mode");
            }
        }
    }

    #[test]
    fn matching_is_total_and_bindings_obey_capture_rules(
        pattern in pattern_text(),
        path in path_text(),
    ) {
        let span = literal_span();
        for mode in [CaptureMode::Allow, CaptureMode::Forbid] {
            if let Ok(compiled) = PathPattern::compile(&pattern, span, mode) {
                let first = compiled.match_path(&path, &Bindings::new());
                let second = compiled.match_path(&path, &Bindings::new());
                prop_assert_eq!(&first, &second);
                if let Some(bindings) = &first {
                    if mode == CaptureMode::Forbid {
                        prop_assert!(bindings.is_empty());
                    }
                    for (name, value) in bindings {
                        prop_assert!(!value.is_empty());
                        prop_assert!(!value.contains('/'));
                        prop_assert!(!value.contains('.'));
                        prop_assert!(is_capture_name(name));
                        prop_assert!(!keywords::is_reserved(name));
                    }
                }
            }
        }
    }

    #[test]
    fn generated_patterns_match_their_paths((pattern, path) in matching_case()) {
        let span = literal_span();
        for mode in [CaptureMode::Allow, CaptureMode::Forbid] {
            let compiled = PathPattern::compile(&pattern, span, mode);
            prop_assert!(
                compiled.is_ok(),
                "pattern {:?} should compile in {:?} mode",
                pattern,
                mode
            );
            if let Ok(compiled) = compiled {
                prop_assert_eq!(
                    compiled.match_path(&path, &Bindings::new()),
                    Some(Bindings::new()),
                    "pattern {:?} should match path {:?}",
                    pattern,
                    path
                );
            }
        }
    }

    #[test]
    fn capture_backreference_binds_repeated_segment(value in "[a-z][a-z0-9-]{0,5}") {
        let span = literal_span();
        let name = "value";
        let pattern_text = format!("src/{{{name}}}/{{{name}}}");
        let path = format!("src/{value}/{value}");
        let compiled = PathPattern::compile(&pattern_text, span, CaptureMode::Allow)
            .expect("constant capture pattern should compile");
        let mut expected = Bindings::new();
        expected.insert("value".to_owned(), value);
        prop_assert_eq!(compiled.match_path(&path, &Bindings::new()), Some(expected));

        let forbid = PathPattern::compile(&pattern_text, span, CaptureMode::Forbid);
        prop_assert!(matches!(
            &forbid,
            Err(error)
                if error.span == span
                    && matches!(error.kind, PathPatternErrorKind::CaptureNotAllowed(_))
        ));
    }
}
