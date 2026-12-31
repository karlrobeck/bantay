use std::fmt::Write as _;

use rstest::rstest;

use crate::features::parser::ast::{
    Condition, ConditionKind, DependencyClauseKind, Field, Ident, MetaEntry, NamedArg,
    NumberLiteral, Pattern, PatternKind, RewriteTarget, RuleBody, RuleFile, Value, ValueKind,
};
use crate::features::parser::error::{ParseError, SyntaxError};
use crate::features::parser::fixtures::{
    DATA_OBJECT_REQUIRES_NAME, FEATURE_FILE_NAMING, HARD_CODED_URL, HTML_BUTTON_REQUIRES_TYPE,
    HTML_IMG_REQUIRES_ALT, LOWERCASE_PATH_KEYS, NO_ANY_PARAMETERS, NO_CONSOLE_IN_MAIN,
    NO_CONSOLE_LOG, NO_EVAL, NO_EVAL_TAGGED, NO_LOG_FILES_IN_SRC, NO_LOOSE_EQUALITY, NO_UNWRAP,
    OPENAPI_MATCHES_SCHEMA, OPENAPI_OPERATION_SUMMARY, PREFER_LOGGER, REPOSITORY_BASELINE,
    REQUIRED_AGENTS_MD, SCHEMA_NAME_STRING, SELF_COMPARISON, SHARED_NO_FEATURE_IMPORTS,
    SHARED_NO_FEATURE_IMPORTS_RUST, SHORT_FUNCTION_NAMES, TEST_DATA_PROFILE, TEST_DEPENDENCY,
    TEST_EXTERNAL_FIXTURE, TEST_FILES_RULE, TEST_LAYOUT_ENTRIES, TEST_LAYOUT_PATH_NULL,
    TEST_MARKUP_HTML, TEST_MULTI_FILE_OUTPUT, TEST_NO_CONSOLE_LOG, TEST_PARAMETERIZED_FIXTURE,
    TEST_PARAMETERIZED_INLINE, TEST_SCHEMA_SUPPORT_FILE, VERTICAL_SLICING_LAYOUT,
    VERTICAL_SLICING_ROOTS,
};
use crate::features::parser::test_ast::{
    CaseKind, DiagnosticArg, DiagnosticArgValue, FileContent, ScalarValue, TemplateInt,
    TemplatePath, TemplateText, TestFile, TestItem, TestItemKind,
};
use crate::features::parser::{parse_rule_file, parse_test_file};
use crate::features::tokenizer::error::{LexErrorKind, Unterminated};
use crate::shared::span::{Position, Span};

fn parse_rule(source: &str) -> RuleFile {
    parse_rule_file(source).expect("rule should parse")
}

fn parse_test(source: &str) -> TestFile {
    parse_test_file(source).expect("test file should parse")
}

fn rule_with(body: &str) -> String {
    format!("rule test_rule {{ {body} }}")
}

fn pattern_rule(pattern: &str) -> RuleFile {
    parse_rule(&rule_with(&format!("pattern {pattern}")))
}

fn condition_rule(condition: &str) -> RuleFile {
    parse_rule(&rule_with(&format!("pattern `a` where {{ {condition} }}")))
}

