//! Property-based tests for the parser.
//!
//! Generators produce grammatically valid sources for the v0.1.0 parser. Semantic validation
//! (language families, keyword identifiers, schema files) is a separate layer, so generated
//! sources are syntax-valid only.

use proptest::prelude::*;

use crate::features::parser::ast::{
    Condition, ConditionKind, Field, MetaEntry, NamedArg, Pattern, PatternKind, RewriteTarget,
    RuleBody, RuleFile, Value, ValueKind,
};
use crate::features::parser::error::ParseError;
use crate::features::parser::test_ast::{
    DiagnosticArg, DiagnosticArgValue, FileContent, ParameterRow, ScalarValue, TemplateInt,
    TemplatePath, TemplateText, TestCase, TestFile, TestItem, TestItemKind,
};
use crate::features::parser::{parse_rule_file, parse_test_file};
use crate::shared::span::Span;

// ---------------------------------------------------------------------------
// Generators
// ---------------------------------------------------------------------------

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
        Just(r#"p"src/**""#.to_owned()),
        Just(r#"jp"$.a""#.to_owned()),
        Just(r#"xp"//a""#.to_owned()),
        Just(r#"r"^a.*$"($a, $b)"#.to_owned()),
        Just("node(field = $x)".to_owned()),
        Just("program()".to_owned()),
        Just(r#"program(name = "x")"#.to_owned()),
        Just(r#"schema(file = p"s.json")"#.to_owned()),
        Just(r#"schema(file = p"s.json", dialect = "2020-12")"#.to_owned()),
        Just("range(start_line = 1)".to_owned()),
        Just("range(start_line = 1,)".to_owned()),
        Just("[`a`, $x]".to_owned()),
        Just(".".to_owned()),
        Just(r#"rust"eval($code)""#.to_owned()),
    ]
    .boxed()
}

fn rewrite_target_strategy() -> BoxedStrategy<String> {
    prop::sample::select(vec!["`fix`", "$replacement", "."])
        .prop_map(str::to_owned)
        .boxed()
}

fn condition_strategy(depth: u32) -> BoxedStrategy<String> {
    let leaf = prop_oneof![
        Just("$x <: `a`".to_owned()),
        Just("$x = 1".to_owned()),
        Just("$x += \"s\"".to_owned()),
        Just("$x => `b`".to_owned()),
        Just("$x => .".to_owned()),
        Just("$x => $y".to_owned()),
        Just("register_diagnostic(span = $x, message = \"m\")".to_owned()),
        Just("register_diagnostic()".to_owned()),
        Just(
            "register_diagnostic(span = $x, message = \"m\", severity = \"warn\", fix_kind = \"safe\")"
                .to_owned()
        ),
        Just("$x <: r\"a\"($y)".to_owned()),
        Just("$x = [1, \"s\", p\"a/**\", true, null]".to_owned()),
        Just("$x = $list[-1]".to_owned()),
        Just("$x = 1.5".to_owned()),
        Just("$x = -2".to_owned()),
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
        (condition_strategy(depth - 1), condition_strategy(depth - 1))
            .prop_map(|(a, b)| format!("and {{ {a}, {b}, }}")),
        condition_strategy(depth - 1).prop_map(|c| format!("or {{ {c} }}")),
        condition_strategy(depth - 1)
            .prop_map(|c| format!("if ({c}) {{ $y <: `b` }} else {{ $y <: `c` }}")),
        condition_strategy(depth - 1).prop_map(|c| format!("if ({c}) {{ $y <: `b`, }}")),
    ]
    .boxed()
}

fn pattern_strategy(depth: u32) -> BoxedStrategy<String> {
    if depth == 0 {
        return base_pattern_strategy(0);
    }
    prop_oneof![
        postfix_pattern_strategy(depth - 1),
        (
            postfix_pattern_strategy(depth - 1),
            rewrite_target_strategy()
        )
            .prop_map(|(pattern, target)| format!("{pattern} => {target}")),
    ]
    .boxed()
}

fn base_pattern_strategy(depth: u32) -> BoxedStrategy<String> {
    if depth == 0 {
        return leaf_pattern();
    }
    prop_oneof![
        leaf_pattern(),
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
        base_pattern_strategy(depth).prop_map(|p| format!("({p}) where {{ $x <: `a`, }}")),
        base_pattern_strategy(depth).prop_map(|p| format!("({p}) limit 3")),
    ]
    .boxed()
}

fn optional_entry(
    probability: f64,
    key: &'static str,
    content: impl Strategy<Value = String> + 'static,
) -> BoxedStrategy<(Option<&'static str>, String)> {
    prop::option::weighted(probability, content)
        .prop_map(move |value| {
            value.map_or_else(
                || (None, String::new()),
                |text| (Some(key), format!("{key} = {text}, ")),
            )
        })
        .boxed()
}

fn metadata_strategy() -> BoxedStrategy<(Vec<&'static str>, String)> {
    (
        optional_entry(
            0.6,
            "title",
            "[a-z]{1,5}".prop_map(|text| format!("\"{text}\"")),
        ),
        optional_entry(
            0.6,
            "description",
            "[a-z]{1,5}".prop_map(|text| format!("\"{text}\"")),
        ),
        optional_entry(
            0.6,
            "level",
            prop::sample::select(vec!["error", "warn", "info", "hint"])
                .prop_map(|level| format!("\"{level}\"")),
        ),
        optional_entry(0.6, "languages", languages_entry()),
        optional_entry(0.6, "tags", tags_entry()),
        optional_entry(
            0.4,
            "profile",
            prop::sample::select(vec!["openapi", "json_schema", "compose", "kubernetes"])
                .prop_map(str::to_owned),
        ),
        optional_entry(
            0.4,
            "resolve_refs",
            any::<bool>().prop_map(|value| value.to_string()),
        ),
    )
        .prop_map(|entries| {
            let mut keys = Vec::new();
            let mut source = String::new();
            let mut push = |(key, text): (Option<&'static str>, String)| {
                if let Some(key) = key {
                    keys.push(key);
                }
                source.push_str(&text);
            };
            push(entries.0);
            push(entries.1);
            push(entries.2);
            push(entries.3);
            push(entries.4);
            push(entries.5);
            push(entries.6);
            (keys, source)
        })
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
    .prop_map(|items| format!("[{}]", items.join(", ")))
    .boxed()
}

fn tags_entry() -> BoxedStrategy<String> {
    prop::collection::vec("[a-z]{1,4}", 0..3)
        .prop_map(|items| {
            let quoted: Vec<String> = items
                .into_iter()
                .map(|item| format!("\"{item}\""))
                .collect();
            format!("[{}]", quoted.join(", "))
        })
        .boxed()
}

fn rule_body_strategy(depth: u32) -> BoxedStrategy<(&'static str, String)> {
    prop_oneof![
        pattern_strategy(depth).prop_map(|pattern| ("pattern", format!("pattern {pattern}"))),
        Just((
            "files",
            "files p\"src/**\" where { $filename <: p\"src/**\" }".to_owned()
        )),
        Just((
            "layout",
            "layout { require p\"AGENTS.md\" message = \"add\", }".to_owned()
        )),
        Just((
            "dependencies",
            "dependencies { forbid from p\"a/**\" to p\"b/**\" message = \"no\", allow from p\"a/x\" to p\"b/y\", }"
                .to_owned()
        )),
    ]
    .boxed()
}

fn valid_rule_id() -> impl Strategy<Value = String> {
    "[a-z][a-z0-9_]{0,5}".prop_map(|word| format!("r_{word}"))
}

fn valid_rule_source(
    depth: u32,
) -> BoxedStrategy<(String, Vec<&'static str>, &'static str, String)> {
    (
        valid_rule_id(),
        metadata_strategy(),
        rule_body_strategy(depth),
    )
        .prop_map(|(rule_id, (keys, metadata), (body_kind, body))| {
            let source = format!("rule {rule_id} {{ {metadata}{body} }}");
            (rule_id, keys, body_kind, source)
        })
        .boxed()
}

fn test_case_strategy() -> BoxedStrategy<(bool, String)> {
    prop_oneof![
        "[a-z ]{1,6}".prop_map(|name| (false, format!(
            "valid \"{name}\" {{ path = p\"src/app.ts\", source = \"let x = 1;\", }}"
        ))),
        "[a-z ]{1,6}".prop_map(|name| (false, format!(
            "invalid \"{name}\" {{ path = p\"src/app.ts\", source = \"let x = 1;\", diagnostic(message = \"m\", severity = \"warn\", path = p\"src/app.ts\", start_line = 1, start_column = 1, end_line = 1, end_column = 2, fix_kind = \"safe\",), output = \"let y = 1;\", }}"
        ))),
        "[a-z ]{1,6}".prop_map(|name| (true, format!(
            "parameterized invalid \"{name}\" {{ parameters {{ row \"first\" {{ a = \"s\", b = 91, c = true, d = -1.5, }}, row \"second\" {{ a = \"\"\"t\"\"\", }}, }}, path = @{{p}}, source = \"\"\"log(@{{argument}});\"\"\", diagnostics = @{{n}}, diagnostic(message = @{{m}}, severity = \"warn\", path = null, start_line = @{{l}}, fix_kind = \"safe\",), output = [file @{{f}} = @{{t}},], }}"
        ))),
        "[a-z ]{1,6}".prop_map(|name| (true, format!(
            "parameterized valid \"{name}\" {{ fixture = p\"fx.json\", path = p\"src/app.ts\", source = \"x\", diagnostics = 1, }}"
        ))),
        "[a-z ]{1,6}".prop_map(|name| (false, format!(
            "invalid \"{name}\" {{ file p\"src/a.ts\" from p\"tests/fixtures/a.ts\", support file p\"schemas/s.json\" = \"\"\"{{}}\"\"\", entries = [p\"src/a.ts\",], output = [file p\"src/a.ts\" = \"\"\"a\"\"\",], diagnostic(path = null, message = \"m\"), }}"
        ))),
        "[a-z ]{1,6}".prop_map(|name| (false, format!(
            "valid \"{name}\" {{ language = typescript, path = p\"src/app.ts\", file p\"src/a.ts\" = \"\"\"a\"\"\", support file p\"schemas/s.json\" from p\"fixtures/s.json\", entries = [p\"src/a.ts\", @{{e}}], diagnostics = @{{n}}, }}"
        ))),
    ]
    .boxed()
}

fn valid_test_source() -> BoxedStrategy<(String, Vec<bool>, String)> {
    (
        valid_rule_id(),
        prop::collection::vec(test_case_strategy(), 1..3),
    )
        .prop_map(|(rule_id, cases)| {
            let flags: Vec<bool> = cases
                .iter()
                .map(|(parameterized, _)| *parameterized)
                .collect();
            let cases_source: Vec<&str> = cases.iter().map(|(_, case)| case.as_str()).collect();
            let source = format!("test {rule_id} {{ {}, }}", cases_source.join(", "));
            (rule_id, flags, source)
        })
        .boxed()
}

fn mutated_rule_source() -> BoxedStrategy<String> {
    valid_rule_source(2)
        .prop_flat_map(|(_, _, _, source)| {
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

fn mutated_test_source() -> BoxedStrategy<String> {
    valid_test_source()
        .prop_flat_map(|(_, _, source)| {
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

// ---------------------------------------------------------------------------
// Structural helpers and span validation
// ---------------------------------------------------------------------------

fn meta_key(entry: &MetaEntry) -> &'static str {
    match entry {
        MetaEntry::Title(_) => "title",
        MetaEntry::Description(_) => "description",
        MetaEntry::Level(_) => "level",
        MetaEntry::Languages(_) => "languages",
        MetaEntry::Tags(_) => "tags",
        MetaEntry::Profile(_) => "profile",
        MetaEntry::ResolveRefs(_) => "resolve_refs",
    }
}

fn body_kind(body: &RuleBody) -> &'static str {
    match body {
        RuleBody::Pattern(_) => "pattern",
        RuleBody::Files { .. } => "files",
        RuleBody::Layout(_) => "layout",
        RuleBody::Dependencies(_) => "dependencies",
    }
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

fn check_span(source: &str, span: Span) {
    assert!(span.start.offset <= span.end.offset);
    assert!(span.end.offset <= source.len());
    assert!(source.is_char_boundary(span.start.offset));
    assert!(source.is_char_boundary(span.end.offset));
    assert_eq!(
        (span.start.line, span.start.column),
        position_at(source, span.start.offset)
    );
    assert_eq!(
        (span.end.line, span.end.column),
        position_at(source, span.end.offset)
    );
}

fn check_error(source: &str, error: &ParseError) {
    check_span(source, error.span());
}

fn collect_pattern_spans(pattern: &Pattern, spans: &mut Vec<Span>) {
    spans.push(pattern.span);
    match &pattern.kind {
        PatternKind::Not(inner)
        | PatternKind::Maybe(inner)
        | PatternKind::Contains(inner)
        | PatternKind::Within(inner)
        | PatternKind::After(inner)
        | PatternKind::Before(inner)
        | PatternKind::Any(inner)
        | PatternKind::Some(inner)
        | PatternKind::Every(inner)
        | PatternKind::As { pattern: inner, .. }
        | PatternKind::Limit { pattern: inner, .. }
        | PatternKind::Rewrite { pattern: inner, .. } => collect_pattern_spans(inner, spans),
        PatternKind::And(items)
        | PatternKind::Or(items)
        | PatternKind::Sequential(items)
        | PatternKind::List(items) => {
            for item in items {
                collect_pattern_spans(item, spans);
            }
        }
        PatternKind::If {
            condition,
            then_branch,
            else_branch,
        } => {
            collect_condition_spans(condition, spans);
            collect_pattern_spans(then_branch, spans);
            if let Some(branch) = else_branch {
                collect_pattern_spans(branch, spans);
            }
        }
        PatternKind::Bubble { inherited, body } => {
            for ident in inherited {
                spans.push(ident.span);
            }
            collect_pattern_spans(body, spans);
        }
        PatternKind::Range(args) | PatternKind::Schema(args) => {
            for arg in args {
                collect_named_arg_spans(arg, spans);
            }
        }
        PatternKind::Program(fields) | PatternKind::Node { fields, .. } => {
            for field in fields {
                collect_field_spans(field, spans);
            }
        }
        PatternKind::Snippet(literal) => spans.push(literal.span),
        PatternKind::PathPattern(literal) => spans.push(literal.span),
        PatternKind::JsonPath(literal) | PatternKind::XPath(literal) => spans.push(literal.span),
        PatternKind::Regex { captures, .. } => {
            for capture in captures {
                spans.push(capture.span);
            }
        }
        PatternKind::String(literal) => spans.push(literal.span),
        PatternKind::Number(number) => spans.push(number.span),
        PatternKind::Metavar(ident) => spans.push(ident.span),
        PatternKind::Where {
            pattern: inner,
            conditions,
        } => {
            collect_pattern_spans(inner, spans);
            for condition in conditions {
                collect_condition_spans(condition, spans);
            }
        }
        PatternKind::Bool(_)
        | PatternKind::Null
        | PatternKind::AnonMetavar
        | PatternKind::SpreadMetavar
        | PatternKind::Dot => {}
    }
    if let PatternKind::As { name, .. } = &pattern.kind {
        spans.push(name.span);
    }
    if let PatternKind::Limit { limit, .. } = &pattern.kind {
        spans.push(limit.span);
    }
    if let PatternKind::Rewrite { replacement, .. } = &pattern.kind {
        collect_target_spans(replacement, spans);
    }
}

fn collect_target_spans(target: &RewriteTarget, spans: &mut Vec<Span>) {
    match target {
        RewriteTarget::Snippet(literal) => spans.push(literal.span),
        RewriteTarget::Metavar(ident) => spans.push(ident.span),
        RewriteTarget::Delete(span) => spans.push(*span),
    }
}

fn collect_field_spans(field: &Field, spans: &mut Vec<Span>) {
    spans.push(field.span);
    spans.push(field.name.span);
    collect_pattern_spans(&field.pattern, spans);
}

fn collect_named_arg_spans(arg: &NamedArg, spans: &mut Vec<Span>) {
    spans.push(arg.span);
    spans.push(arg.name.span);
    collect_value_spans(&arg.value, spans);
}

fn collect_value_spans(value: &Value, spans: &mut Vec<Span>) {
    spans.push(value.span);
    match &value.kind {
        ValueKind::String(literal) => spans.push(literal.span),
        ValueKind::Number(number) => spans.push(number.span),
        ValueKind::Metavar(ident) => spans.push(ident.span),
        ValueKind::PathPattern(literal) => spans.push(literal.span),
        ValueKind::List(items) => {
            for item in items {
                collect_value_spans(item, spans);
            }
        }
        ValueKind::Index { base, index } => {
            collect_value_spans(base, spans);
            spans.push(index.span);
        }
        ValueKind::Bool(_) | ValueKind::Null => {}
    }
}

fn collect_condition_spans(condition: &Condition, spans: &mut Vec<Span>) {
    spans.push(condition.span);
    match &condition.kind {
        ConditionKind::Not(inner) => collect_condition_spans(inner, spans),
        ConditionKind::And(items) | ConditionKind::Or(items) => {
            for item in items {
                collect_condition_spans(item, spans);
            }
        }
        ConditionKind::If {
            condition: test,
            then_conditions,
            else_conditions,
        } => {
            collect_condition_spans(test, spans);
            for item in then_conditions {
                collect_condition_spans(item, spans);
            }
            if let Some(items) = else_conditions {
                for item in items {
                    collect_condition_spans(item, spans);
                }
            }
        }
        ConditionKind::Match { subject, pattern } => {
            collect_pattern_spans(subject, spans);
            collect_pattern_spans(pattern, spans);
        }
        ConditionKind::Assign { name, value } | ConditionKind::Append { name, value } => {
            spans.push(name.span);
            collect_value_spans(value, spans);
        }
        ConditionKind::Rewrite { name, replacement } => {
            spans.push(name.span);
            collect_target_spans(replacement, spans);
        }
        ConditionKind::DiagnosticCall(args) => {
            for arg in args {
                collect_named_arg_spans(arg, spans);
            }
        }
    }
}

fn collect_rule_spans(file: &RuleFile) -> Vec<Span> {
    let mut spans = vec![file.span, file.rule_id.span];
    for entry in &file.metadata {
        match entry {
            MetaEntry::Title(literal)
            | MetaEntry::Description(literal)
            | MetaEntry::Level(literal) => spans.push(literal.span),
            MetaEntry::Languages(items) => {
                for item in items {
                    spans.push(item.span);
                }
            }
            MetaEntry::Tags(items) => {
                for item in items {
                    spans.push(item.span);
                }
            }
            MetaEntry::Profile(ident) => spans.push(ident.span),
            MetaEntry::ResolveRefs(_) => {}
        }
    }
    match &file.body {
        RuleBody::Pattern(pattern) => collect_pattern_spans(pattern, &mut spans),
        RuleBody::Files {
            selector,
            conditions,
        } => {
            spans.push(selector.span);
            for condition in conditions {
                collect_condition_spans(condition, &mut spans);
            }
        }
        RuleBody::Layout(items) => {
            for item in items {
                spans.push(item.span);
                spans.push(item.require.span);
                if let Some(message) = &item.message {
                    spans.push(message.span);
                }
            }
        }
        RuleBody::Dependencies(items) => {
            for item in items {
                spans.push(item.span);
                spans.push(item.from.span);
                spans.push(item.to.span);
                if let Some(message) = &item.message {
                    spans.push(message.span);
                }
            }
        }
    }
    spans
}

fn collect_template_text_spans(text: &TemplateText, spans: &mut Vec<Span>) {
    match text {
        TemplateText::String(literal) => spans.push(literal.span),
        TemplateText::Param(param) => spans.push(param.span),
        TemplateText::Text(_) => {}
    }
}

fn collect_template_path_spans(path: &TemplatePath, spans: &mut Vec<Span>) {
    match path {
        TemplatePath::PathPattern(literal) => spans.push(literal.span),
        TemplatePath::Param(param) => spans.push(param.span),
    }
}

fn collect_template_int_spans(int: &TemplateInt, spans: &mut Vec<Span>) {
    match int {
        TemplateInt::Int(number) => spans.push(number.span),
        TemplateInt::Param(param) => spans.push(param.span),
    }
}

fn collect_content_spans(content: &FileContent, spans: &mut Vec<Span>) {
    match content {
        FileContent::Inline(text) => collect_template_text_spans(text, spans),
        FileContent::From(path) => collect_template_path_spans(path, spans),
    }
}

fn collect_diagnostic_arg_spans(arg: &DiagnosticArg, spans: &mut Vec<Span>) {
    spans.push(arg.span);
    spans.push(arg.name.span);
    match &arg.value {
        DiagnosticArgValue::Text(text) => collect_template_text_spans(text, spans),
        DiagnosticArgValue::PathOrNull(Some(path)) => collect_template_path_spans(path, spans),
        DiagnosticArgValue::PathOrNull(None) => {}
        DiagnosticArgValue::Int(int) => collect_template_int_spans(int, spans),
    }
}

fn collect_row_spans(row: &ParameterRow, spans: &mut Vec<Span>) {
    spans.push(row.span);
    spans.push(row.name.span);
    for entry in &row.entries {
        spans.push(entry.span);
        spans.push(entry.name.span);
        match &entry.value {
            ScalarValue::String(literal) => spans.push(literal.span),
            ScalarValue::Number(number) => spans.push(number.span),
            ScalarValue::Text(_) | ScalarValue::Bool(_) => {}
        }
    }
}

fn collect_item_spans(item: &TestItem, spans: &mut Vec<Span>) {
    spans.push(item.span);
    match &item.kind {
        TestItemKind::Language(ident) => spans.push(ident.span),
        TestItemKind::Path(path) => collect_template_path_spans(path, spans),
        TestItemKind::Source(text) | TestItemKind::OutputText(text) => {
            collect_template_text_spans(text, spans);
        }
        TestItemKind::File { path, content } | TestItemKind::SupportFile { path, content } => {
            collect_template_path_spans(path, spans);
            collect_content_spans(content, spans);
        }
        TestItemKind::Entries(values) => {
            for value in values {
                collect_template_path_spans(value, spans);
            }
        }
        TestItemKind::Diagnostics(value) => collect_template_int_spans(value, spans),
        TestItemKind::Diagnostic(assertion) => {
            for arg in &assertion.args {
                collect_diagnostic_arg_spans(arg, spans);
            }
        }
        TestItemKind::OutputMap(files) => {
            for file in files {
                spans.push(file.span);
                collect_template_path_spans(&file.path, spans);
                collect_template_text_spans(&file.text, spans);
            }
        }
        TestItemKind::Fixture(path) => spans.push(path.span),
        TestItemKind::Parameters(rows) => {
            for row in rows {
                collect_row_spans(row, spans);
            }
        }
    }
}

fn collect_case_spans(case: &TestCase, spans: &mut Vec<Span>) {
    spans.push(case.span);
    spans.push(case.name.span);
    for item in &case.items {
        collect_item_spans(item, spans);
    }
}

fn collect_test_spans(file: &TestFile) -> Vec<Span> {
    let mut spans = vec![file.span, file.rule_id.span];
    for case in &file.cases {
        collect_case_spans(case, &mut spans);
    }
    spans
}

fn check_rule_bounds(source: &str, file: &RuleFile) {
    for span in collect_rule_spans(file) {
        check_span(source, span);
    }
}

fn check_test_bounds(source: &str, file: &TestFile) {
    for span in collect_test_spans(file) {
        check_span(source, span);
    }
}

fn check_rule_full(source: &str, file: &RuleFile) {
    check_rule_bounds(source, file);
    assert_eq!(file.span.start.offset, 0);
    assert_eq!(file.span.end.offset, source.len());
}

fn check_test_full(source: &str, file: &TestFile) {
    check_test_bounds(source, file);
    assert_eq!(file.span.start.offset, 0);
    assert_eq!(file.span.end.offset, source.len());
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(128))]

    #[test]
    fn parses_generated_valid_rule_files(
        (rule_id, keys, expected_body, source) in valid_rule_source(2)
    ) {
        let file = parse_rule_file(&source).expect("generated rule should parse");
        prop_assert_eq!(&file.rule_id.name, &rule_id);
        prop_assert_eq!(&source[file.rule_id.span.start.offset..file.rule_id.span.end.offset], rule_id.as_str());
        let actual_keys: Vec<&str> = file.metadata.iter().map(meta_key).collect();
        prop_assert_eq!(actual_keys, keys);
        prop_assert_eq!(body_kind(&file.body), expected_body);
        check_rule_full(&source, &file);
    }

    #[test]
    fn parses_generated_valid_test_files(
        (rule_id, parameterized, source) in valid_test_source()
    ) {
        let file = parse_test_file(&source).expect("generated test file should parse");
        prop_assert_eq!(&file.rule_id.name, &rule_id);
        prop_assert_eq!(&source[file.rule_id.span.start.offset..file.rule_id.span.end.offset], rule_id.as_str());
        let actual_flags: Vec<bool> = file.cases.iter().map(|case| case.parameterized).collect();
        prop_assert_eq!(actual_flags, parameterized);
        for case in &file.cases {
            prop_assert!(!case.name.value.is_empty());
        }
        check_test_full(&source, &file);
    }

    #[test]
    fn removing_rule_closing_brace_is_an_error(
        (_, _, _, source) in valid_rule_source(1)
    ) {
        let corrupted = &source[..source.len() - 1];
        let error = parse_rule_file(corrupted).expect_err("missing closing brace must fail");
        check_error(corrupted, &error);
    }

    #[test]
    fn removing_test_closing_brace_is_an_error(
        (_, _, source) in valid_test_source()
    ) {
        let corrupted = &source[..source.len() - 1];
        let error = parse_test_file(corrupted).expect_err("missing closing brace must fail");
        check_error(corrupted, &error);
    }

    #[test]
    fn rule_declaration_must_start_with_rule_keyword(
        (_, _, _, source) in valid_rule_source(1)
    ) {
        let corrupted = format!("not_a_declaration {source}");
        let error = parse_rule_file(&corrupted).expect_err("bad leading token must fail");
        let ParseError::Syntax(syntax) = &error else {
            prop_assert!(false, "expected syntax error, got {error:?}");
            return Ok(());
        };
        prop_assert_eq!(syntax.expected, "`rule` declaration");
        prop_assert_eq!(syntax.span.start.offset, 0);
        check_error(&corrupted, &error);
    }

    #[test]
    fn test_declaration_must_start_with_test_keyword(
        (_, _, source) in valid_test_source()
    ) {
        let corrupted = format!("not_a_declaration {source}");
        let error = parse_test_file(&corrupted).expect_err("bad leading token must fail");
        let ParseError::Syntax(syntax) = &error else {
            prop_assert!(false, "expected syntax error, got {error:?}");
            return Ok(());
        };
        prop_assert_eq!(syntax.expected, "`test` declaration");
        prop_assert_eq!(syntax.span.start.offset, 0);
        check_error(&corrupted, &error);
    }

    #[test]
    fn mutated_rule_sources_never_panic(mutated in mutated_rule_source()) {
        match parse_rule_file(&mutated) {
            Ok(file) => check_rule_bounds(&mutated, &file),
            Err(error) => check_error(&mutated, &error),
        }
    }

    #[test]
    fn mutated_test_sources_never_panic(mutated in mutated_test_source()) {
        match parse_test_file(&mutated) {
            Ok(file) => check_test_bounds(&mutated, &file),
            Err(error) => check_error(&mutated, &error),
        }
    }

    #[test]
    fn parsers_are_total_on_arbitrary_text(source in any::<String>()) {
        match parse_rule_file(&source) {
            Ok(file) => check_rule_bounds(&source, &file),
            Err(error) => check_error(&source, &error),
        }
        match parse_test_file(&source) {
            Ok(file) => check_test_bounds(&source, &file),
            Err(error) => check_error(&source, &error),
        }
    }
}
