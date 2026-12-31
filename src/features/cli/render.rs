//! Deterministic indented-tree rendering of parsed rule and test ASTs.

use std::fmt::Write as _;

use crate::features::parser::ast::{
    Condition, ConditionKind, DependencyClauseKind, Field, Ident, MetaEntry, NamedArg,
    NumberLiteral, Pattern, PatternKind, RegexLiteral, RewriteTarget, RuleBody, RuleFile,
    SnippetLiteral, Value, ValueKind,
};
use crate::features::parser::test_ast::{
    CaseKind, DiagnosticArg, DiagnosticArgValue, FileContent, ParamRef, ParameterRow, ScalarValue,
    TemplateInt, TemplatePath, TemplateText, TestCase, TestFile, TestItem, TestItemKind,
    TextLiteral,
};
use crate::shared::span::Span;

/// Renders a parsed rule file as a deterministic indented tree.
pub(super) fn render_rule_file(file: &RuleFile) -> String {
    let mut printer = Printer::new();
    printer.line(&format!("RuleFile {}", file.rule_id.name), file.span);
    printer.indented(|printer| {
        for entry in &file.metadata {
            render_meta(printer, entry);
        }
        render_body(printer, &file.body);
    });
    printer.out
}

/// Renders a parsed test file as a deterministic indented tree.
pub(super) fn render_test_file(file: &TestFile) -> String {
    let mut printer = Printer::new();
    printer.line(&format!("TestFile {}", file.rule_id.name), file.span);
    printer.indented(|printer| {
        for case in &file.cases {
            render_case(printer, case);
        }
    });
    printer.out
}

struct Printer {
    out: String,
    depth: usize,
}

impl Printer {
    const fn new() -> Self {
        Self {
            out: String::new(),
            depth: 0,
        }
    }

    fn indent(&mut self) {
        for _ in 0..self.depth {
            self.out.push_str("  ");
        }
    }

    fn plain(&mut self, label: &str) {
        self.indent();
        self.out.push_str(label);
        self.out.push('\n');
    }

    fn line(&mut self, label: &str, span: Span) {
        self.indent();
        let _ = writeln!(self.out, "{label} @{span}");
    }

    fn indented(&mut self, render: impl FnOnce(&mut Self)) {
        self.depth += 1;
        render(self);
        self.depth -= 1;
    }
}

fn number_text(number: &NumberLiteral) -> String {
    if number.negative {
        format!("-{}", number.text)
    } else {
        number.text.clone()
    }
}

fn render_meta(printer: &mut Printer, entry: &MetaEntry) {
    match entry {
        MetaEntry::Title(literal) => {
            printer.line(&format!("Title {:?}", literal.value), literal.span);
        }
        MetaEntry::Description(literal) => {
            printer.line(&format!("Description {:?}", literal.value), literal.span);
        }
        MetaEntry::Level(literal) => {
            printer.line(&format!("Level {:?}", literal.value), literal.span);
        }
        MetaEntry::Languages(items) => {
            printer.plain("Languages");
            printer.indented(|printer| {
                for item in items {
                    printer.line(&format!("Language {}", item.name), item.span);
                }
            });
        }
        MetaEntry::Tags(items) => {
            printer.plain("Tags");
            printer.indented(|printer| {
                for item in items {
                    printer.line(&format!("Tag {:?}", item.value), item.span);
                }
            });
        }
        MetaEntry::Profile(ident) => {
            printer.line(&format!("Profile {}", ident.name), ident.span);
        }
        MetaEntry::ResolveRefs(value) => {
            printer.plain(&format!("ResolveRefs {value}"));
        }
    }
}

fn render_body(printer: &mut Printer, body: &RuleBody) {
    match body {
        RuleBody::Pattern(pattern) => render_pattern(printer, pattern),
        RuleBody::Files {
            selector,
            conditions,
        } => {
            printer.plain("Files");
            printer.indented(|printer| {
                printer.line(&format!("PathPattern {:?}", selector.text), selector.span);
                printer.plain("Conditions");
                printer.indented(|printer| {
                    for condition in conditions {
                        render_condition(printer, condition);
                    }
                });
            });
        }
        RuleBody::Layout(items) => {
            printer.plain("Layout");
            printer.indented(|printer| {
                for item in items {
                    let mut label = format!("Require {:?}", item.require.text);
                    if let Some(message) = &item.message {
                        let _ = write!(label, " message {:?}", message.value);
                    }
                    printer.line(&label, item.span);
                }
            });
        }
        RuleBody::Dependencies(items) => {
            printer.plain("Dependencies");
            printer.indented(|printer| {
                for item in items {
                    let keyword = match item.kind {
                        DependencyClauseKind::Forbid => "Forbid",
                        DependencyClauseKind::Allow => "Allow",
                    };
                    let mut label =
                        format!("{keyword} from {:?} to {:?}", item.from.text, item.to.text);
                    if let Some(message) = &item.message {
                        let _ = write!(label, " message {:?}", message.value);
                    }
                    printer.line(&label, item.span);
                }
            });
        }
    }
}