fn syntax_error(error: ParseError) -> SyntaxError {
    match error {
        ParseError::Syntax(error) => error,
        ParseError::Lex(error) => panic!("expected syntax error, got lexical error: {error}"),
    }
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

fn assert_error(source: &str, error: &SyntaxError, expected: &str, found: &str, offending: &str) {
    assert_eq!(error.expected, expected);
    assert_eq!(error.found, found);
    assert_eq!(
        &source[error.span.start.offset..error.span.end.offset],
        offending
    );
    assert_eq!(
        error.span.start,
        position_at(source, error.span.start.offset)
    );
    assert_eq!(error.span.end, position_at(source, error.span.end.offset));
}

fn assert_rule_syntax_error(source: &str, expected: &str, found: &str, offending: &str) {
    let error = parse_rule_file(source).expect_err("rule should fail to parse");
    assert_error(source, &syntax_error(error), expected, found, offending);
}

fn assert_test_syntax_error(source: &str, expected: &str, found: &str, offending: &str) {
    let error = parse_test_file(source).expect_err("test file should fail to parse");
    assert_error(source, &syntax_error(error), expected, found, offending);
}

// ---------------------------------------------------------------------------
// Shape helpers: canonical string fingerprints of the parsed AST.
// ---------------------------------------------------------------------------

fn shapes<T>(items: &[T], f: impl Fn(&T) -> String) -> String {
    items.iter().map(f).collect::<Vec<_>>().join(", ")
}

fn number_text(number: &NumberLiteral) -> String {
    if number.negative {
        format!("-{}", number.text)
    } else {
        number.text.clone()
    }
}

fn pattern_shape(pattern: &Pattern) -> String {
    match &pattern.kind {
        PatternKind::Not(inner) => format!("not({})", pattern_shape(inner)),
        PatternKind::Maybe(inner) => format!("maybe({})", pattern_shape(inner)),
        PatternKind::Contains(inner) => format!("contains({})", pattern_shape(inner)),
        PatternKind::Within(inner) => format!("within({})", pattern_shape(inner)),
        PatternKind::After(inner) => format!("after({})", pattern_shape(inner)),
        PatternKind::Before(inner) => format!("before({})", pattern_shape(inner)),
        PatternKind::And(items) => format!("and[{}]", shapes(items, pattern_shape)),
        PatternKind::Or(items) => format!("or[{}]", shapes(items, pattern_shape)),
        PatternKind::Any(inner) => format!("any({})", pattern_shape(inner)),
        PatternKind::Some(inner) => format!("some({})", pattern_shape(inner)),
        PatternKind::Every(inner) => format!("every({})", pattern_shape(inner)),
        PatternKind::If {
            condition,
            then_branch,
            else_branch,
        } => format!(
            "if({}; {}; {})",
            condition_shape(condition),
            pattern_shape(then_branch),
            else_branch
                .as_ref()
                .map_or_else(|| "none".to_owned(), |branch| pattern_shape(branch))
        ),
        PatternKind::Bubble { inherited, body } => format!(
            "bubble[{}]({})",
            shapes(inherited, |ident| format!("${}", ident.name)),
            pattern_shape(body)
        ),
        PatternKind::Sequential(items) => format!("sequential[{}]", shapes(items, pattern_shape)),
        PatternKind::Range(args) => format!("range[{}]", shapes(args, named_arg_shape)),
        PatternKind::Program(fields) => format!("program[{}]", shapes(fields, field_shape)),
        PatternKind::Node { kind, fields } => {
            format!("node({})[{}]", kind.name, shapes(fields, field_shape))
        }
        PatternKind::Schema(args) => format!("schema[{}]", shapes(args, named_arg_shape)),
        PatternKind::Snippet(literal) => literal.language.map_or_else(
            || format!("snippet[{}]", literal.text),
            |language| format!("snippet[{}:{}]", language.as_str(), literal.text),
        ),
        PatternKind::PathPattern(literal) => format!("path[{}]", literal.text),
        PatternKind::JsonPath(literal) => format!("jsonpath[{}]", literal.text),
        PatternKind::XPath(literal) => format!("xpath[{}]", literal.text),
        PatternKind::Regex { literal, captures } => format!(
            "regex[{}]({})",
            literal.text,
            shapes(captures, |ident| format!("${}", ident.name))
        ),
        PatternKind::String(literal) => format!("string[{}]", literal.value),
        PatternKind::Number(number) => format!("number[{}]", number_text(number)),
        PatternKind::Bool(value) => format!("bool[{value}]"),
        PatternKind::Null => "null".to_owned(),
        PatternKind::Metavar(ident) => format!("${}", ident.name),
        PatternKind::AnonMetavar => "$_".to_owned(),
        PatternKind::SpreadMetavar => "$...".to_owned(),
        PatternKind::Dot => ".".to_owned(),
        PatternKind::List(items) => format!("list[{}]", shapes(items, pattern_shape)),
        PatternKind::As {
            pattern: inner,
            name,
        } => format!("as(${}, {})", name.name, pattern_shape(inner)),
        PatternKind::Where {
            pattern: inner,
            conditions,
        } => format!(
            "where({}; {})",
            pattern_shape(inner),
            shapes(conditions, condition_shape)
        ),
        PatternKind::Limit {
            pattern: inner,
            limit,
        } => format!("limit({}, {})", pattern_shape(inner), number_text(limit)),
        PatternKind::Rewrite {
            pattern: inner,
            replacement,
        } => format!(
            "rewrite({}; {})",
            pattern_shape(inner),
            target_shape(replacement)
        ),
    }
}

fn target_shape(target: &RewriteTarget) -> String {
    match target {
        RewriteTarget::Snippet(literal) => literal.language.map_or_else(
            || format!("snippet[{}]", literal.text),
            |language| format!("snippet[{}:{}]", language.as_str(), literal.text),
        ),
        RewriteTarget::Metavar(ident) => format!("${}", ident.name),
        RewriteTarget::Delete(_) => "delete".to_owned(),
    }
}

fn field_shape(field: &Field) -> String {
    format!("{}={}", field.name.name, pattern_shape(&field.pattern))
}

fn named_arg_shape(arg: &NamedArg) -> String {
    format!("{}={}", arg.name.name, value_shape(&arg.value))
}

fn value_shape(value: &Value) -> String {
    match &value.kind {
        ValueKind::String(literal) => format!("string[{}]", literal.value),
        ValueKind::Number(number) => format!("number[{}]", number_text(number)),
        ValueKind::Bool(value) => format!("bool[{value}]"),
        ValueKind::Null => "null".to_owned(),
        ValueKind::Metavar(ident) => format!("${}", ident.name),
        ValueKind::PathPattern(literal) => format!("path[{}]", literal.text),
        ValueKind::List(items) => format!("list[{}]", shapes(items, value_shape)),
        ValueKind::Index { base, index } => {
            format!("index({}; {})", value_shape(base), number_text(index))
        }
    }
}

fn condition_shape(condition: &Condition) -> String {
    match &condition.kind {
        ConditionKind::Not(inner) => format!("not({})", condition_shape(inner)),
        ConditionKind::And(items) => format!("and[{}]", shapes(items, condition_shape)),
        ConditionKind::Or(items) => format!("or[{}]", shapes(items, condition_shape)),
        ConditionKind::If {
            condition: test,
            then_conditions,
            else_conditions,
        } => format!(
            "if({}; [{}]; {})",
            condition_shape(test),
            shapes(then_conditions, condition_shape),
            else_conditions.as_ref().map_or_else(
                || "none".to_owned(),
                |items| format!("[{}]", shapes(items, condition_shape))
            )
        ),
        ConditionKind::Match { subject, pattern } => {
            format!(
                "match({}; {})",
                pattern_shape(subject),
                pattern_shape(pattern)
            )
        }
        ConditionKind::Assign { name, value } => {
            format!("assign(${}, {})", name.name, value_shape(value))
        }
        ConditionKind::Append { name, value } => {
            format!("append(${}, {})", name.name, value_shape(value))
        }
        ConditionKind::Rewrite { name, replacement } => {
            format!("rewrite(${}, {})", name.name, target_shape(replacement))
        }
        ConditionKind::DiagnosticCall(args) => {
            format!("diagnostic[{}]", shapes(args, named_arg_shape))
        }
    }
}

fn body_shape(body: &RuleBody) -> String {
    match body {
        RuleBody::Pattern(pattern) => format!("pattern:{}", pattern_shape(pattern)),
        RuleBody::Files {
            selector,
            conditions,
        } => format!(
            "files[p[{}]; {}]",
            selector.text,
            shapes(conditions, condition_shape)
        ),
        RuleBody::Layout(items) => format!(
            "layout[{}]",
            shapes(items, |item| {
                let mut label = format!("require[{}]", item.require.text);
                if let Some(message) = &item.message {
                    let _ = write!(label, " message[{}]", message.value);
                }
                label
            })
        ),
        RuleBody::Dependencies(items) => format!(
            "dependencies[{}]",
            shapes(items, |item| {
                let keyword = match item.kind {
                    DependencyClauseKind::Forbid => "forbid",
                    DependencyClauseKind::Allow => "allow",
                };
                let mut label = format!("{keyword}[{} -> {}]", item.from.text, item.to.text);
                if let Some(message) = &item.message {
                    let _ = write!(label, " message[{}]", message.value);
                }
                label
            })
        ),
    }
}

fn meta_shape(entry: &MetaEntry) -> String {
    match entry {
        MetaEntry::Title(literal) => format!("title[{}]", literal.value),
        MetaEntry::Description(literal) => format!("description[{}]", literal.value),
        MetaEntry::Level(literal) => format!("level[{}]", literal.value),
        MetaEntry::Languages(items) => format!(
            "languages[{}]",
            shapes(items, |ident: &Ident| ident.name.clone())
        ),
        MetaEntry::Tags(items) => {
            format!("tags[{}]", shapes(items, |literal| literal.value.clone()))
        }
        MetaEntry::Profile(ident) => format!("profile[{}]", ident.name),
        MetaEntry::ResolveRefs(value) => format!("resolve_refs[{value}]"),
    }
}

fn template_text_shape(text: &TemplateText) -> String {
    match text {
        TemplateText::String(literal) => format!("string[{}]", literal.value),
        TemplateText::Text(literal) => format!("text[{}]", literal.value),
        TemplateText::Param(param) => format!("@{{{}}}", param.name),
    }
}

fn template_path_shape(path: &TemplatePath) -> String {
    match path {
        TemplatePath::PathPattern(literal) => format!("p[{}]", literal.text),
        TemplatePath::Param(param) => format!("@{{{}}}", param.name),
    }
}

fn template_int_shape(int: &TemplateInt) -> String {
    match int {
        TemplateInt::Int(number) => format!("int[{}]", number_text(number)),
        TemplateInt::Param(param) => format!("@{{{}}}", param.name),
    }
}

fn scalar_shape(value: &ScalarValue) -> String {
    match value {
        ScalarValue::String(literal) => format!("string[{}]", literal.value),
        ScalarValue::Text(literal) => format!("text[{}]", literal.value),
        ScalarValue::Number(number) => format!("number[{}]", number_text(number)),
        ScalarValue::Bool(flag) => format!("bool[{flag}]"),
    }
}

fn content_shape(content: &FileContent) -> String {
    match content {
        FileContent::Inline(text) => format!("= {}", template_text_shape(text)),
        FileContent::From(path) => format!("from {}", template_path_shape(path)),
    }
}

fn diag_arg_shape(arg: &DiagnosticArg) -> String {
    let value = match &arg.value {
        DiagnosticArgValue::Text(text) => template_text_shape(text),
        DiagnosticArgValue::PathOrNull(None) => "null".to_owned(),
        DiagnosticArgValue::PathOrNull(Some(path)) => template_path_shape(path),
        DiagnosticArgValue::Int(int) => template_int_shape(int),
    };
    format!("{}={value}", arg.name.name)
}

fn item_shape(item: &TestItem) -> String {
    match &item.kind {
        TestItemKind::Language(ident) => format!("language[{}]", ident.name),
        TestItemKind::Path(path) => format!("path[{}]", template_path_shape(path)),
        TestItemKind::Source(text) => format!("source[{}]", template_text_shape(text)),
        TestItemKind::File { path, content } => format!(
            "file[{}; {}]",
            template_path_shape(path),
            content_shape(content)
        ),
        TestItemKind::SupportFile { path, content } => format!(
            "support[{}; {}]",
            template_path_shape(path),
            content_shape(content)
        ),
        TestItemKind::Entries(values) => {
            format!("entries[{}]", shapes(values, template_path_shape))
        }
        TestItemKind::Diagnostics(value) => {
            format!("diagnostics[{}]", template_int_shape(value))
        }
        TestItemKind::Diagnostic(assertion) => {
            format!("diagnostic[{}]", shapes(&assertion.args, diag_arg_shape))
        }
        TestItemKind::OutputText(text) => format!("output[{}]", template_text_shape(text)),
        TestItemKind::OutputMap(files) => format!(
            "output[{}]",
            shapes(files, |file| format!(
                "{} = {}",
                template_path_shape(&file.path),
                template_text_shape(&file.text)
            ))
        ),
        TestItemKind::Fixture(path) => format!("fixture[p[{}]]", path.text),
        TestItemKind::Parameters(rows) => format!(
            "parameters[{}]",
            shapes(rows, |row| format!(
                "row[{}; {}]",
                row.name.value,
                shapes(&row.entries, |entry| format!(
                    "{}={}",
                    entry.name.name,
                    scalar_shape(&entry.value)
                ))
            ))
        ),
    }
}

fn single_valid_case_items(items: &str) -> Vec<String> {
    let source = format!("test t {{ valid \"case\" {{ {items} }} }}");
    let file = parse_test(&source);
    file.cases[0].items.iter().map(item_shape).collect()
}

fn single_parameterized_items(items: &str) -> Vec<String> {
    let source = format!("test t {{ parameterized invalid \"case\" {{ {items} }} }}");
    let file = parse_test(&source);
    assert!(file.cases[0].parameterized);
    file.cases[0].items.iter().map(item_shape).collect()
}

// ---------------------------------------------------------------------------
// Wiki fixtures
// ---------------------------------------------------------------------------

#[rstest]
#[case::no_console_log("no_console_log", "pattern", NO_CONSOLE_LOG)]
#[case::no_eval("no_eval", "pattern", NO_EVAL)]
#[case::no_eval_tagged("no_eval_tagged", "pattern", NO_EVAL_TAGGED)]
#[case::self_comparison("self_comparison", "pattern", SELF_COMPARISON)]
#[case::no_unwrap("no_unwrap", "pattern", NO_UNWRAP)]
#[case::short_function_names("short_function_names", "pattern", SHORT_FUNCTION_NAMES)]
#[case::data_object_requires_name(
    "data_object_requires_name",
    "pattern",
    DATA_OBJECT_REQUIRES_NAME
)]
#[case::html_button_requires_type(
    "html_button_requires_type",
    "pattern",
    HTML_BUTTON_REQUIRES_TYPE
)]
#[case::openapi_operation_summary(
    "openapi_operation_summary",
    "pattern",
    OPENAPI_OPERATION_SUMMARY
)]
#[case::lowercase_path_keys("lowercase_path_keys", "pattern", LOWERCASE_PATH_KEYS)]
#[case::html_img_requires_alt("html_img_requires_alt", "pattern", HTML_IMG_REQUIRES_ALT)]
#[case::openapi_matches_schema("openapi_matches_schema", "pattern", OPENAPI_MATCHES_SCHEMA)]
#[case::schema_name_string("schema_name_string", "pattern", SCHEMA_NAME_STRING)]
#[case::hard_coded_url("hard_coded_url", "pattern", HARD_CODED_URL)]
#[case::no_any_parameters("no_any_parameters", "pattern", NO_ANY_PARAMETERS)]
#[case::no_console_in_main("no_console_in_main", "pattern", NO_CONSOLE_IN_MAIN)]
#[case::no_loose_equality("no_loose_equality", "pattern", NO_LOOSE_EQUALITY)]
#[case::prefer_logger("prefer_logger", "pattern", PREFER_LOGGER)]
#[case::required_agents_md("required_agents_md", "layout", REQUIRED_AGENTS_MD)]
#[case::vertical_slicing_roots("vertical_slicing_roots", "layout", VERTICAL_SLICING_ROOTS)]
#[case::repository_baseline("repository_baseline", "layout", REPOSITORY_BASELINE)]
#[case::vertical_slicing_layout("vertical_slicing_layout", "files", VERTICAL_SLICING_LAYOUT)]
#[case::feature_file_naming("feature_file_naming", "files", FEATURE_FILE_NAMING)]
#[case::no_log_files_in_src("no_log_files_in_src", "files", NO_LOG_FILES_IN_SRC)]
#[case::shared_no_feature_imports(
    "shared_no_feature_imports",
    "dependencies",
    SHARED_NO_FEATURE_IMPORTS
)]
#[case::shared_no_feature_imports_rust(
    "shared_no_feature_imports_rust",
    "dependencies",
    SHARED_NO_FEATURE_IMPORTS_RUST
)]
fn parses_wiki_rule_examples(
    #[case] expected_id: &str,
    #[case] expected_body: &str,
    #[case] source: &str,
) {
    let file = parse_rule(source);
    assert_eq!(file.rule_id.name, expected_id);
    let actual_body = match &file.body {
        RuleBody::Pattern(_) => "pattern",
        RuleBody::Files { .. } => "files",
        RuleBody::Layout(_) => "layout",
        RuleBody::Dependencies(_) => "dependencies",
    };
    assert_eq!(actual_body, expected_body);
}

