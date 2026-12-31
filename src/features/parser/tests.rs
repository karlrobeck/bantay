use rstest::rstest;

use crate::features::parser::ast::{
    ConditionKind, DependencyClauseKind, MetaEntry, PatternKind, RuleBody, RuleFile, ValueKind,
};
use crate::features::parser::error::{ParseError, SyntaxError};
use crate::features::parser::fixtures::{
    DATA_OBJECT_REQUIRES_NAME, FEATURE_FILE_NAMING, HARD_CODED_URL, HTML_BUTTON_REQUIRES_TYPE,
    HTML_IMG_REQUIRES_ALT, LOWERCASE_PATH_KEYS, NO_ANY_PARAMETERS, NO_CONSOLE_IN_MAIN,
    NO_CONSOLE_LOG, NO_EVAL, NO_EVAL_TAGGED, NO_LOG_FILES_IN_SRC, NO_LOOSE_EQUALITY, NO_UNWRAP,
    OPENAPI_MATCHES_SCHEMA, OPENAPI_OPERATION_SUMMARY, PREFER_LOGGER, REQUIRED_AGENTS_MD,
    SELF_COMPARISON, SHARED_NO_FEATURE_IMPORTS, SHARED_NO_FEATURE_IMPORTS_RUST,
    SHORT_FUNCTION_NAMES, TEST_EXTERNAL_FIXTURE, TEST_MULTI_FILE_OUTPUT, TEST_NO_CONSOLE_LOG,
    TEST_PARAMETERIZED_FIXTURE, TEST_PARAMETERIZED_INLINE, VERTICAL_SLICING_LAYOUT,
    VERTICAL_SLICING_ROOTS,
};
use crate::features::parser::test_ast::{
    CaseKind, DiagnosticArgValue, FileContent, ScalarValue, TemplatePath, TemplateText, TestFile,
    TestItemKind,
};
use crate::features::parser::{parse_rule_file, parse_test_file};
use crate::features::tokenizer::error::{LexErrorKind, Unterminated};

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

fn assert_rule_syntax_error(source: &str, expected: &str, offending: &str) {
    let error = parse_rule_file(source).expect_err("rule should fail to parse");
    let error = syntax_error(error);
    assert_eq!(error.expected, expected);
    let text = &source[error.span.start.offset..error.span.end.offset];
    assert_eq!(text, offending);
}

fn assert_test_syntax_error(source: &str, expected: &str, offending: &str) {
    let error = parse_test_file(source).expect_err("test file should fail to parse");
    let error = syntax_error(error);
    assert_eq!(error.expected, expected);
    let text = &source[error.span.start.offset..error.span.end.offset];
    assert_eq!(text, offending);
}

