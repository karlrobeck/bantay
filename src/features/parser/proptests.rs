use proptest::prelude::*;

use crate::features::parser::error::ParseError;
use crate::features::parser::{parse_rule_file, parse_test_file};
use crate::shared::span::Span;

fn leaf_pattern() -> BoxedStrategy<String> {
    prop_oneof![
        Just("`console.log($m)`".to_owned()),
        Just("$x".to_owned()),
        Just("$_".to_owned()),
        Just("$...".to_owned()),
        Just("true".to_owned()),
        Just("false".to_owned()),
        Just("1".to_owned()),
        Just("-1".to_owned()),
        Just("1.5".to_owned()),
        Just("null".to_owned()),
        Just("\"text\"".to_owned()),
        Just("p\"src/**\"".to_owned()),
    ]
    .boxed()
}

fn extra_leaf_pattern() -> BoxedStrategy<String> {
    prop_oneof![
        Just("jp\"$.a\"".to_owned()),
        Just("xp\"//a\"".to_owned()),
        Just("r\"^a.*$\"($a, $b)".to_owned()),
        Just("node(field = $x)".to_owned()),
        Just("program()".to_owned()),
        Just("schema(file = p\"s.json\")".to_owned()),
        Just("range(start_line = 1)".to_owned()),
        Just("[`a`, $x]".to_owned()),
        Just(".".to_owned()),
    ]
    .boxed()
}

fn condition_strategy(depth: u32) -> BoxedStrategy<String> {
    let leaf = prop_oneof![
        Just("$x <: `a`".to_owned()),
        Just("$x = 1".to_owned()),
        Just("$x += \"s\"".to_owned()),
        Just("$x => `b`".to_owned()),
        Just("register_diagnostic(span = $x, message = \"m\")".to_owned()),
        Just("$x <: r\"a\"($y)".to_owned()),
    ]
    .boxed();
    if depth == 0 {
        return leaf;
    }
    prop_oneof![
        leaf,
        condition_strategy(depth - 1).prop_map(|c| format!("! {c}")),
        (condition_strategy(depth - 1), condition_strategy(depth - 1))
            .prop_map(|(a, b)| format!("and {{ {a}, {b} }}")),
        condition_strategy(depth - 1).prop_map(|c| format!("or {{ {c} }}")),
        condition_strategy(depth - 1)
            .prop_map(|c| format!("if ({c}) {{ $y <: `b` }} else {{ $y <: `c` }}")),
        condition_strategy(depth - 1).prop_map(|c| format!("if ({c}) {{ $y <: `b` }}")),
    ]
    .boxed()
}

fn pattern_strategy(depth: u32) -> BoxedStrategy<String> {
    if depth == 0 {
        return base_pattern_strategy(0);
    }
    prop_oneof![
        postfix_pattern_strategy(depth - 1),
        postfix_pattern_strategy(depth - 1).prop_map(|p| format!("{p} => `fix`")),
    ]
    .boxed()
}

fn base_pattern_strategy(depth: u32) -> BoxedStrategy<String> {
    if depth == 0 {
        return prop_oneof![leaf_pattern(), extra_leaf_pattern()].boxed();
    }
    prop_oneof![
        leaf_pattern(),
        extra_leaf_pattern(),
        prefix_pattern_strategy(depth - 1),
        combinator_pattern_strategy(depth - 1),
    ]
    .boxed()
}

fn prefix_pattern_strategy(depth: u32) -> BoxedStrategy<String> {
    prop_oneof![
        pattern_strategy(depth).prop_map(|p| format!("not ({p})")),
        pattern_strategy(depth).prop_map(|p| format!("maybe ({p})")),
        pattern_strategy(depth).prop_map(|p| format!("contains ({p})")),
        pattern_strategy(depth).prop_map(|p| format!("within ({p})")),
        pattern_strategy(depth).prop_map(|p| format!("after ({p})")),
        pattern_strategy(depth).prop_map(|p| format!("before ({p})")),
    ]
    .boxed()
}

fn combinator_pattern_strategy(depth: u32) -> BoxedStrategy<String> {
    prop_oneof![
        (pattern_strategy(depth), pattern_strategy(depth))
            .prop_map(|(a, b)| format!("and {{ {a}, {b} }}")),
        (pattern_strategy(depth), pattern_strategy(depth))
            .prop_map(|(a, b)| format!("or {{ {a}, {b} }}")),
        pattern_strategy(depth).prop_map(|p| format!("any {{ {p} }}")),
        pattern_strategy(depth).prop_map(|p| format!("some {{ {p} }}")),
        pattern_strategy(depth).prop_map(|p| format!("every {{ {p} }}")),
        (
            condition_strategy(depth),
            pattern_strategy(depth),
            pattern_strategy(depth)
        )
            .prop_map(|(c, a, b)| format!("if ({c}) ({a}) else ({b})")),
        pattern_strategy(depth).prop_map(|p| format!("bubble {{ {p} }}")),
        pattern_strategy(depth).prop_map(|p| format!("bubble($x, $y) {{ {p} }}")),
        (pattern_strategy(depth), pattern_strategy(depth))
            .prop_map(|(a, b)| format!("sequential {{ {a}, {b} }}")),
    ]
    .boxed()
}