#[rstest]
#[case::no_console_log("no_console_log", 2, TEST_NO_CONSOLE_LOG)]
#[case::parameterized_inline("no_console_log", 1, TEST_PARAMETERIZED_INLINE)]
#[case::parameterized_fixture("no_console_log", 1, TEST_PARAMETERIZED_FIXTURE)]
#[case::external_fixture("no_console_log", 1, TEST_EXTERNAL_FIXTURE)]
#[case::multi_file_output("no_console_log", 1, TEST_MULTI_FILE_OUTPUT)]
#[case::data_profile("openapi_operation_summary", 2, TEST_DATA_PROFILE)]
#[case::schema_support_file("schema_name_string", 1, TEST_SCHEMA_SUPPORT_FILE)]
#[case::markup_html("html_img_requires_alt", 1, TEST_MARKUP_HTML)]
#[case::files_rule("vertical_slicing_layout", 2, TEST_FILES_RULE)]
#[case::layout_entries("repository_baseline", 2, TEST_LAYOUT_ENTRIES)]
#[case::layout_path_null("test_files_exist", 1, TEST_LAYOUT_PATH_NULL)]
#[case::dependency("shared_no_feature_imports", 4, TEST_DEPENDENCY)]
fn parses_wiki_test_examples(
    #[case] expected_rule: &str,
    #[case] expected_cases: usize,
    #[case] source: &str,
) {
    let file = parse_test(source);
    assert_eq!(file.rule_id.name, expected_rule);
    assert_eq!(file.cases.len(), expected_cases);
}

// ---------------------------------------------------------------------------
// Structure and valid syntax
// ---------------------------------------------------------------------------

#[rstest]
#[case::all_entries(
    r#"rule meta_full {
  title = "T",
  description = "D",
  level = "warn",
  languages = [rust, typescript],
  tags = ["a", "b"],
  profile = openapi,
  resolve_refs = true,
  pattern `a`
}"#,
    "title[T], description[D], level[warn], languages[rust, typescript], tags[a, b], profile[openapi], resolve_refs[true]"
)]
#[case::empty(
    r"rule forms {
  languages = [],
  tags = [],
  pattern `a`
}",
    "languages[], tags[]"
)]
#[case::trailing_commas(
    r#"rule forms {
  languages = [rust,],
  tags = ["a",],
  pattern `a`,
}"#,
    "languages[rust], tags[a]"
)]
#[case::no_metadata("rule bare { pattern `a` }", "")]
fn parses_metadata_entries(#[case] source: &str, #[case] expected: &str) {
    let file = parse_rule(source);
    let actual = shapes(&file.metadata, meta_shape);
    assert_eq!(actual, expected);
}