#[rstest]
#[case::no_console_log("no_console_log", NO_CONSOLE_LOG)]
#[case::no_eval("no_eval", NO_EVAL)]
#[case::no_eval_tagged("no_eval_tagged", NO_EVAL_TAGGED)]
#[case::self_comparison("self_comparison", SELF_COMPARISON)]
#[case::no_unwrap("no_unwrap", NO_UNWRAP)]
#[case::short_function_names("short_function_names", SHORT_FUNCTION_NAMES)]
#[case::data_object_requires_name("data_object_requires_name", DATA_OBJECT_REQUIRES_NAME)]
#[case::html_button_requires_type("html_button_requires_type", HTML_BUTTON_REQUIRES_TYPE)]
#[case::openapi_operation_summary("openapi_operation_summary", OPENAPI_OPERATION_SUMMARY)]
#[case::lowercase_path_keys("lowercase_path_keys", LOWERCASE_PATH_KEYS)]
#[case::html_img_requires_alt("html_img_requires_alt", HTML_IMG_REQUIRES_ALT)]
#[case::openapi_matches_schema("openapi_matches_schema", OPENAPI_MATCHES_SCHEMA)]
#[case::hard_coded_url("hard_coded_url", HARD_CODED_URL)]
#[case::no_any_parameters("no_any_parameters", NO_ANY_PARAMETERS)]
#[case::no_console_in_main("no_console_in_main", NO_CONSOLE_IN_MAIN)]
#[case::no_loose_equality("no_loose_equality", NO_LOOSE_EQUALITY)]
#[case::prefer_logger("prefer_logger", PREFER_LOGGER)]
#[case::required_agents_md("required_agents_md", REQUIRED_AGENTS_MD)]
#[case::vertical_slicing_roots("vertical_slicing_roots", VERTICAL_SLICING_ROOTS)]
#[case::vertical_slicing_layout("vertical_slicing_layout", VERTICAL_SLICING_LAYOUT)]
#[case::feature_file_naming("feature_file_naming", FEATURE_FILE_NAMING)]
#[case::no_log_files_in_src("no_log_files_in_src", NO_LOG_FILES_IN_SRC)]
#[case::shared_no_feature_imports("shared_no_feature_imports", SHARED_NO_FEATURE_IMPORTS)]
#[case::shared_no_feature_imports_rust(
    "shared_no_feature_imports_rust",
    SHARED_NO_FEATURE_IMPORTS_RUST
)]
fn parses_wiki_rule_examples(#[case] expected_id: &str, #[case] source: &str) {
    let file = parse_rule(source);
    assert_eq!(file.rule_id.name, expected_id);
}

#[rstest]
#[case::no_console_log(TEST_NO_CONSOLE_LOG, 2)]
#[case::parameterized_inline(TEST_PARAMETERIZED_INLINE, 1)]
#[case::parameterized_fixture(TEST_PARAMETERIZED_FIXTURE, 1)]
#[case::external_fixture(TEST_EXTERNAL_FIXTURE, 1)]
#[case::multi_file_output(TEST_MULTI_FILE_OUTPUT, 1)]
fn parses_wiki_test_examples(#[case] source: &str, #[case] expected_cases: usize) {
    let file = parse_test(source);
    assert_eq!(file.rule_id.name, "no_console_log");
    assert_eq!(file.cases.len(), expected_cases);
}

#[test]
fn parses_all_metadata_entries() {
    let file = parse_rule(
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
    );
    assert_eq!(file.metadata.len(), 7);
    assert!(matches!(&file.metadata[0], MetaEntry::Title(lit) if lit.value == "T"));
    assert!(matches!(&file.metadata[1], MetaEntry::Description(lit) if lit.value == "D"));
    assert!(matches!(&file.metadata[2], MetaEntry::Level(lit) if lit.value == "warn"));
    assert!(matches!(
        &file.metadata[3],
        MetaEntry::Languages(items)
            if items.len() == 2 && items[0].name == "rust" && items[1].name == "typescript"
    ));
    assert!(matches!(&file.metadata[4], MetaEntry::Tags(items) if items.len() == 2));
    assert!(matches!(&file.metadata[5], MetaEntry::Profile(ident) if ident.name == "openapi"));
    assert!(matches!(file.metadata[6], MetaEntry::ResolveRefs(true)));
}

#[test]
fn accepts_empty_and_trailing_comma_forms() {
    let file = parse_rule(
        r"rule forms {
  languages = [],
  tags = [],
  pattern and { `a`, `b`, },
}",
    );
    assert!(matches!(&file.metadata[0], MetaEntry::Languages(items) if items.is_empty()));
    assert!(matches!(&file.metadata[1], MetaEntry::Tags(items) if items.is_empty()));
}