fn snippet_label(literal: &SnippetLiteral) -> String {
    literal.language.map_or_else(
        || format!("Snippet {:?}", literal.text),
        |language| format!("Snippet {} {:?}", language.as_str(), literal.text),
    )
}

fn render_pattern(printer: &mut Printer, pattern: &Pattern) {
    match &pattern.kind {
        PatternKind::Not(inner) => render_prefix(printer, "Not", pattern.span, inner),
        PatternKind::Maybe(inner) => render_prefix(printer, "Maybe", pattern.span, inner),
        PatternKind::Contains(inner) => render_prefix(printer, "Contains", pattern.span, inner),
        PatternKind::Within(inner) => render_prefix(printer, "Within", pattern.span, inner),
        PatternKind::After(inner) => render_prefix(printer, "After", pattern.span, inner),
        PatternKind::Before(inner) => render_prefix(printer, "Before", pattern.span, inner),
        PatternKind::Any(inner) => render_prefix(printer, "Any", pattern.span, inner),
        PatternKind::Some(inner) => render_prefix(printer, "Some", pattern.span, inner),
        PatternKind::Every(inner) => render_prefix(printer, "Every", pattern.span, inner),
        PatternKind::And(items) => render_pattern_list(printer, "And", pattern.span, items),
        PatternKind::Or(items) => render_pattern_list(printer, "Or", pattern.span, items),
        PatternKind::Sequential(items) => {
            render_pattern_list(printer, "Sequential", pattern.span, items);
        }
        PatternKind::If {
            condition,
            then_branch,
            else_branch,
        } => render_if_pattern(
            printer,
            pattern.span,
            condition,
            then_branch,
            else_branch.as_deref(),
        ),
        PatternKind::Bubble { inherited, body } => {
            render_bubble_pattern(printer, pattern.span, inherited, body);
        }
        PatternKind::Range(args) => {
            render_args_pattern(printer, "Range", pattern.span, args);
        }
        PatternKind::Program(fields) => {
            render_fields_pattern(printer, "Program", pattern.span, fields);
        }
        PatternKind::Node { kind, fields } => {
            render_fields_pattern(
                printer,
                &format!("Node {}", kind.name),
                pattern.span,
                fields,
            );
        }
        PatternKind::Schema(args) => {
            render_args_pattern(printer, "Schema", pattern.span, args);
        }
        PatternKind::Snippet(literal) => {
            printer.line(&snippet_label(literal), literal.span);
        }
        PatternKind::PathPattern(literal) => {
            printer.line(&format!("PathPattern {:?}", literal.text), literal.span);
        }
        PatternKind::JsonPath(literal) => {
            printer.line(&format!("JsonPath {:?}", literal.text), literal.span);
        }
        PatternKind::XPath(literal) => {
            printer.line(&format!("XPath {:?}", literal.text), literal.span);
        }
        PatternKind::Regex { literal, captures } => {
            render_regex_pattern(printer, pattern.span, literal, captures);
        }
        PatternKind::String(literal) => {
            printer.line(&format!("String {:?}", literal.value), literal.span);
        }
        PatternKind::Number(number) => {
            printer.line(&format!("Number {}", number_text(number)), number.span);
        }
        PatternKind::Bool(value) => {
            printer.line(&format!("Bool {value}"), pattern.span);
        }
        PatternKind::Null => printer.line("Null", pattern.span),
        PatternKind::Metavar(ident) => {
            printer.line(&format!("Metavar ${}", ident.name), ident.span);
        }
        PatternKind::AnonMetavar => printer.line("AnonMetavar", pattern.span),
        PatternKind::SpreadMetavar => printer.line("SpreadMetavar", pattern.span),
        PatternKind::Dot => printer.line("Dot", pattern.span),
        PatternKind::List(items) => {
            render_pattern_list(printer, "List", pattern.span, items);
        }
        PatternKind::As {
            pattern: inner,
            name,
        } => render_as_pattern(printer, pattern.span, inner, name),
        PatternKind::Where {
            pattern: inner,
            conditions,
        } => render_where_pattern(printer, pattern.span, inner, conditions),
        PatternKind::Limit {
            pattern: inner,
            limit,
        } => render_limit_pattern(printer, pattern.span, inner, limit),
        PatternKind::Rewrite {
            pattern: inner,
            replacement,
        } => render_rewrite_pattern(printer, pattern.span, inner, replacement),
    }
}