#[rstest]
#[case::not(r"not `a`", "not(snippet[a])")]
#[case::maybe(r"maybe `a`", "maybe(snippet[a])")]
#[case::contains(r"contains `a`", "contains(snippet[a])")]
#[case::within(r"within `a`", "within(snippet[a])")]
#[case::after(r"after `a`", "after(snippet[a])")]
#[case::before(r"before `a`", "before(snippet[a])")]
#[case::and(r"and { `a`, `b` }", "and[snippet[a], snippet[b]]")]
#[case::or(r"or { `a`, `b` }", "or[snippet[a], snippet[b]]")]
#[case::empty_and(r"and {}", "and[]")]
#[case::empty_or(r"or {}", "or[]")]
#[case::any(r"any { `a` }", "any(snippet[a])")]
#[case::some(r"some { `a` }", "some(snippet[a])")]
#[case::every(r"every { `a` }", "every(snippet[a])")]
#[case::if_else(
    r"if ($x <: `a`) `b` else `c`",
    "if(match($x; snippet[a]); snippet[b]; snippet[c])"
)]
#[case::if_only(r"if ($x <: `a`) `b`", "if(match($x; snippet[a]); snippet[b]; none)")]
#[case::bubble(r"bubble { `a` }", "bubble[](snippet[a])")]
#[case::bubble_inherit(r"bubble($x, $y) { `a` }", "bubble[$x, $y](snippet[a])")]
#[case::sequential(r"sequential { `a`, `b` }", "sequential[snippet[a], snippet[b]]")]
#[case::empty_sequential(r"sequential {}", "sequential[]")]
#[case::range(
    r"range(start_line = 1, end_line = 3)",
    "range[start_line=number[1], end_line=number[3]]"
)]
#[case::range_trailing_comma(r"range(start_line = 1,)", "range[start_line=number[1]]")]
#[case::program_empty(r"program()", "program[]")]
#[case::program_fields(r#"program(name = "x")"#, "program[name=string[x]]")]
#[case::node_empty(r"node()", "node(node)[]")]
#[case::node_fields(r"node(field = $x)", "node(node)[field=$x]")]
#[case::node_keyword_field_names(
    r#"node(pattern = $x, if = true, else = "e")"#,
    "node(node)[pattern=$x, if=bool[true], else=string[e]]"
)]
#[case::schema(
    r#"schema(file = p"schemas/app.schema.json")"#,
    "schema[file=path[schemas/app.schema.json]]"
)]
#[case::schema_dialect(
    r#"schema(file = p"a.json", dialect = "draft-07")"#,
    "schema[file=path[a.json], dialect=string[draft-07]]"
)]
#[case::snippet(r"`a`", "snippet[a]")]
#[case::language_snippet(r#"rust"a""#, "snippet[rust:a]")]
#[case::path_pattern(r#"p"src/**""#, "path[src/**]")]
#[case::jsonpath(r#"jp"$.a""#, "jsonpath[$.a]")]
#[case::xpath(r#"xp"//a""#, "xpath[//a]")]
#[case::regex(r#"r"a""#, "regex[a]()")]
#[case::regex_empty_captures(r#"r"a"()"#, "regex[a]()")]
#[case::regex_captures(r#"r"a"($x, $y)"#, "regex[a]($x, $y)")]
#[case::string(r#""s""#, "string[s]")]
#[case::number(r"1", "number[1]")]
#[case::decimal(r"1.5", "number[1.5]")]
#[case::negative_number(r"-1", "number[-1]")]
#[case::negative_decimal(r"-1.5", "number[-1.5]")]
#[case::bool_true(r"true", "bool[true]")]
#[case::bool_false(r"false", "bool[false]")]
#[case::null(r"null", "null")]
#[case::metavar(r"$x", "$x")]
#[case::braced_metavar(r"${x}", "$x")]
#[case::anon_metavar(r"$_", "$_")]
#[case::spread_metavar(r"$...", "$...")]
#[case::dot(r".", ".")]
#[case::empty_list(r"[]", "list[]")]
#[case::list_pattern(r"[`a`, $x,]", "list[snippet[a], $x]")]
#[case::grouping(r"(not `a`)", "not(snippet[a])")]
#[case::as_binding(r"`a` as $x", "as($x, snippet[a])")]
#[case::where_block(r"`a` where { $x <: `b` }", "where(snippet[a]; match($x; snippet[b]))")]
#[case::limit(r"`a` limit 5", "limit(snippet[a], 5)")]
#[case::rewrite_snippet(r"`a` => `b`", "rewrite(snippet[a]; snippet[b])")]
#[case::rewrite_metavar(r"`a` => $x", "rewrite(snippet[a]; $x)")]
#[case::rewrite_delete(r"`a` => .", "rewrite(snippet[a]; delete)")]
#[case::rewrite_language_snippet(
    r#"typescript"a" => typescript"b""#,
    "rewrite(snippet[typescript:a]; snippet[typescript:b])"
)]
#[case::postfix_chain(
    r"`a` as $x where { $x <: `b` } limit 2",
    "limit(where(as($x, snippet[a]); match($x; snippet[b])), 2)"
)]
#[case::nested_combinators(
    r"and { contains bubble { `a` }, maybe `b` }",
    "and[contains(bubble[](snippet[a])), maybe(snippet[b])]"
)]
fn parses_each_pattern_form(#[case] pattern: &str, #[case] expected: &str) {
    let file = pattern_rule(pattern);
    let RuleBody::Pattern(parsed) = &file.body else {
        panic!("expected pattern body");
    };
    assert_eq!(pattern_shape(parsed), expected);
}

#[rstest]
#[case::not(r"! $x <: `a`", "not(match($x; snippet[a]))")]
#[case::and(
    r"and { $x <: `a`, $y <: `b` }",
    "and[match($x; snippet[a]), match($y; snippet[b])]"
)]
#[case::or(r"or { $x <: `a` }", "or[match($x; snippet[a])]")]
#[case::if_else(
    r"if ($x <: `a`) { $y <: `b` } else { $y <: `c` }",
    "if(match($x; snippet[a]); [match($y; snippet[b])]; [match($y; snippet[c])])"
)]
#[case::if_only(
    r"if ($x <: `a`) { $y <: `b` }",
    "if(match($x; snippet[a]); [match($y; snippet[b])]; none)"
)]
#[case::match_condition(r"$x <: `a`", "match($x; snippet[a])")]
#[case::assign_int(r"$x = 1", "assign($x, number[1])")]
#[case::assign_string(r#"$x = "s""#, "assign($x, string[s])")]
#[case::assign_negative(r"$x = -1", "assign($x, number[-1])")]
#[case::assign_list(r"$x = [1, 2]", "assign($x, list[number[1], number[2]])")]
#[case::assign_index(r"$x = $list[0]", "assign($x, index($list; 0))")]
#[case::assign_negative_index(r"$x = $list[-1]", "assign($x, index($list; -1))")]
#[case::assign_bool(r"$x = true", "assign($x, bool[true])")]
#[case::assign_null(r"$x = null", "assign($x, null)")]
#[case::assign_path(r#"$x = p"a/**""#, "assign($x, path[a/**])")]
#[case::assign_decimal(r"$x = 1.5", "assign($x, number[1.5])")]
#[case::append_string(r#"$x += "s""#, "append($x, string[s])")]
#[case::append_number(r"$x += 1", "append($x, number[1])")]
#[case::rewrite_snippet(r"$x => `b`", "rewrite($x, snippet[b])")]
#[case::rewrite_delete(r"$x => .", "rewrite($x, delete)")]
#[case::rewrite_metavar(r"$x => $y", "rewrite($x, $y)")]
#[case::diagnostic_empty(r"register_diagnostic()", "diagnostic[]")]
#[case::diagnostic_args(
    r#"register_diagnostic(span = $x, message = "m", severity = "warn", fix_kind = "safe")"#,
    "diagnostic[span=$x, message=string[m], severity=string[warn], fix_kind=string[safe]]"
)]
#[case::guarded_path_pattern(
    r#"$x <: not (p"src/**" where { $x <: "a" })"#,
    "match($x; not(where(path[src/**]; match($x; string[a]))))"
)]
#[case::postfix_subject(r"$x as $y <: `a`", "match(as($y, $x); snippet[a])")]
#[case::nested_combinators(
    r"and { or { $x <: `a` }, ! $y <: `b` }",
    "and[or[match($x; snippet[a])], not(match($y; snippet[b]))]"
)]
fn parses_condition_forms(#[case] condition: &str, #[case] expected: &str) {
    let file = condition_rule(condition);
    let RuleBody::Pattern(pattern) = &file.body else {
        panic!("expected pattern body");
    };
    let PatternKind::Where { conditions, .. } = &pattern.kind else {
        panic!("expected where block");
    };
    assert_eq!(shapes(conditions, condition_shape), expected);
}