#[rstest]
#[case::not(r"not `a`")]
#[case::maybe(r"maybe `a`")]
#[case::contains(r"contains `a`")]
#[case::within(r"within `a`")]
#[case::after(r"after `a`")]
#[case::before(r"before `a`")]
#[case::and(r"and { `a`, `b` }")]
#[case::or(r"or { `a`, `b` }")]
#[case::empty_and(r"and {}")]
#[case::empty_or(r"or {}")]
#[case::any(r"any { `a` }")]
#[case::some(r"some { `a` }")]
#[case::every(r"every { `a` }")]
#[case::if_else(r"if ($x <: `a`) `b` else `c`")]
#[case::if_only(r"if ($x <: `a`) `b`")]
#[case::bubble(r"bubble { `a` }")]
#[case::bubble_inherit(r"bubble($x, $y) { `a` }")]
#[case::sequential(r"sequential { `a`, `b` }")]
#[case::empty_sequential(r"sequential {}")]
#[case::range(r"range(start_line = 1, end_line = 3)")]
#[case::range_trailing_comma(r"range(start_line = 1,)")]
#[case::program_empty(r"program()")]
#[case::program_fields(r#"program(name = "x")"#)]
#[case::node_empty(r"node()")]
#[case::node_fields(r"node(field = $x)")]
#[case::node_keyword_field_names(r#"node(pattern = $x, if = true, else = "e")"#)]
#[case::schema(r#"schema(file = p"schemas/app.schema.json")"#)]
#[case::schema_dialect(r#"schema(file = p"a.json", dialect = "draft-07")"#)]
#[case::snippet(r"`a`")]
#[case::language_snippet(r#"rust"a""#)]
#[case::path_pattern(r#"p"src/**""#)]
#[case::jsonpath(r#"jp"$.a""#)]
#[case::xpath(r#"xp"//a""#)]
#[case::regex(r#"r"a""#)]
#[case::regex_empty_captures(r#"r"a"()"#)]
#[case::regex_captures(r#"r"a"($x, $y)"#)]
#[case::string(r#""s""#)]
#[case::number(r"1")]
#[case::decimal(r"1.5")]
#[case::negative_number(r"-1")]
#[case::negative_decimal(r"-1.5")]
#[case::bool_true(r"true")]
#[case::bool_false(r"false")]
#[case::null(r"null")]
#[case::metavar(r"$x")]
#[case::braced_metavar(r"${x}")]
#[case::anon_metavar(r"$_")]
#[case::spread_metavar(r"$...")]
#[case::dot(r".")]
#[case::empty_list(r"[]")]
#[case::list_pattern(r"[`a`, $x,]")]
#[case::grouping(r"(not `a`)")]
#[case::as_binding(r"`a` as $x")]
#[case::where_block(r"`a` where { $x <: `b` }")]
#[case::limit(r"`a` limit 5")]
#[case::rewrite_snippet(r"`a` => `b`")]
#[case::rewrite_metavar(r"`a` => $x")]
#[case::rewrite_delete(r"`a` => .")]
#[case::rewrite_language_snippet(r#"typescript"a" => typescript"b""#)]
#[case::postfix_chain(r"`a` as $x where { $x <: `b` } limit 2")]
#[case::nested_combinators(r"and { contains bubble { `a` }, maybe `b` }")]
fn parses_each_pattern_form(#[case] pattern: &str) {
    let file = pattern_rule(pattern);
    assert!(matches!(file.body, RuleBody::Pattern(_)));
}

#[rstest]
#[case::not(r"! $x <: `a`")]
#[case::and(r"and { $x <: `a`, $y <: `b` }")]
#[case::or(r"or { $x <: `a` }")]
#[case::if_else(r"if ($x <: `a`) { $y <: `b` } else { $y <: `c` }")]
#[case::if_only(r"if ($x <: `a`) { $y <: `b` }")]
#[case::match_condition(r"$x <: `a`")]
#[case::assign_int(r"$x = 1")]
#[case::assign_string(r#"$x = "s""#)]
#[case::assign_negative(r"$x = -1")]
#[case::assign_list(r"$x = [1, 2]")]
#[case::assign_index(r"$x = $list[0]")]
#[case::assign_negative_index(r"$x = $list[-1]")]
#[case::assign_bool(r"$x = true")]
#[case::assign_null(r"$x = null")]
#[case::assign_path(r#"$x = p"a/**""#)]
#[case::assign_decimal(r"$x = 1.5")]
#[case::append_string(r#"$x += "s""#)]
#[case::append_number(r"$x += 1")]
#[case::rewrite_snippet(r"$x => `b`")]
#[case::rewrite_delete(r"$x => .")]
#[case::rewrite_metavar(r"$x => $y")]
#[case::diagnostic_empty(r"register_diagnostic()")]
#[case::diagnostic_args(
    r#"register_diagnostic(span = $x, message = "m", severity = "warn", fix_kind = "safe")"#
)]
#[case::guarded_path_pattern(r#"$x <: not (p"src/**" where { $x <: "a" })"#)]
#[case::postfix_subject(r"$x as $y <: `a`")]
#[case::nested_combinators(r"and { or { $x <: `a` }, ! $y <: `b` }")]
fn parses_condition_forms(#[case] condition: &str) {
    let file = condition_rule(condition);
    assert!(matches!(file.body, RuleBody::Pattern(_)));
}