fn render_if_pattern(
    printer: &mut Printer,
    span: Span,
    condition: &Condition,
    then_branch: &Pattern,
    else_branch: Option<&Pattern>,
) {
    printer.line("If", span);
    printer.indented(|printer| {
        render_condition(printer, condition);
        render_pattern(printer, then_branch);
        if let Some(branch) = else_branch {
            printer.plain("Else");
            printer.indented(|printer| render_pattern(printer, branch));
        }
    });
}

fn render_bubble_pattern(printer: &mut Printer, span: Span, inherited: &[Ident], body: &Pattern) {
    let label = if inherited.is_empty() {
        "Bubble".to_owned()
    } else {
        let names: Vec<String> = inherited
            .iter()
            .map(|name| format!("${}", name.name))
            .collect();
        format!("Bubble({})", names.join(", "))
    };
    printer.line(&label, span);
    printer.indented(|printer| render_pattern(printer, body));
}

fn render_titled_children(
    printer: &mut Printer,
    label: &str,
    span: Span,
    render: impl FnOnce(&mut Printer),
) {
    printer.line(label, span);
    printer.indented(render);
}

fn render_args_pattern(printer: &mut Printer, label: &str, span: Span, args: &[NamedArg]) {
    render_titled_children(printer, label, span, |printer| {
        for arg in args {
            render_named_arg(printer, arg);
        }
    });
}

fn render_fields_pattern(printer: &mut Printer, label: &str, span: Span, fields: &[Field]) {
    render_titled_children(printer, label, span, |printer| {
        for field in fields {
            render_field(printer, field);
        }
    });
}

fn render_regex_pattern(
    printer: &mut Printer,
    span: Span,
    literal: &RegexLiteral,
    captures: &[Ident],
) {
    let mut label = format!("Regex {:?}", literal.text);
    if !captures.is_empty() {
        let names: Vec<String> = captures
            .iter()
            .map(|name| format!("${}", name.name))
            .collect();
        let _ = write!(label, " ({})", names.join(", "));
    }
    printer.line(&label, span);
}

fn render_as_pattern(printer: &mut Printer, span: Span, inner: &Pattern, name: &Ident) {
    printer.line(&format!("As ${}", name.name), span);
    printer.indented(|printer| render_pattern(printer, inner));
}

fn render_where_pattern(
    printer: &mut Printer,
    span: Span,
    inner: &Pattern,
    conditions: &[Condition],
) {
    printer.line("Where", span);
    printer.indented(|printer| {
        render_pattern(printer, inner);
        for condition in conditions {
            render_condition(printer, condition);
        }
    });
}

fn render_limit_pattern(printer: &mut Printer, span: Span, inner: &Pattern, limit: &NumberLiteral) {
    printer.line(&format!("Limit {}", number_text(limit)), span);
    printer.indented(|printer| render_pattern(printer, inner));
}

fn render_rewrite_pattern(
    printer: &mut Printer,
    span: Span,
    inner: &Pattern,
    replacement: &RewriteTarget,
) {
    printer.line("Rewrite", span);
    printer.indented(|printer| {
        render_pattern(printer, inner);
        render_rewrite_target(printer, replacement);
    });
}

fn render_prefix(printer: &mut Printer, label: &str, span: Span, inner: &Pattern) {
    printer.line(label, span);
    printer.indented(|printer| render_pattern(printer, inner));
}

fn render_pattern_list(printer: &mut Printer, label: &str, span: Span, items: &[Pattern]) {
    printer.line(label, span);
    printer.indented(|printer| {
        for item in items {
            render_pattern(printer, item);
        }
    });
}

fn render_field(printer: &mut Printer, field: &Field) {
    printer.line(&format!("Field {}", field.name.name), field.span);
    printer.indented(|printer| render_pattern(printer, &field.pattern));
}