fn postfix_pattern_strategy(depth: u32) -> BoxedStrategy<String> {
    prop_oneof![
        base_pattern_strategy(depth),
        base_pattern_strategy(depth).prop_map(|p| format!("({p}) as $v")),
        base_pattern_strategy(depth).prop_map(|p| format!("({p}) where {{ $x <: `a` }}")),
        base_pattern_strategy(depth).prop_map(|p| format!("({p}) limit 3")),
    ]
    .boxed()
}

fn optional(p: f64, strategy: impl Strategy<Value = String> + 'static) -> BoxedStrategy<String> {
    prop::option::weighted(p, strategy)
        .prop_map(Option::unwrap_or_default)
        .boxed()
}

fn metadata_strategy() -> BoxedStrategy<String> {
    (
        optional(
            0.6,
            "[a-z]{1,5}".prop_map(|text| format!("title = \"{text}\", ")),
        ),
        optional(
            0.6,
            "[a-z]{1,5}".prop_map(|text| format!("description = \"{text}\", ")),
        ),
        optional(
            0.6,
            prop::sample::select(vec!["error", "warn", "info", "hint"])
                .prop_map(|level| format!("level = \"{level}\", ")),
        ),
        optional(0.6, languages_entry()),
        optional(0.6, tags_entry()),
        optional(
            0.4,
            prop::sample::select(vec!["openapi", "json_schema", "compose", "kubernetes"])
                .prop_map(|profile| format!("profile = {profile}, ")),
        ),
        optional(
            0.4,
            any::<bool>().prop_map(|value| format!("resolve_refs = {value}, ")),
        ),
    )
        .prop_map(
            |(title, description, level, languages, tags, profile, resolve_refs)| {
                format!("{title}{description}{level}{languages}{tags}{profile}{resolve_refs}")
            },
        )
        .boxed()
}

fn languages_entry() -> BoxedStrategy<String> {
    prop::collection::vec(
        prop::sample::select(vec![
            "rust",
            "typescript",
            "javascript",
            "json",
            "yaml",
            "toml",
            "xml",
            "html",
        ]),
        0..3,
    )
    .prop_map(|items| format!("languages = [{}], ", items.join(", ")))
    .boxed()
}

fn tags_entry() -> BoxedStrategy<String> {
    prop::collection::vec("[a-z]{1,4}", 0..3)
        .prop_map(|items| {
            let quoted: Vec<String> = items
                .into_iter()
                .map(|item| format!("\"{item}\""))
                .collect();
            format!("tags = [{}], ", quoted.join(", "))
        })
        .boxed()
}

fn rule_body_strategy(depth: u32) -> BoxedStrategy<String> {
    prop_oneof![
        pattern_strategy(depth).prop_map(|pattern| format!("pattern {pattern}")),
        Just("files p\"src/**\" where { $filename <: p\"src/**\" }".to_owned()),
        Just("layout { require p\"AGENTS.md\" message = \"add\", }".to_owned()),
        Just(
            "dependencies { forbid from p\"a/**\" to p\"b/**\" message = \"no\", allow from p\"a/x\" to p\"b/y\", }"
                .to_owned()
        ),
    ]
    .boxed()
}

fn valid_rule_source(depth: u32) -> BoxedStrategy<(String, String)> {
    (
        "[a-z][a-z0-9_]{0,6}",
        metadata_strategy(),
        rule_body_strategy(depth),
    )
        .prop_map(|(rule_id, metadata, body)| {
            let source = format!("rule {rule_id} {{ {metadata}{body} }}");
            (rule_id, source)
        })
        .boxed()
}

fn test_case_strategy() -> BoxedStrategy<String> {
    prop_oneof![
        "[a-z ]{1,6}".prop_map(|name| format!(
            "valid \"{name}\" {{ path = p\"src/app.ts\", source = \"let x = 1;\", }}"
        )),
        "[a-z ]{1,6}".prop_map(|name| format!(
            "invalid \"{name}\" {{ path = p\"src/app.ts\", source = \"let x = 1;\", diagnostic(message = \"m\", severity = \"warn\", path = p\"src/app.ts\", start_line = 1, start_column = 1, end_line = 1, end_column = 2, fix_kind = \"safe\"), output = \"let y = 1;\", }}"
        )),
        "[a-z ]{1,6}".prop_map(|name| format!(
            "parameterized invalid \"{name}\" {{ parameters {{ row \"first\" {{ argument = \"a\" }}, row \"second\" {{ argument = \"b\", }}, }}, path = p\"src/app.ts\", source = \"\"\"log(@{{argument}});\"\"\", diagnostic(message = \"m\", start_line = 1), output = \"\"\"out(@{{argument}});\"\"\", }}"
        )),
        "[a-z ]{1,6}".prop_map(|name| format!(
            "parameterized valid \"{name}\" {{ fixture = p\"fx.json\", path = p\"src/app.ts\", source = \"x\", diagnostics = 2, }}"
        )),
        "[a-z ]{1,6}".prop_map(|name| format!(
            "invalid \"{name}\" {{ file p\"src/a.ts\" from p\"tests/fixtures/a.ts\", support file p\"schemas/s.json\" = \"\"\"{{}}\"\"\", entries = [p\"src/a.ts\",], output = [file p\"src/a.ts\" = \"\"\"a\"\"\",], diagnostic(path = null, message = \"m\"), }}"
        )),
    ]
    .boxed()
}