#[rstest]
#[case::files_simple(r#"files p"src/**" where { $filename <: p"src/**" }"#)]
#[case::files_nested_conditions(
    r#"files p"src/**" where { ! $filename <: or { p"src/features/**", p"src/shared/**" }, register_diagnostic(path = $filename, message = "m") }"#
)]
#[case::layout_one(r#"layout { require p"AGENTS.md" }"#)]
#[case::layout_message(r#"layout { require p"AGENTS.md" message = "m", }"#)]
#[case::layout_multiple(r#"layout { require p"a", require p"b" message = "m", }"#)]
#[case::dependencies_forbid(
    r#"dependencies { forbid from p"src/shared/**" to p"src/features/**" }"#
)]
#[case::dependencies_mixed(
    r#"dependencies { forbid from p"src/shared/**" to p"src/features/**" message = "m", allow from p"src/shared/**" to p"src/features/shared-contract/**", }"#
)]
fn parses_rule_bodies(#[case] body: &str) {
    parse_rule(&rule_with(body));
}

#[test]
fn parses_no_console_log_structure() {
    let file = parse_rule(NO_CONSOLE_LOG);
    assert_eq!(file.rule_id.name, "no_console_log");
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
    assert!(matches!(leaf.kind, PatternKind::Snippet(_)));
    assert_eq!(conditions.len(), 2);
    assert!(matches!(
        conditions[0].kind,
        ConditionKind::DiagnosticCall(_)
    ));
    assert!(matches!(conditions[1].kind, ConditionKind::Rewrite { .. }));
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
    let RuleBody::Pattern(pattern) = &file.body else {
        panic!("expected pattern body");
    };
    let PatternKind::Where { conditions, .. } = &pattern.kind else {
        panic!("expected where");
    };
    let ConditionKind::Assign { value, .. } = &conditions[0].kind else {
        panic!("expected assign");
    };
    let ValueKind::Index { base, index } = &value.kind else {
        panic!("expected index");
    };
    assert!(index.negative);
    assert_eq!(index.text, "2");
    assert!(matches!(base.kind, ValueKind::Index { .. }));
}