fn render_named_arg(printer: &mut Printer, arg: &NamedArg) {
    printer.line(&format!("NamedArg {}", arg.name.name), arg.span);
    printer.indented(|printer| render_value(printer, &arg.value));
}

fn render_rewrite_target(printer: &mut Printer, target: &RewriteTarget) {
    match target {
        RewriteTarget::Snippet(literal) => printer.line(&snippet_label(literal), literal.span),
        RewriteTarget::Metavar(ident) => {
            printer.line(&format!("Metavar ${}", ident.name), ident.span);
        }
        RewriteTarget::Delete(span) => printer.line("Delete", *span),
    }
}

fn render_condition(printer: &mut Printer, condition: &Condition) {
    match &condition.kind {
        ConditionKind::Not(inner) => {
            printer.line("Not", condition.span);
            printer.indented(|printer| render_condition(printer, inner));
        }
        ConditionKind::And(items) => render_condition_list(printer, "And", condition.span, items),
        ConditionKind::Or(items) => render_condition_list(printer, "Or", condition.span, items),
        ConditionKind::If {
            condition: test,
            then_conditions,
            else_conditions,
        } => {
            printer.line("If", condition.span);
            printer.indented(|printer| {
                render_condition(printer, test);
                printer.plain("Then");
                printer.indented(|printer| {
                    for item in then_conditions {
                        render_condition(printer, item);
                    }
                });
                if let Some(items) = else_conditions {
                    printer.plain("Else");
                    printer.indented(|printer| {
                        for item in items {
                            render_condition(printer, item);
                        }
                    });
                }
            });
        }
        ConditionKind::Match { subject, pattern } => {
            printer.line("Match", condition.span);
            printer.indented(|printer| {
                render_pattern(printer, subject);
                render_pattern(printer, pattern);
            });
        }
        ConditionKind::Assign { name, value } => {
            printer.line(&format!("Assign ${}", name.name), condition.span);
            printer.indented(|printer| render_value(printer, value));
        }
        ConditionKind::Append { name, value } => {
            printer.line(&format!("Append ${}", name.name), condition.span);
            printer.indented(|printer| render_value(printer, value));
        }
        ConditionKind::Rewrite { name, replacement } => {
            printer.line(&format!("Rewrite ${}", name.name), condition.span);
            printer.indented(|printer| render_rewrite_target(printer, replacement));
        }
        ConditionKind::DiagnosticCall(args) => {
            printer.line("DiagnosticCall", condition.span);
            printer.indented(|printer| {
                for arg in args {
                    render_named_arg(printer, arg);
                }
            });
        }
    }
}

fn render_condition_list(printer: &mut Printer, label: &str, span: Span, items: &[Condition]) {
    printer.line(label, span);
    printer.indented(|printer| {
        for item in items {
            render_condition(printer, item);
        }
    });
}

fn render_value(printer: &mut Printer, value: &Value) {
    match &value.kind {
        ValueKind::String(literal) => {
            printer.line(&format!("String {:?}", literal.value), value.span);
        }
        ValueKind::Number(number) => {
            printer.line(&format!("Number {}", number_text(number)), value.span);
        }
        ValueKind::Bool(flag) => printer.line(&format!("Bool {flag}"), value.span),
        ValueKind::Null => printer.line("Null", value.span),
        ValueKind::Metavar(ident) => {
            printer.line(&format!("Metavar ${}", ident.name), ident.span);
        }
        ValueKind::PathPattern(literal) => {
            printer.line(&format!("PathPattern {:?}", literal.text), literal.span);
        }
        ValueKind::List(items) => {
            printer.line("List", value.span);
            printer.indented(|printer| {
                for item in items {
                    render_value(printer, item);
                }
            });
        }
        ValueKind::Index { base, index } => {
            printer.line(&format!("Index {}", number_text(index)), value.span);
            printer.indented(|printer| render_value(printer, base));
        }
    }
}

fn render_case(printer: &mut Printer, case: &TestCase) {
    let kind = match case.kind {
        CaseKind::Valid => "valid",
        CaseKind::Invalid => "invalid",
    };
    let modifier = if case.parameterized {
        "parameterized "
    } else {
        ""
    };
    printer.line(
        &format!("Case {modifier}{kind} {:?}", case.name.value),
        case.span,
    );
    printer.indented(|printer| {
        for item in &case.items {
            render_test_item(printer, item);
        }
    });
}

