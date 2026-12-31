use proptest::prelude::*;

use crate::features::path_pattern::{Bindings, CaptureMode, PathPattern};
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
            Just("é".to_owned()),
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
            Just("a".to_owned()),
            Just("b".to_owned()),
            Just("é".to_owned()),
            Just("..".to_owned()),
        ],
        0..8,
    )
    .prop_map(|parts| parts.concat())
}

proptest! {
    #[test]
    fn compilation_is_total_on_arbitrary_pattern_text(text in any::<String>()) {
        let span = literal_span();
        let _ = PathPattern::compile(&text, span, CaptureMode::Allow);
        let _ = PathPattern::compile(&text, span, CaptureMode::Forbid);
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
                if let Some(bindings) = first {
                    for value in bindings.values() {
                        prop_assert!(!value.is_empty());
                        prop_assert!(!value.contains('/'));
                        prop_assert!(!value.contains('.'));
                    }
                }
            }
        }
    }
}
