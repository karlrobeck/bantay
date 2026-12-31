//! Reserved words of the v0.1.0 language shared by the tokenizer and path-pattern validation.

/// The 29 active keywords of the v0.1.0 language.
///
/// Keywords are lexed as identifiers and matched case-sensitively; this enum backs
/// the reserved-word checks applied to identifiers such as `PARAM` names and path capture names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Keyword {
    Rule,
    Pattern,
    Files,
    Layout,
    Dependencies,
    Require,
    Where,
    As,
    And,
    Or,
    Not,
    Maybe,
    Any,
    Some,
    Every,
    Contains,
    Within,
    After,
    Before,
    If,
    Else,
    Bubble,
    Sequential,
    Range,
    Limit,
    Program,
    True,
    False,
    Null,
}

impl Keyword {
    /// Returns the keyword for a case-sensitive word, if it is active in v0.1.0.
    pub(crate) fn parse(word: &str) -> Option<Self> {
        let keyword = match word {
            "rule" => Self::Rule,
            "pattern" => Self::Pattern,
            "files" => Self::Files,
            "layout" => Self::Layout,
            "dependencies" => Self::Dependencies,
            "require" => Self::Require,
            "where" => Self::Where,
            "as" => Self::As,
            "and" => Self::And,
            "or" => Self::Or,
            "not" => Self::Not,
            "maybe" => Self::Maybe,
            "any" => Self::Any,
            "some" => Self::Some,
            "every" => Self::Every,
            "contains" => Self::Contains,
            "within" => Self::Within,
            "after" => Self::After,
            "before" => Self::Before,
            "if" => Self::If,
            "else" => Self::Else,
            "bubble" => Self::Bubble,
            "sequential" => Self::Sequential,
            "range" => Self::Range,
            "limit" => Self::Limit,
            "program" => Self::Program,
            "true" => Self::True,
            "false" => Self::False,
            "null" => Self::Null,
            _ => return None,
        };
        Some(keyword)
    }
}

/// Words reserved for future syntax in v0.1.0; they cannot be user-defined identifiers.
const FUTURE_RESERVED: [&str; 28] = [
    "engine",
    "exists",
    "tree",
    "includes",
    "macro",
    "predicate",
    "function",
    "foreign",
    "import",
    "export",
    "let",
    "match",
    "with",
    "rewrite",
    "accumulate",
    "multifile",
    "orelse",
    "fix",
    "suggest",
    "create",
    "rename",
    "delete",
    "undefined",
    "css",
    "xsd",
    "yamlpath",
    "jsonc",
    "swagger",
];

pub fn is_future_reserved(word: &str) -> bool {
    FUTURE_RESERVED.contains(&word)
}

/// Returns whether `word` is an active or future-reserved keyword.
pub fn is_reserved(word: &str) -> bool {
    Keyword::parse(word).is_some() || is_future_reserved(word)
}

#[cfg(test)]
mod tests {
    use super::*;

    const ACTIVE_KEYWORDS: [(&str, Keyword); 29] = [
        ("rule", Keyword::Rule),
        ("pattern", Keyword::Pattern),
        ("files", Keyword::Files),
        ("layout", Keyword::Layout),
        ("dependencies", Keyword::Dependencies),
        ("require", Keyword::Require),
        ("where", Keyword::Where),
        ("as", Keyword::As),
        ("and", Keyword::And),
        ("or", Keyword::Or),
        ("not", Keyword::Not),
        ("maybe", Keyword::Maybe),
        ("any", Keyword::Any),
        ("some", Keyword::Some),
        ("every", Keyword::Every),
        ("contains", Keyword::Contains),
        ("within", Keyword::Within),
        ("after", Keyword::After),
        ("before", Keyword::Before),
        ("if", Keyword::If),
        ("else", Keyword::Else),
        ("bubble", Keyword::Bubble),
        ("sequential", Keyword::Sequential),
        ("range", Keyword::Range),
        ("limit", Keyword::Limit),
        ("program", Keyword::Program),
        ("true", Keyword::True),
        ("false", Keyword::False),
        ("null", Keyword::Null),
    ];

    const EXPECTED_FUTURE_RESERVED: [&str; 28] = [
        "engine",
        "exists",
        "tree",
        "includes",
        "macro",
        "predicate",
        "function",
        "foreign",
        "import",
        "export",
        "let",
        "match",
        "with",
        "rewrite",
        "accumulate",
        "multifile",
        "orelse",
        "fix",
        "suggest",
        "create",
        "rename",
        "delete",
        "undefined",
        "css",
        "xsd",
        "yamlpath",
        "jsonc",
        "swagger",
    ];

    const CONTEXTUAL_IDENTIFIERS: [&str; 53] = [
        "title",
        "description",
        "level",
        "languages",
        "tags",
        "profile",
        "resolve_refs",
        "span",
        "path",
        "message",
        "severity",
        "fix_kind",
        "start_line",
        "start_column",
        "end_line",
        "end_column",
        "entries",
        "language",
        "test",
        "forbid",
        "allow",
        "from",
        "to",
        "support",
        "source",
        "output",
        "valid",
        "invalid",
        "parameterized",
        "parameters",
        "row",
        "fixture",
        "diagnostic",
        "diagnostics",
        "register_diagnostic",
        "schema",
        "dialect",
        "file",
        "raw",
        "rust",
        "typescript",
        "javascript",
        "json",
        "yaml",
        "toml",
        "xml",
        "html",
        "openapi",
        "json_schema",
        "compose",
        "kubernetes",
        "document",
        "text",
    ];

    #[test]
    fn active_keywords_map_to_expected_variants() {
        assert_eq!(ACTIVE_KEYWORDS.len(), 29);
        for (word, expected) in ACTIVE_KEYWORDS {
            assert_eq!(
                Keyword::parse(word),
                Some(expected),
                "active keyword {word}"
            );
            assert!(is_reserved(word));
            assert!(!is_future_reserved(word));
        }
    }

    #[test]
    fn future_reserved_words_match_keyword_reference() {
        assert_eq!(FUTURE_RESERVED, EXPECTED_FUTURE_RESERVED);
        for word in EXPECTED_FUTURE_RESERVED {
            assert!(is_future_reserved(word), "future reserved {word}");
            assert!(is_reserved(word), "reserved word {word}");
            assert_eq!(Keyword::parse(word), None);
        }
    }

    #[test]
    fn contextual_identifiers_are_not_reserved() {
        for word in CONTEXTUAL_IDENTIFIERS {
            assert_eq!(Keyword::parse(word), None, "contextual {word}");
            assert!(!is_future_reserved(word), "contextual {word}");
            assert!(!is_reserved(word), "contextual {word}");
        }
        // `program` is both an active keyword and a contextual node kind/field.
        assert_eq!(Keyword::parse("program"), Some(Keyword::Program));
        assert!(is_reserved("program"));
    }

    #[test]
    fn keywords_are_matched_case_sensitively() {
        for word in ["Rule", "Pattern", "WHERE", "True", "Css", "FIX", "Swagger"] {
            assert_eq!(Keyword::parse(word), None, "{word}");
            assert!(!is_future_reserved(word), "{word}");
            assert!(!is_reserved(word), "{word}");
        }
    }
}