#[rstest]
#[case::missing_rule("", "`rule` declaration", "")]
#[case::missing_rule_id("rule", "rule identifier", "")]
#[case::missing_open_brace("rule r", "`{`", "")]
#[case::missing_body("rule r {}", "rule body", "}")]
#[case::missing_metadata_comma(r#"rule r { title = "t" }"#, "`,`", "}")]
#[case::unknown_metadata_key("rule r { unknown = 1 }", "metadata key or rule body", "unknown")]
#[case::wrong_metadata_type(r"rule r { title = 1, pattern `a` }", "string", "1")]
#[case::two_bodies(r#"rule r { pattern `a`, layout { require p"x" } }"#, "`}`", "layout")]
#[case::trailing_tokens(r"rule r { pattern `a` } extra", "end of file", "extra")]
#[case::unterminated_rule(r"rule r { pattern `a`", "`}`", "")]
#[case::empty_layout("rule r { layout {} }", "`require` item", "}")]
#[case::layout_message_type(r#"rule r { layout { require p"a" message = 1 } }"#, "string", "1")]
#[case::empty_dependencies("rule r { dependencies {} }", "`forbid` or `allow` clause", "}")]
#[case::dependency_missing_from(
    r#"rule r { dependencies { forbid p"a" to p"b" } }"#,
    "`from`",
    r#"p"a""#
)]
#[case::dependency_message_on_allow(
    r#"rule r { dependencies { allow from p"a" to p"b" message = "m" } }"#,
    "`}`",
    "message"
)]
#[case::files_missing_where(r#"rule r { files p"a" }"#, "`where`", "}")]
#[case::missing_pattern("rule r { pattern }", "pattern", "}")]
#[case::empty_where_conditions("rule r { pattern `a` where {} }", "condition", "}")]
#[case::condition_missing_pattern("rule r { pattern `a` where { $x <: } }", "pattern", "}")]
#[case::condition_missing_value("rule r { pattern `a` where { $x = } }", "value", "}")]
#[case::condition_missing_brace(
    "rule r { pattern `a` where { $x <: `b` $y <: `c` } }",
    "`}`",
    "$y"
)]
#[case::condition_and_missing_brace("rule r { pattern `a` where { and $x <: `b` } }", "`{`", "$x")]
#[case::as_rejects_anonymous("rule r { pattern `a` as $_ }", "metavariable", "$_")]
#[case::as_rejects_spread("rule r { pattern `a` as $... }", "metavariable", "$...")]
#[case::limit_requires_integer("rule r { pattern `a` limit 1.5 }", "integer limit", "1.5")]
#[case::schema_requires_argument("rule r { pattern schema() }", "argument", ")")]
#[case::range_requires_argument("rule r { pattern range() }", "argument", ")")]
#[case::range_double_comma(
    "rule r { pattern range(start_line = 1,, end_line = 2) }",
    "argument name",
    ","
)]
#[case::field_missing_equals("rule r { pattern program(field) }", "`=`", ")")]
#[case::node_field_missing_equals("rule r { pattern node(pattern) }", "`=`", ")")]
#[case::rewrite_missing_target("rule r { pattern `a` => }", "rewrite replacement", "}")]
#[case::if_missing_else_pattern("rule r { pattern if ($x <: `a`) `b` else }", "pattern", "}")]
#[case::list_missing_comma("rule r { pattern [ `a` `b` ] }", "`]`", "`b`")]
#[case::diagnostic_missing_paren(
    r#"rule r { pattern `a` where { register_diagnostic(span = $x, message = "m" } }"#,
    "`)`",
    "}"
)]
fn rejects_invalid_rule_syntax(
    #[case] source: &str,
    #[case] expected: &str,
    #[case] offending: &str,
) {
    assert_rule_syntax_error(source, expected, offending);
}

