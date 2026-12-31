use crate::features::parser::ast::{Ident, NumberLiteral, PathPatternLiteral, StringLiteral};
use crate::shared::span::Span;

/// A parsed `test <rule_id> { ... }` test-file declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestFile {
    pub(crate) rule_id: Ident,
    pub(crate) cases: Vec<TestCase>,
    pub(crate) span: Span,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CaseKind {
    Valid,
    Invalid,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestCase {
    pub(crate) kind: CaseKind,
    pub(crate) name: StringLiteral,
    pub(crate) parameterized: bool,
    pub(crate) items: Vec<TestItem>,
    pub(crate) span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TestItem {
    pub(crate) span: Span,
    pub(crate) kind: TestItemKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TestItemKind {
    Language(Ident),
    Path(TemplatePath),
    Source(TemplateText),
    File {
        path: TemplatePath,
        content: FileContent,
    },
    SupportFile {
        path: TemplatePath,
        content: FileContent,
    },
    Entries(Vec<TemplatePath>),
    Diagnostics(TemplateInt),
    Diagnostic(DiagnosticAssertion),
    OutputText(TemplateText),
    OutputMap(Vec<FileOutput>),
    Fixture(PathPatternLiteral),
    Parameters(Vec<ParameterRow>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FileContent {
    Inline(TemplateText),
    From(TemplatePath),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FileOutput {
    pub(crate) path: TemplatePath,
    pub(crate) text: TemplateText,
    pub(crate) span: Span,
}

/// A raw `TEXT` literal (`"""..."""` or `'''...'''`) with the first newline trimmed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextLiteral {
    pub(crate) value: String,
    pub(crate) span: Span,
}

/// A standalone `@{name}` placeholder token.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParamRef {
    pub(crate) name: String,
    pub(crate) span: Span,
}

/// `template_text` and `template_string` share the same `STRING | TEXT | PARAM` alternatives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TemplateText {
    String(StringLiteral),
    Text(TextLiteral),
    Param(ParamRef),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TemplatePath {
    PathPattern(PathPatternLiteral),
    Param(ParamRef),
}

impl TemplatePath {
    pub(crate) const fn span(&self) -> Span {
        match self {
            Self::PathPattern(literal) => literal.span,
            Self::Param(param) => param.span,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TemplateInt {
    Int(NumberLiteral),
    Param(ParamRef),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagnosticAssertion {
    pub(crate) args: Vec<DiagnosticArg>,
    pub(crate) span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagnosticArg {
    pub(crate) name: Ident,
    pub(crate) value: DiagnosticArgValue,
    pub(crate) span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DiagnosticArgValue {
    Text(TemplateText),
    PathOrNull(Option<TemplatePath>),
    Int(TemplateInt),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParameterRow {
    pub(crate) name: StringLiteral,
    pub(crate) entries: Vec<RowEntry>,
    pub(crate) span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowEntry {
    pub(crate) name: Ident,
    pub(crate) value: ScalarValue,
    pub(crate) span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ScalarValue {
    String(StringLiteral),
    Text(TextLiteral),
    Number(NumberLiteral),
    Bool(bool),
}