#[rstest]
#[case::pattern(r"pattern `a`", "pattern:snippet[a]")]
#[case::files_simple(
    r#"files p"src/**" where { $filename <: p"src/**" }"#,
    "files[p[src/**]; match($filename; path[src/**])]"
)]
#[case::files_nested_conditions(
    r#"files p"src/**" where { ! $filename <: or { p"src/features/**", p"src/shared/**" }, register_diagnostic(path = $filename, message = "m") }"#,
    "files[p[src/**]; not(match($filename; or[path[src/features/**], path[src/shared/**]])), diagnostic[path=$filename, message=string[m]]]"
)]
#[case::layout_one(r#"layout { require p"AGENTS.md" }"#, "layout[require[AGENTS.md]]")]
#[case::layout_message(
    r#"layout { require p"AGENTS.md" message = "m", }"#,
    "layout[require[AGENTS.md] message[m]]"
)]
#[case::layout_multiple(
    r#"layout { require p"a", require p"b" message = "m", }"#,
    "layout[require[a], require[b] message[m]]"
)]
#[case::dependencies_forbid(
    r#"dependencies { forbid from p"src/shared/**" to p"src/features/**" }"#,
    "dependencies[forbid[src/shared/** -> src/features/**]]"
)]
#[case::dependencies_mixed(
    r#"dependencies { forbid from p"src/shared/**" to p"src/features/**" message = "m", allow from p"src/shared/**" to p"src/features/shared-contract/**", }"#,
    "dependencies[forbid[src/shared/** -> src/features/**] message[m], allow[src/shared/** -> src/features/shared-contract/**]]"
)]
fn parses_rule_bodies(#[case] body: &str, #[case] expected: &str) {
    let file = parse_rule(&rule_with(body));
    assert_eq!(body_shape(&file.body), expected);
}

#[rstest]
#[case::language(r"language = typescript", vec!["language[typescript]"])]
#[case::path(r#"path = p"src/app.ts""#, vec!["path[p[src/app.ts]]"])]
#[case::path_param(r"path = @{p}", vec!["path[@{p}]"])]
#[case::source_string(r#"source = "x""#, vec!["source[string[x]]"])]
#[case::source_text("source = \"\"\"x\"\"\"", vec!["source[text[x]]"])]
#[case::source_param(r"source = @{s}", vec!["source[@{s}]"])]
#[case::file_inline(r#"file p"a.ts" = """x""""#, vec!["file[p[a.ts]; = text[x]]"])]
#[case::file_from(r#"file p"a.ts" from p"b.ts""#, vec!["file[p[a.ts]; from p[b.ts]]"])]
#[case::support_inline(r#"support file p"a" = "x""#, vec!["support[p[a]; = string[x]]"])]
#[case::support_from(r#"support file p"a" from p"b""#, vec!["support[p[a]; from p[b]]"])]
#[case::entries(r#"entries = [p"a", @{b},]"#, vec!["entries[p[a], @{b}]"])]
#[case::diagnostics_int(r"diagnostics = 2", vec!["diagnostics[int[2]]"])]
#[case::diagnostics_param(r"diagnostics = @{n}", vec!["diagnostics[@{n}]"])]
#[case::diagnostic_full(
    r#"diagnostic(message = "m", severity = @{s}, path = p"a.ts", start_line = 1, start_column = @{c}, end_line = 2, end_column = 3, fix_kind = "safe",)"#,
    vec!["diagnostic[message=string[m], severity=@{s}, path=p[a.ts], start_line=int[1], start_column=@{c}, end_line=int[2], end_column=int[3], fix_kind=string[safe]]"]
)]
#[case::diagnostic_path_null(r"diagnostic(path = null)", vec!["diagnostic[path=null]"])]
#[case::output_string(r#"output = "out""#, vec!["output[string[out]]"])]
#[case::output_text("output = \"\"\"out\"\"\"", vec!["output[text[out]]"])]
#[case::output_param(r"output = @{o}", vec!["output[@{o}]"])]
#[case::output_map(
    r#"output = [file p"a" = "x", file @{f} = @{t},]"#,
    vec!["output[p[a] = string[x], @{f} = @{t}]"]
)]
#[case::multiple_items(
    r#"language = typescript, path = p"a", source = "x","#,
    vec!["language[typescript]", "path[p[a]]", "source[string[x]]"]
)]
fn parses_plain_test_item_forms(#[case] items: &str, #[case] expected: Vec<&str>) {
    assert_eq!(single_valid_case_items(items), expected);
}

#[rstest]
#[case::fixture(r#"fixture = p"fx.json""#, vec!["fixture[p[fx.json]]"])]
#[case::empty_parameters(r"parameters {}", vec!["parameters[]"])]
#[case::parameters_rows(
    r#"parameters { row "r" { a = "s", b = """t""", c = 1, d = -1.5, e = true, f = false, }, row "r2" {}, }"#,
    vec![
        "parameters[row[r; a=string[s], b=text[t], c=number[1], d=number[-1.5], e=bool[true], f=bool[false]], row[r2; ]]"
    ]
)]
#[case::mixed_parameterized_items(
    r#"parameters { row "r" { a = "s" }, }, path = p"src/app.ts", source = @{s}, diagnostics = @{n},"#,
    vec![
        "parameters[row[r; a=string[s]]]",
        "path[p[src/app.ts]]",
        "source[@{s}]",
        "diagnostics[@{n}]",
    ]
)]
fn parses_parameterized_item_forms(#[case] items: &str, #[case] expected: Vec<&str>) {
    assert_eq!(single_parameterized_items(items), expected);
}

#[test]
fn parses_no_console_log_structure() {
    let file = parse_rule(NO_CONSOLE_LOG);
    assert_eq!(file.rule_id.name, "no_console_log");
    assert_eq!(
        shapes(&file.metadata, meta_shape),
        "title[Disallow console.log], description[Use the project logger instead of console.log.], level[warn], languages[typescript]"
    );
    let RuleBody::Pattern(pattern) = &file.body else {
        panic!("expected pattern body");
    };
    let PatternKind::Where {
        pattern: inner,
        conditions,
    } = &pattern.kind
    else {
        panic!("expected where");
    };
    let PatternKind::As {
        pattern: leaf,
        name,
    } = &inner.kind
    else {
        panic!("expected as");
    };
    assert_eq!(name.name, "call");
    assert_eq!(pattern_shape(leaf), "snippet[console.log($message)]");
    assert_eq!(
        shapes(conditions, condition_shape),
        "diagnostic[span=$call, message=string[Use logger.info instead of console.log.], severity=string[warn], fix_kind=string[safe]], rewrite($call, snippet[logger.info($message)])"
    );
}

