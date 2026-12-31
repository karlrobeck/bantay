use crate::features::tokenizer::token::SnippetLanguage;
use crate::shared::span::Span;

/// An identifier (including keyword spellings in contextual positions) with its span.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ident {
    pub(crate) name: String,
    pub(crate) span: Span,
}

impl Ident {
    pub(crate) const fn new(name: String, span: Span) -> Self {
        Self { name, span }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct StringLiteral {
    pub(crate) value: String,
    pub(crate) span: Span,
}

impl StringLiteral {
    pub(crate) const fn new(value: String, span: Span) -> Self {
        Self { value, span }
    }
}

/// A numeric literal; `text` is the digits with an optional fraction, and `negative` records a
/// leading `-` sign.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NumberLiteral {
    pub(crate) negative: bool,
    pub(crate) text: String,
    pub(crate) span: Span,
}

impl NumberLiteral {
    pub(crate) const fn new(negative: bool, text: String, span: Span) -> Self {
        Self {
            negative,
            text,
            span,
        }
    }

    pub(crate) fn is_integer(&self) -> bool {
        !self.text.contains('.')
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PathPatternLiteral {
    pub(crate) text: String,
    pub(crate) span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SelectorLiteral {
    pub(crate) text: String,
    pub(crate) span: Span,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RegexLiteral {
    pub(crate) text: String,
}

/// A backtick snippet or a language-tagged snippet with its raw inner body.
///
/// Escapes and metavariable placeholders are validated by the tokenizer and preserved verbatim
/// for the lowering pass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnippetLiteral {
    pub(crate) language: Option<SnippetLanguage>,
    pub(crate) text: String,
    pub(crate) span: Span,
}

/// A parsed `rule <id> { ... }` declaration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleFile {
    pub(crate) rule_id: Ident,
    pub(crate) metadata: Vec<MetaEntry>,
    pub(crate) body: RuleBody,
    pub(crate) span: Span,
}

/// A rule metadata entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MetaEntry {
    Title(StringLiteral),
    Description(StringLiteral),
    Level(StringLiteral),
    Languages(Vec<Ident>),
    Tags(Vec<StringLiteral>),
    Profile(Ident),
    ResolveRefs(bool),
}

/// The single body of a rule.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RuleBody {
    Pattern(Pattern),
    Files {
        selector: PathPatternLiteral,
        conditions: Vec<Condition>,
    },
    Layout(Vec<LayoutItem>),
    Dependencies(Vec<DependencyItem>),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutItem {
    pub(crate) require: PathPatternLiteral,
    pub(crate) message: Option<StringLiteral>,
    pub(crate) span: Span,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DependencyClauseKind {
    Forbid,
    Allow,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DependencyItem {
    pub(crate) kind: DependencyClauseKind,
    pub(crate) from: PathPatternLiteral,
    pub(crate) to: PathPatternLiteral,
    pub(crate) message: Option<StringLiteral>,
    pub(crate) span: Span,
}

/// A pattern expression with its full source span.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pattern {
    pub(crate) span: Span,
    pub(crate) kind: PatternKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PatternKind {
    Not(Box<Pattern>),
    Maybe(Box<Pattern>),
    Contains(Box<Pattern>),
    Within(Box<Pattern>),
    After(Box<Pattern>),
    Before(Box<Pattern>),
    And(Vec<Pattern>),
    Or(Vec<Pattern>),
    Any(Box<Pattern>),
    Some(Box<Pattern>),
    Every(Box<Pattern>),
    If {
        condition: Box<Condition>,
        then_branch: Box<Pattern>,
        else_branch: Option<Box<Pattern>>,
    },
    Bubble {
        inherited: Vec<Ident>,
        body: Box<Pattern>,
    },
    Sequential(Vec<Pattern>),
    Range(Vec<NamedArg>),
    Program(Vec<Field>),
    Node {
        kind: Ident,
        fields: Vec<Field>,
    },
    Schema(Vec<NamedArg>),
    Snippet(SnippetLiteral),
    PathPattern(PathPatternLiteral),
    JsonPath(SelectorLiteral),
    XPath(SelectorLiteral),
    Regex {
        literal: RegexLiteral,
        captures: Vec<Ident>,
    },
    String(StringLiteral),
    Number(NumberLiteral),
    Bool(bool),
    Null,
    Metavar(Ident),
    AnonMetavar,
    SpreadMetavar,
    Dot,
    List(Vec<Pattern>),
    As {
        pattern: Box<Pattern>,
        name: Ident,
    },
    Where {
        pattern: Box<Pattern>,
        conditions: Vec<Condition>,
    },
    Limit {
        pattern: Box<Pattern>,
        limit: NumberLiteral,
    },
    Rewrite {
        pattern: Box<Pattern>,
        replacement: RewriteTarget,
    },
}

/// The replacement of a `=>` rewrite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RewriteTarget {
    Snippet(SnippetLiteral),
    Metavar(Ident),
    Delete(Span),
}

impl RewriteTarget {
    pub(crate) const fn span(&self) -> Span {
        match self {
            Self::Snippet(literal) => literal.span,
            Self::Metavar(ident) => ident.span,
            Self::Delete(span) => *span,
        }
    }
}

/// A UAST node-pattern field `name = pattern`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Field {
    pub(crate) name: Ident,
    pub(crate) pattern: Pattern,
    pub(crate) span: Span,
}

/// A named argument `name = value`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NamedArg {
    pub(crate) name: Ident,
    pub(crate) value: Value,
    pub(crate) span: Span,
}

/// A `where` condition with its full source span.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Condition {
    pub(crate) span: Span,
    pub(crate) kind: ConditionKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConditionKind {
    Not(Box<Condition>),
    And(Vec<Condition>),
    Or(Vec<Condition>),
    If {
        condition: Box<Condition>,
        then_conditions: Vec<Condition>,
        else_conditions: Option<Vec<Condition>>,
    },
    Match {
        subject: Box<Pattern>,
        pattern: Box<Pattern>,
    },
    Assign {
        name: Ident,
        value: Value,
    },
    Append {
        name: Ident,
        value: Value,
    },
    Rewrite {
        name: Ident,
        replacement: RewriteTarget,
    },
    DiagnosticCall(Vec<NamedArg>),
}

/// A value expression with its full source span.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Value {
    pub(crate) span: Span,
    pub(crate) kind: ValueKind,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueKind {
    String(StringLiteral),
    Number(NumberLiteral),
    Bool(bool),
    Null,
    Metavar(Ident),
    PathPattern(PathPatternLiteral),
    List(Vec<Value>),
    Index {
        base: Box<Value>,
        index: NumberLiteral,
    },
}