#[rstest]
#[case::missing_test("", "`test` declaration", "")]
#[case::missing_rule_id("test", "rule identifier", "")]
#[case::missing_open_brace("test t", "`{`", "")]
#[case::unknown_case_kind(
    r#"test t { bogus "x" {} }"#,
    "`valid`, `invalid`, or `parameterized`",
    "bogus"
)]
#[case::unknown_parameterized_kind(
    r#"test t { parameterized bogus "x" {} }"#,
    "`valid` or `invalid`",
    "bogus"
)]
#[case::empty_parameterized_case(
    r#"test t { parameterized valid "x" {} }"#,
    "parameterized case entry",
    "}"
)]
#[case::unknown_fixture_entry(r#"test t { valid "x" { bogus = 1 } }"#, "fixture entry", "bogus")]
#[case::fixture_entry_outside_parameterized(
    r#"test t { fixture = p"x" }"#,
    "`valid`, `invalid`, or `parameterized`",
    "fixture"
)]
#[case::path_requires_template_path(
    r#"test t { valid "x" { path = "p" } }"#,
    "template path",
    r#""p""#
)]
#[case::source_requires_template_text(
    r#"test t { valid "x" { source = 1 } }"#,
    "template text",
    "1"
)]
#[case::diagnostics_requires_template_int(
    r#"test t { valid "x" { diagnostics = p"a" } }"#,
    "template integer",
    r#"p"a""#
)]
#[case::diagnostics_rejects_decimal(
    r#"test t { valid "x" { diagnostics = 1.5 } }"#,
    "integer",
    "1.5"
)]
#[case::diagnostic_requires_argument(
    r#"test t { valid "x" { diagnostic() } }"#,
    "diagnostic argument",
    ")"
)]
#[case::diagnostic_unknown_argument(
    r#"test t { valid "x" { diagnostic(unknown = 1) } }"#,
    "diagnostic argument",
    "unknown"
)]
#[case::diagnostic_message_template(
    r#"test t { valid "x" { diagnostic(message = 1) } }"#,
    "template text",
    "1"
)]
#[case::diagnostic_path_template(
    r#"test t { valid "x" { diagnostic(path = 1) } }"#,
    "template path",
    "1"
)]
#[case::diagnostic_line_template(
    r#"test t { valid "x" { diagnostic(start_line = "1") } }"#,
    "template integer",
    r#""1""#
)]
#[case::support_requires_file_keyword(
    r#"test t { valid "x" { support p"a" = "b" } }"#,
    "`file`",
    r#"p"a""#
)]
#[case::file_requires_equals_or_from(
    r#"test t { valid "x" { file p"a" p"b" } }"#,
    "`=` or `from`",
    r#"p"b""#
)]
#[case::output_map_requires_equals(
    r#"test t { valid "x" { output = [file p"a" "b"] } }"#,
    "`=`",
    r#""b""#
)]
#[case::output_map_requires_file_keyword(
    r#"test t { valid "x" { output = [p"a" = "b"] } }"#,
    "`file` output",
    r#"p"a""#
)]
#[case::entries_requires_template_path(
    r#"test t { valid "x" { entries = [1] } }"#,
    "template path",
    "1"
)]
#[case::parameters_requires_row(
    r#"test t { parameterized valid "x" { parameters { bogus "r" { a = "1" } } } }"#,
    "`row`",
    "bogus"
)]
#[case::row_entry_requires_equals(
    r#"test t { parameterized valid "x" { parameters { row "r" { a } } } }"#,
    "`=`",
    "}"
)]
#[case::row_entry_requires_scalar(
    r#"test t { parameterized valid "x" { parameters { row "r" { a = } } } }"#,
    "scalar value",
    "}"
)]
fn rejects_invalid_test_syntax(
    #[case] source: &str,
    #[case] expected: &str,
    #[case] offending: &str,
) {
    assert_test_syntax_error(source, expected, offending);
}

#[test]
fn surfaces_lexical_errors_as_parse_errors() {
    let error = parse_rule_file("rule r { pattern \"open }").expect_err("should fail to parse");
    let ParseError::Lex(lex) = error else {
        panic!("expected lexical error");
    };
    assert_eq!(lex.kind, LexErrorKind::Unterminated(Unterminated::String));
}

#[test]
fn parses_test_cases_and_assertions() {
    let file = parse_test(TEST_NO_CONSOLE_LOG);
    assert_eq!(file.rule_id.name, "no_console_log");
    assert_eq!(file.cases.len(), 2);
    assert_eq!(file.cases[0].kind, CaseKind::Valid);
    assert!(!file.cases[0].parameterized);
    assert_eq!(file.cases[1].kind, CaseKind::Invalid);
    assert!(
        file.cases[1]
            .items
            .iter()
            .any(|item| matches!(item.kind, TestItemKind::Diagnostic(_)))
    );
    assert!(file.cases[1].items.iter().any(|item| matches!(
        &item.kind,
        TestItemKind::OutputText(TemplateText::Text(literal))
            if literal.value == "logger.info(\"ready\");"
    )));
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
fn parses_multi_file_output_maps() {
    let file = parse_test(TEST_MULTI_FILE_OUTPUT);
    let case = &file.cases[0];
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