#[test]
fn parses_dependency_clauses() {
    let file = parse_rule(SHARED_NO_FEATURE_IMPORTS);
    let RuleBody::Dependencies(items) = &file.body else {
        panic!("expected dependencies body");
    };
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].kind, DependencyClauseKind::Forbid);
    assert!(items[0].message.is_some());
    assert_eq!(items[1].kind, DependencyClauseKind::Allow);
    assert!(items[1].message.is_none());
}

#[test]
fn parses_layout_and_files_bodies() {
    let layout = parse_rule(VERTICAL_SLICING_ROOTS);
    let RuleBody::Layout(items) = &layout.body else {
        panic!("expected layout body");
    };
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].require.text, "src/features");
    assert!(items[0].message.is_some());

    let files = parse_rule(FEATURE_FILE_NAMING);
    let RuleBody::Files {
        selector,
        conditions,
    } = &files.body
    else {
        panic!("expected files body");
    };
    assert_eq!(selector.text, "src/features/**");
    assert_eq!(conditions.len(), 2);
}

#[test]
fn parses_nested_index_values() {
    let file = parse_rule(&rule_with(r"pattern `a` where { $x = $list[1][-2] }"));
    assert_eq!(
        body_shape(&file.body),
        "pattern:where(snippet[a]; assign($x, index(index($list; 1); -2)))"
    );
}

#[test]
fn parses_trailing_commas_across_grammar_positions() {
    let rule = parse_rule(
        r#"rule trailing {
  languages = [rust,],
  tags = ["a",],
  pattern and { `a`, } as $x where {
    and { $x <: `a`, },
    register_diagnostic(span = $x, message = "m",),
    if ($x <: `a`) { $x <: `b`, } else { $x <: `c`, },
    $x <: node(a = $x,),
    $x <: program(name = "x",),
    $x <: range(start_line = 1,),
    $x <: `a` where { $x <: [1,], },
  },
}"#,
    );
    assert_eq!(
        shapes(&rule.metadata, meta_shape),
        "languages[rust], tags[a]"
    );
    let RuleBody::Pattern(pattern) = &rule.body else {
        panic!("expected pattern body");
    };
    assert!(pattern_shape(pattern).starts_with("where(as($x, and[snippet[a]]); "));

    let layout = parse_rule(&rule_with(r#"layout { require p"a", }"#));
    assert_eq!(body_shape(&layout.body), "layout[require[a]]");

    let dependencies = parse_rule(&rule_with(r#"dependencies { forbid from p"a" to p"b", }"#));
    assert_eq!(
        body_shape(&dependencies.body),
        "dependencies[forbid[a -> b]]"
    );

    let test = parse_test(
        r#"test trailing {
  valid "trailing" {
    path = p"a",
    entries = [p"a",],
    diagnostics = 1,
    diagnostic(message = "m",),
    output = [file p"a" = "x",],
  },
  parameterized invalid "rows" {
    parameters {
      row "r" { a = "s", },
    },
    source = "x",
  },
}"#,
    );
    assert_eq!(test.cases.len(), 2);
    assert_eq!(
        shapes(&test.cases[0].items, item_shape),
        "path[p[a]], entries[p[a]], diagnostics[int[1]], diagnostic[message=string[m]], output[p[a] = string[x]]"
    );
    assert!(test.cases[1].parameterized);
}

#[test]
fn parses_test_cases_and_assertions() {
    let file = parse_test(TEST_NO_CONSOLE_LOG);
    assert_eq!(file.rule_id.name, "no_console_log");
    assert_eq!(file.cases.len(), 2);
    assert_eq!(file.cases[0].kind, CaseKind::Valid);
    assert!(!file.cases[0].parameterized);
    assert_eq!(file.cases[0].name.value, "accepts logger call");
    assert_eq!(
        shapes(&file.cases[0].items, item_shape),
        "path[p[src/app.ts]], source[text[logger.info(\"ready\");]]"
    );
    assert_eq!(file.cases[1].kind, CaseKind::Invalid);
    assert_eq!(file.cases[1].name.value, "reports console.log");
    assert_eq!(
        shapes(&file.cases[1].items, item_shape),
        "path[p[src/app.ts]], source[text[console.log(\"ready\");]], diagnostic[message=string[Use logger.info instead of console.log.], severity=string[warn], path=p[src/app.ts], start_line=int[1], start_column=int[1], fix_kind=string[safe]], output[text[logger.info(\"ready\");]]"
    );
}

#[test]
fn parses_parameterized_case_rows() {
    let file = parse_test(TEST_PARAMETERIZED_INLINE);
    assert_eq!(file.cases.len(), 1);
    let case = &file.cases[0];
    assert!(case.parameterized);
    assert_eq!(case.kind, CaseKind::Invalid);
    let rows = case
        .items
        .iter()
        .find_map(|item| match &item.kind {
            TestItemKind::Parameters(rows) => Some(rows),
            _ => None,
        })
        .expect("expected parameters block");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].name.value, "string literal");
    assert_eq!(rows[1].entries.len(), 1);
    assert!(matches!(rows[0].entries[0].value, ScalarValue::String(_)));
}

#[test]
fn parses_template_placeholders() {
    let file = parse_test(TEST_PARAMETERIZED_FIXTURE);
    let case = &file.cases[0];
    let fixture = case
        .items
        .iter()
        .find_map(|item| match &item.kind {
            TestItemKind::Fixture(path) => Some(path),
            _ => None,
        })
        .expect("expected fixture entry");
    assert_eq!(fixture.text, "rules/no_console_log.fixture.json");
    let assertion = case
        .items
        .iter()
        .find_map(|item| match &item.kind {
            TestItemKind::Diagnostic(assertion) => Some(assertion),
            _ => None,
        })
        .expect("expected diagnostic");
    let severity = assertion
        .args
        .iter()
        .find(|arg| arg.name.name == "severity")
        .expect("expected severity argument");
    assert!(matches!(
        &severity.value,
        DiagnosticArgValue::Text(TemplateText::Param(param)) if param.name == "severity"
    ));
}

#[test]
fn parses_external_fixture_file_entries() {
    let file = parse_test(TEST_EXTERNAL_FIXTURE);
    let case = &file.cases[0];
    let Some(TestItemKind::File { path, content }) = case.items.first().map(|item| &item.kind)
    else {
        panic!("expected file entry");
    };
    assert!(matches!(
        path,
        TemplatePath::PathPattern(literal) if literal.text == "src/app.ts"
    ));
    assert!(matches!(
        content,
        FileContent::From(TemplatePath::PathPattern(literal))
            if literal.text == "tests/fixtures/console_log.ts"
    ));
}

#[test]
fn parses_multi_file_output_maps_and_diagnostics() {
    let file = parse_test(TEST_MULTI_FILE_OUTPUT);
    let case = &file.cases[0];
    let diagnostic_count = case
        .items
        .iter()
        .filter(|item| matches!(item.kind, TestItemKind::Diagnostic(_)))
        .count();
    assert_eq!(diagnostic_count, 2);
    let files = case
        .items
        .iter()
        .find_map(|item| match &item.kind {
            TestItemKind::OutputMap(files) => Some(files),
            _ => None,
        })
        .expect("expected output map");
    assert_eq!(files.len(), 2);
    assert!(matches!(
        &files[0].path,
        TemplatePath::PathPattern(literal) if literal.text == "src/a.ts"
    ));
    assert!(matches!(
        &files[1].path,
        TemplatePath::PathPattern(literal) if literal.text == "src/b.ts"
    ));
}

#[test]
fn parses_layout_path_null_and_entries() {
    let file = parse_test(TEST_LAYOUT_PATH_NULL);
    assert_eq!(
        shapes(&file.cases[0].items, item_shape),
        "entries[p[src/app.ts]], diagnostic[path=null, message=string[Add at least one test file.], severity=string[error]]"
    );
}

