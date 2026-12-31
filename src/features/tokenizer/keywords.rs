/// The 29 active keywords of the v0.1.0 language.
///
/// Keywords are lexed as identifiers and matched case-sensitively; this enum backs
/// the reserved-word checks that the tokenizer applies (for example to `PARAM` names).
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

    #[test]
    fn future_reserved_count_matches_keyword_reference() {
        assert_eq!(FUTURE_RESERVED.len(), 28);
    }

    #[test]
    fn reserved_words_are_case_sensitive() {
        assert!(is_reserved("rule"));
        assert!(is_reserved("css"));
        assert!(!is_reserved("Rule"));
        assert!(!is_reserved("file"));
        assert!(!is_reserved("test"));
    }
}