fn render_test_item(printer: &mut Printer, item: &TestItem) {
    match &item.kind {
        TestItemKind::Language(ident) => {
            printer.line(&format!("Language {}", ident.name), item.span);
        }
        TestItemKind::Path(path) => {
            printer.line(&format!("Path {}", template_path_label(path)), item.span);
        }
        TestItemKind::Source(text) => {
            printer.line(&format!("Source {}", template_text_label(text)), item.span);
        }
        TestItemKind::File { path, content } => {
            printer.line(
                &format!(
                    "File {} {}",
                    template_path_label(path),
                    file_content_label(content)
                ),
                item.span,
            );
        }
        TestItemKind::SupportFile { path, content } => {
            printer.line(
                &format!(
                    "SupportFile {} {}",
                    template_path_label(path),
                    file_content_label(content)
                ),
                item.span,
            );
        }
        TestItemKind::Entries(values) => {
            printer.line("Entries", item.span);
            printer.indented(|printer| {
                for value in values {
                    printer.line(&template_path_label(value), value.span());
                }
            });
        }
        TestItemKind::Diagnostics(value) => {
            printer.line(
                &format!("Diagnostics {}", template_int_label(value)),
                item.span,
            );
        }
        TestItemKind::Diagnostic(assertion) => {
            printer.line("Diagnostic", item.span);
            printer.indented(|printer| {
                for arg in &assertion.args {
                    render_diagnostic_arg(printer, arg);
                }
            });
        }
        TestItemKind::OutputText(text) => {
            printer.line(&format!("Output {}", template_text_label(text)), item.span);
        }
        TestItemKind::OutputMap(files) => {
            printer.line("Output", item.span);
            printer.indented(|printer| {
                for file in files {
                    printer.line(
                        &format!(
                            "File {} = {}",
                            template_path_label(&file.path),
                            template_text_label(&file.text)
                        ),
                        file.span,
                    );
                }
            });
        }
        TestItemKind::Fixture(path) => {
            printer.line(&format!("Fixture {:?}", path.text), item.span);
        }
        TestItemKind::Parameters(rows) => {
            printer.line("Parameters", item.span);
            printer.indented(|printer| {
                for row in rows {
                    render_row(printer, row);
                }
            });
        }
    }
}

fn render_diagnostic_arg(printer: &mut Printer, arg: &DiagnosticArg) {
    let value = match &arg.value {
        DiagnosticArgValue::Text(text) => template_text_label(text),
        DiagnosticArgValue::PathOrNull(None) => "null".to_owned(),
        DiagnosticArgValue::PathOrNull(Some(path)) => template_path_label(path),
        DiagnosticArgValue::Int(int) => template_int_label(int),
    };
    printer.line(&format!("Argument {} {value}", arg.name.name), arg.span);
}

fn render_row(printer: &mut Printer, row: &ParameterRow) {
    printer.line(&format!("Row {:?}", row.name.value), row.span);
    printer.indented(|printer| {
        for entry in &row.entries {
            printer.line(
                &format!(
                    "Entry {} {}",
                    entry.name.name,
                    scalar_value_label(&entry.value)
                ),
                entry.span,
            );
        }
    });
}

fn template_text_label(text: &TemplateText) -> String {
    match text {
        TemplateText::String(literal) => format!("string {:?}", literal.value),
        TemplateText::Text(TextLiteral { value }) => format!("text {value:?}"),
        TemplateText::Param(param) => param_label(param),
    }
}

fn template_path_label(path: &TemplatePath) -> String {
    match path {
        TemplatePath::PathPattern(literal) => format!("p{:?}", literal.text),
        TemplatePath::Param(param) => param_label(param),
    }
}

fn template_int_label(int: &TemplateInt) -> String {
    match int {
        TemplateInt::Int(number) => format!("int {}", number_text(number)),
        TemplateInt::Param(param) => param_label(param),
    }
}

fn param_label(param: &ParamRef) -> String {
    format!("@{{{}}}", param.name)
}

fn file_content_label(content: &FileContent) -> String {
    match content {
        FileContent::Inline(text) => format!("= {}", template_text_label(text)),
        FileContent::From(path) => format!("from {}", template_path_label(path)),
    }
}

fn scalar_value_label(value: &ScalarValue) -> String {
    match value {
        ScalarValue::String(literal) => format!("string {:?}", literal.value),
        ScalarValue::Text(TextLiteral { value }) => format!("text {value:?}"),
        ScalarValue::Number(number) => format!("number {}", number_text(number)),
        ScalarValue::Bool(flag) => format!("bool {flag}"),
    }
}