// ---------------------------------------------------------------------------
// Invalid syntax
// ---------------------------------------------------------------------------

#[rstest]
#[case::missing_rule("", "`rule` declaration", "end of file", "")]
#[case::missing_rule_id("rule", "rule identifier", "end of file", "")]
#[case::missing_open_brace("rule r", "`{`", "end of file", "")]
#[case::missing_body("rule r {}", "rule body", "`}`", "}")]
#[case::missing_metadata_comma(r#"rule r { title = "t" }"#, "`,`", "`}`", "}")]
#[case::unknown_metadata_key(
    "rule r { unknown = 1 }",
    "metadata key or rule body",
    "identifier `unknown`",
    "unknown"
)]
#[case::wrong_metadata_type(r"rule r { title = 1, pattern `a` }", "string", "number `1`", "1")]
#[case::missing_languages_bracket(
    r"rule r { languages = rust, pattern `a` }",
    "`[`",
    "identifier `rust`",
    "rust"
)]
#[case::bad_language_identifier(
    r"rule r { languages = [1], pattern `a` }",
    "language identifier",
    "number `1`",
    "1"
)]
#[case::bad_tag_type(r"rule r { tags = [1], pattern `a` }", "string", "number `1`", "1")]
#[case::missing_languages_close(
    r"rule r { languages = [rust pattern `a` } }",
    "`]`",
    "identifier `pattern`",
    "pattern"
)]
#[case::two_bodies(
    r#"rule r { pattern `a`, layout { require p"x" } }"#,
    "`}`",
    "identifier `layout`",
    "layout"
)]
#[case::trailing_tokens(
    r"rule r { pattern `a` } extra",
    "end of file",
    "identifier `extra`",
    "extra"
)]
#[case::unterminated_rule(r"rule r { pattern `a`", "`}`", "end of file", "")]
#[case::empty_layout("rule r { layout {} }", "`require` item", "`}`", "}")]
#[case::layout_non_require_word(
    "rule r { layout { nope } }",
    "`require` item",
    "identifier `nope`",
    "nope"
)]
#[case::layout_bad_path(
    r#"rule r { layout { require "x" } }"#,
    "path pattern",
    "string literal",
    "\"x\""
)]
#[case::layout_message_missing_equals(
    r#"rule r { layout { require p"a" message "m" } }"#,
    "`=`",
    "string literal",
    "\"m\""
)]
#[case::layout_message_type(
    r#"rule r { layout { require p"a" message = 1 } }"#,
    "string",
    "number `1`",
    "1"
)]
#[case::layout_missing_close(r#"rule r { layout { require p"a""#, "`}`", "end of file", "")]
#[case::empty_dependencies("rule r { dependencies {} }", "`forbid` or `allow` clause", "`}`", "}")]
#[case::dependency_unknown_clause(
    r#"rule r { dependencies { nope from p"a" to p"b" } }"#,
    "`forbid` or `allow` clause",
    "identifier `nope`",
    "nope"
)]
#[case::dependency_missing_from(
    r#"rule r { dependencies { forbid p"a" to p"b" } }"#,
    "`from`",
    "path pattern literal",
    r#"p"a""#
)]
#[case::dependency_missing_to(
    r#"rule r { dependencies { forbid from p"a" p"b" } }"#,
    "`to`",
    "path pattern literal",
    r#"p"b""#
)]
#[case::dependency_message_on_allow(
    r#"rule r { dependencies { allow from p"a" to p"b" message = "m" } }"#,
    "`}`",
    "identifier `message`",
    "message"
)]
#[case::dependency_message_type(
    r#"rule r { dependencies { forbid from p"a" to p"b" message = 1 } }"#,
    "string",
    "number `1`",
    "1"
)]
#[case::files_missing_where(r#"rule r { files p"a" }"#, "`where`", "`}`", "}")]
#[case::missing_pattern("rule r { pattern }", "pattern", "`}`", "}")]
#[case::empty_where_conditions("rule r { pattern `a` where {} }", "condition", "`}`", "}")]
#[case::condition_missing_pattern("rule r { pattern `a` where { $x <: } }", "pattern", "`}`", "}")]
#[case::condition_missing_value("rule r { pattern `a` where { $x = } }", "value", "`}`", "}")]
#[case::condition_missing_brace(
    "rule r { pattern `a` where { $x <: `b` $y <: `c` } }",
    "`}`",
    "metavariable `$y`",
    "$y"
)]
#[case::condition_and_missing_brace(
    "rule r { pattern `a` where { and $x <: `b` } }",
    "`{`",
    "metavariable `$x`",
    "$x"
)]
#[case::condition_missing_metavar(
    "rule r { pattern `a` where { $x <: , } }",
    "pattern",
    "`,`",
    ","
)]
#[case::as_rejects_anonymous(
    "rule r { pattern `a` as $_ }",
    "metavariable",
    "anonymous metavariable `$_`",
    "$_"
)]
#[case::as_rejects_spread(
    "rule r { pattern `a` as $... }",
    "metavariable",
    "spread metavariable `$...`",
    "$..."
)]
#[case::limit_requires_integer(
    "rule r { pattern `a` limit 1.5 }",
    "integer limit",
    "number `1.5`",
    "1.5"
)]
#[case::schema_requires_argument("rule r { pattern schema() }", "argument", "`)`", ")")]
#[case::range_requires_argument("rule r { pattern range() }", "argument", "`)`", ")")]
#[case::range_double_comma(
    "rule r { pattern range(start_line = 1,, end_line = 2) }",
    "argument name",
    "`,`",
    ","
)]
#[case::field_missing_equals("rule r { pattern program(field) }", "`=`", "`)`", ")")]
#[case::node_field_missing_equals("rule r { pattern node(pattern) }", "`=`", "`)`", ")")]
#[case::rewrite_missing_target("rule r { pattern `a` => }", "rewrite replacement", "`}`", "}")]
#[case::if_missing_else_pattern(
    "rule r { pattern if ($x <: `a`) `b` else }",
    "pattern",
    "`}`",
    "}"
)]
#[case::list_missing_comma("rule r { pattern [ `a` `b` ] }", "`]`", "snippet literal", "`b`")]
#[case::diagnostic_missing_paren(
    r#"rule r { pattern `a` where { register_diagnostic(span = $x, message = "m" } }"#,
    "`)`",
    "`}`",
    "}"
)]
#[case::bubble_rejects_anonymous(
    r"rule r { pattern bubble($_) { `a` } }",
    "metavariable",
    "anonymous metavariable `$_`",
    "$_"
)]
#[case::regex_capture_not_metavar(
    r#"rule r { pattern r"a"($x, 1) }"#,
    "capture metavariable",
    "number `1`",
    "1"
)]
#[case::regex_capture_missing_paren(r#"rule r { pattern r"a"($x } }"#, "`)`", "`}`", "}")]
#[case::minus_requires_number("rule r { pattern -x }", "number after `-`", "identifier `x`", "x")]
#[case::minus_value_requires_number(
    "rule r { pattern `a` where { $x = - } }",
    "number after `-`",
    "`}`",
    "}"
)]
#[case::index_requires_integer(
    "rule r { pattern `a` where { $x = $list[] } }",
    "integer index",
    "`]`",
    "]"
)]
#[case::index_rejects_decimal(
    "rule r { pattern `a` where { $x = $list[1.5] } }",
    "integer index",
    "number `1.5`",
    "1.5"
)]
#[case::index_missing_bracket("rule r { pattern `a` where { $x = $list[0 } }", "`]`", "`}`", "}")]
#[case::group_missing_paren("rule r { pattern (`a` }", "`)`", "`}`", "}")]
#[case::group_missing_pattern("rule r { pattern () }", "pattern", "`)`", ")")]
#[case::list_missing_bracket("rule r { pattern [ `a` } }", "`]`", "`}`", "}")]
fn rejects_invalid_rule_syntax(
    #[case] source: &str,
    #[case] expected: &str,
    #[case] found: &str,
    #[case] offending: &str,
) {
    assert_rule_syntax_error(source, expected, found, offending);
}

