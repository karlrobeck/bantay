use crate::shared::span::Span;

/// Selects the lexical rules for a source file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LexMode {
    /// `.bantay` rule files.
    Rule,
    /// `*.test.bantay` test files.
    Test,
}

/// Code language tags that can prefix a language-tagged snippet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SnippetLanguage {
    Rust,
    TypeScript,
    JavaScript,
}

impl SnippetLanguage {
    pub(crate) fn parse(word: &str) -> Option<Self> {
        match word {
            "rust" => Some(Self::Rust),
            "typescript" => Some(Self::TypeScript),
            "javascript" => Some(Self::JavaScript),
            _ => None,
        }
    }

    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::TypeScript => "typescript",
            Self::JavaScript => "javascript",
        }
    }
}

/// A token with its source span.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Token {
    pub(crate) kind: TokenKind,
    pub(crate) span: Span,
}

/// Every lexical token of the v0.1.0 language.
///
/// Keywords are lexed as [`TokenKind::Ident`] and classified contextually by the parser.
/// `STRING` and selector payloads hold the decoded value. Snippet payloads hold the raw inner
/// source between the delimiters: escapes and metavariable placeholders are validated by the
/// lexer but preserved verbatim for the later lowering pass.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TokenKind {
    Ident(String),
    String(String),
    Snippet(String),
    LanguageSnippet {
        language: SnippetLanguage,
        text: String,
    },
    Regex(String),
    PathPattern(String),
    JsonPath(String),
    XPath(String),
    Text(String),
    Param(String),
    Metavar(String),
    AnonMetavar,
    SpreadMetavar,
    Number(String),
    LParen,
    RParen,
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Comma,
    Dot,
    FatArrow,
    MatchOp,
    Eq,
    PlusEq,
    Bang,
    Minus,
    Eof,
}

impl TokenKind {
    /// Describes the token for `expected ..., found ...` syntax errors.
    pub(crate) fn describe(&self) -> String {
        match self {
            Self::Ident(name) => format!("identifier `{name}`"),
            Self::String(_) => "string literal".to_owned(),
            Self::Snippet(_) => "snippet literal".to_owned(),
            Self::LanguageSnippet { language, .. } => {
                format!("`{}` snippet literal", language.as_str())
            }
            Self::Regex(_) => "regex literal".to_owned(),
            Self::PathPattern(_) => "path pattern literal".to_owned(),
            Self::JsonPath(_) => "JSONPath literal".to_owned(),
            Self::XPath(_) => "XPath literal".to_owned(),
            Self::Text(_) => "raw text literal".to_owned(),
            Self::Param(name) => format!("placeholder `@{{{name}}}`"),
            Self::Metavar(name) => format!("metavariable `${name}`"),
            Self::AnonMetavar => "anonymous metavariable `$_`".to_owned(),
            Self::SpreadMetavar => "spread metavariable `$...`".to_owned(),
            Self::Number(text) => format!("number `{text}`"),
            Self::LParen => "`(`".to_owned(),
            Self::RParen => "`)`".to_owned(),
            Self::LBrace => "`{`".to_owned(),
            Self::RBrace => "`}`".to_owned(),
            Self::LBracket => "`[`".to_owned(),
            Self::RBracket => "`]`".to_owned(),
            Self::Comma => "`,`".to_owned(),
            Self::Dot => "`.`".to_owned(),
            Self::FatArrow => "`=>`".to_owned(),
            Self::MatchOp => "`<:`".to_owned(),
            Self::Eq => "`=`".to_owned(),
            Self::PlusEq => "`+=`".to_owned(),
            Self::Bang => "`!`".to_owned(),
            Self::Minus => "`-`".to_owned(),
            Self::Eof => "end of file".to_owned(),
        }
    }
}