fn valid_test_source() -> BoxedStrategy<(String, String)> {
    ("[a-z][a-z0-9_]{0,6}", test_case_strategy())
        .prop_map(|(rule_id, case)| {
            let source = format!("test {rule_id} {{ {case}, }}");
            (rule_id, source)
        })
        .boxed()
}

fn mutated_rule_source() -> BoxedStrategy<String> {
    valid_rule_source(2)
        .prop_flat_map(|(_, source)| {
            let len = source.len();
            (
                Just(source),
                0usize..=len,
                0u8..4,
                prop::sample::select(vec!['{', '}', '`', '"', ',', ';', '$', '@', '\n']),
            )
        })
        .prop_map(|(source, position, operation, injected)| {
            mutate(&source, position, operation, injected)
        })
        .boxed()
}

fn mutate(source: &str, position: usize, operation: u8, injected: char) -> String {
    let mut boundary = position.min(source.len());
    while boundary > 0 && !source.is_char_boundary(boundary) {
        boundary -= 1;
    }
    let tail = &source[boundary..];
    let next_len = tail.chars().next().map_or(0, char::len_utf8);
    match operation {
        0 => {
            let mut mutated = source[..boundary].to_owned();
            mutated.push(injected);
            mutated.push_str(tail);
            mutated
        }
        1 if next_len > 0 => {
            format!("{}{}", &source[..boundary], &tail[next_len..])
        }
        2 => source[..boundary].to_owned(),
        _ if next_len > 0 => {
            format!("{}{injected}{}", &source[..boundary], &tail[next_len..])
        }
        _ => source.to_owned(),
    }
}

fn check_span(source: &str, span: Span) {
    assert!(span.start.offset <= span.end.offset);
    assert!(span.end.offset <= source.len());
    assert!(source.is_char_boundary(span.start.offset));
    assert!(source.is_char_boundary(span.end.offset));
    assert!(span.start.line >= 1);
    assert!(span.start.column >= 1);
    assert!(span.end.line >= 1);
    assert!(span.end.column >= 1);
}

fn check_error(source: &str, error: &ParseError) {
    check_span(source, error.span());
}

fn check_rule_file(source: &str, file: &crate::features::parser::ast::RuleFile) {
    check_span(source, file.span);
    assert_eq!(file.span.start.offset, 0);
    assert_eq!(file.span.end.offset, source.len());
}

fn check_test_file(source: &str, file: &crate::features::parser::test_ast::TestFile) {
    check_span(source, file.span);
    assert_eq!(file.span.start.offset, 0);
    assert_eq!(file.span.end.offset, source.len());
    for case in &file.cases {
        check_span(source, case.span);
    }
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn parses_generated_valid_rule_files((rule_id, source) in valid_rule_source(2)) {
        let file = parse_rule_file(&source).expect("generated rule should parse");
        prop_assert_eq!(&file.rule_id.name, &rule_id);
        check_rule_file(&source, &file);
        let again = parse_rule_file(&source).expect("generated rule should parse twice");
        prop_assert_eq!(&file, &again);
    }

    #[test]
    fn parses_generated_valid_test_files((rule_id, source) in valid_test_source()) {
        let file = parse_test_file(&source).expect("generated test file should parse");
        prop_assert_eq!(&file.rule_id.name, &rule_id);
        check_test_file(&source, &file);
        let again = parse_test_file(&source).expect("generated test file should parse twice");
        prop_assert_eq!(&file, &again);
    }

    #[test]
    fn mutated_rule_sources_never_panic(mutated in mutated_rule_source()) {
        match parse_rule_file(&mutated) {
            Ok(file) => check_span(&mutated, file.span),
            Err(error) => check_error(&mutated, &error),
        }
    }

    #[test]
    fn parsers_are_total_on_arbitrary_text(source in any::<String>()) {
        match parse_rule_file(&source) {
            Ok(file) => check_rule_file(&source, &file),
            Err(error) => check_error(&source, &error),
        }
        match parse_test_file(&source) {
            Ok(file) => check_test_file(&source, &file),
            Err(error) => check_error(&source, &error),
        }
    }
}