#[rstest]
#[case::missing_test("", "`test` declaration", "end of file", "")]
#[case::missing_rule_id("test", "rule identifier", "end of file", "")]
#[case::missing_open_brace("test t", "`{`", "end of file", "")]
#[case::unknown_case_kind(
    r#"test t { bogus "x" {} }"#,
    "`valid`, `invalid`, or `parameterized`",
    "identifier `bogus`",
    "bogus"
)]
#[case::unknown_parameterized_kind(
    r#"test t { parameterized bogus "x" {} }"#,
    "`valid` or `invalid`",
    "identifier `bogus`",
    "bogus"
)]
#[case::empty_parameterized_case(
    r#"test t { parameterized valid "x" {} }"#,
    "parameterized case entry",
    "`}`",
    "}"
)]
#[case::missing_case_name(r"test t { valid { } }", "case name", "`{`", "{")]
#[case::missing_case_brace(r#"test t { valid "x" }"#, "`{`", "`}`", "}")]
#[case::unknown_fixture_entry(
    r#"test t { valid "x" { bogus = 1 } }"#,
    "fixture entry",
    "identifier `bogus`",
    "bogus"
)]
#[case::case_kind_rejects_fixture_entry(
    r#"test t { fixture = p"x" }"#,
    "`valid`, `invalid`, or `parameterized`",
    "identifier `fixture`",
    "fixture"
)]
#[case::plain_case_rejects_fixture_entry(
    r#"test t { valid "x" { fixture = p"x" } }"#,
    "fixture entry",
    "identifier `fixture`",
    "fixture"
)]
#[case::plain_case_rejects_parameters(
    r#"test t { valid "x" { parameters {} } }"#,
    "fixture entry",
    "identifier `parameters`",
    "parameters"
)]
#[case::path_requires_template_path(
    r#"test t { valid "x" { path = "p" } }"#,
    "template path",
    "string literal",
    "\"p\""
)]
#[case::source_requires_template_text(
    r#"test t { valid "x" { source = 1 } }"#,
    "template text",
    "number `1`",
    "1"
)]
#[case::diagnostics_requires_template_int(
    r#"test t { valid "x" { diagnostics = p"a" } }"#,
    "template integer",
    "path pattern literal",
    r#"p"a""#
)]
#[case::diagnostics_rejects_decimal(
    r#"test t { valid "x" { diagnostics = 1.5 } }"#,
    "integer",
    "number `1.5`",
    "1.5"
)]
#[case::diagnostic_requires_argument(
    r#"test t { valid "x" { diagnostic() } }"#,
    "diagnostic argument",
    "`)`",
    ")"
)]
#[case::diagnostic_unknown_argument(
    r#"test t { valid "x" { diagnostic(unknown = 1) } }"#,
    "diagnostic argument",
    "identifier `unknown`",
    "unknown"
)]
#[case::diagnostic_missing_paren(
    r#"test t { valid "x" { diagnostic(message = "m" } }"#,
    "`)`",
    "`}`",
    "}"
)]
#[case::diagnostic_message_template(
    r#"test t { valid "x" { diagnostic(message = 1) } }"#,
    "template text",
    "number `1`",
    "1"
)]
#[case::diagnostic_path_template(
    r#"test t { valid "x" { diagnostic(path = 1) } }"#,
    "template path",
    "number `1`",
    "1"
)]
#[case::diagnostic_line_template(
    r#"test t { valid "x" { diagnostic(start_line = "1") } }"#,
    "template integer",
    "string literal",
    "\"1\""
)]
#[case::support_requires_file_keyword(
    r#"test t { valid "x" { support p"a" = "b" } }"#,
    "`file`",
    "path pattern literal",
    r#"p"a""#
)]
#[case::file_requires_equals_or_from(
    r#"test t { valid "x" { file p"a" p"b" } }"#,
    "`=` or `from`",
    "path pattern literal",
    r#"p"b""#
)]
#[case::output_map_requires_equals(
    r#"test t { valid "x" { output = [file p"a" "b"] } }"#,
    "`=`",
    "string literal",
    "\"b\""
)]
#[case::output_map_requires_file_keyword(
    r#"test t { valid "x" { output = [p"a" = "b"] } }"#,
    "`file` output",
    "path pattern literal",
    r#"p"a""#
)]
#[case::entries_requires_template_path(
    r#"test t { valid "x" { entries = [1] } }"#,
    "template path",
    "number `1`",
    "1"
)]
#[case::parameters_requires_row(
    r#"test t { parameterized valid "x" { parameters { bogus "r" { a = "1" } } } }"#,
    "`row`",
    "identifier `bogus`",
    "bogus"
)]
#[case::row_requires_name(
    r#"test t { parameterized valid "x" { parameters { row { } } } }"#,
    "row name",
    "`{`",
    "{"
)]
#[case::row_requires_brace(
    r#"test t { parameterized valid "x" { parameters { row "r" } } }"#,
    "`{`",
    "`}`",
    "}"
)]
#[case::row_entry_requires_equals(
    r#"test t { parameterized valid "x" { parameters { row "r" { a } } } }"#,
    "`=`",
    "`}`",
    "}"
)]
#[case::row_entry_requires_scalar(
    r#"test t { parameterized valid "x" { parameters { row "r" { a = } } } }"#,
    "scalar value",
    "`}`",
    "}"
)]
#[case::missing_case_close(r#"test t { valid "x" { source = "a" }"#, "`}`", "end of file", "")]
#[case::trailing_tokens(
    r#"test t { valid "x" { source = "a" } } extra"#,
    "end of file",
    "identifier `extra`",
    "extra"
)]
fn rejects_invalid_test_syntax(
    #[case] source: &str,
    #[case] expected: &str,
    #[case] found: &str,
    #[case] offending: &str,
) {
    assert_test_syntax_error(source, expected, found, offending);
}

#[test]
fn reports_syntax_error_positions_across_lines() {
    let source = "rule r {\n  pattern `a`,\n  layout { require p\"x\" }\n}";
    let error = parse_rule_file(source).expect_err("rule should fail to parse");
    let error = syntax_error(error);
    assert_eq!(error.expected, "`}`");
    assert_eq!(error.found, "identifier `layout`");
    assert_eq!((error.span.start.line, error.span.start.column), (3, 3));
    assert_eq!((error.span.end.line, error.span.end.column), (3, 9));
    assert_eq!(
        &source[error.span.start.offset..error.span.end.offset],
        "layout"
    );
}

#[test]
fn surfaces_lexical_errors_with_span_and_message() {
    let source = "rule r { pattern \"open }";
    let error = parse_rule_file(source).expect_err("should fail to parse");
    let ParseError::Lex(lex) = error else {
        panic!("expected lexical error");
    };
    assert_eq!(lex.kind, LexErrorKind::Unterminated(Unterminated::String));
    let start = source.find('"').expect("quote");
    assert_eq!(
        lex.span,
        Span::new(
            position_at(source, start),
            position_at(source, source.len())
        )
    );
    assert_eq!(lex.to_string(), "unterminated string literal");
}

#[test]
fn parses_rule_with_surrounding_trivia() {
    let source = "\n// leading comment\nrule r {\n  pattern `a`,\n}\n/* trailing */\n";
    let file = parse_rule(source);
    let rule_start = source.find("rule").expect("rule keyword");
    let closing = source.find('}').expect("closing brace");
    assert_eq!(file.span.start.offset, rule_start);
    assert_eq!(file.span.end.offset, closing + 1);
    assert_eq!(file.span.start, position_at(source, rule_start));
    assert_eq!(file.span.end, position_at(source, closing + 1));
}
