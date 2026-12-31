//! Supported language identifiers shared by configuration and UAST slices.

#![cfg_attr(not(test), allow(dead_code))]

use std::fmt;

/// One of the eight supported bantay language IDs.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum LanguageId {
    Rust,
    TypeScript,
    JavaScript,
    Json,
    Yaml,
    Toml,
    Xml,
    Html,
}

impl LanguageId {
    /// Every supported language ID in documented order.
    pub const ALL: [Self; 8] = [
        Self::Rust,
        Self::TypeScript,
        Self::JavaScript,
        Self::Json,
        Self::Yaml,
        Self::Toml,
        Self::Xml,
        Self::Html,
    ];

    /// Returns the lowercase identifier used in configuration and metadata.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Rust => "rust",
            Self::TypeScript => "typescript",
            Self::JavaScript => "javascript",
            Self::Json => "json",
            Self::Yaml => "yaml",
            Self::Toml => "toml",
            Self::Xml => "xml",
            Self::Html => "html",
        }
    }

    /// Parses a case-sensitive language identifier.
    pub fn parse(text: &str) -> Option<Self> {
        let language = match text {
            "rust" => Self::Rust,
            "typescript" => Self::TypeScript,
            "javascript" => Self::JavaScript,
            "json" => Self::Json,
            "yaml" => Self::Yaml,
            "toml" => Self::Toml,
            "xml" => Self::Xml,
            "html" => Self::Html,
            _ => return None,
        };
        Some(language)
    }
}

impl fmt::Display for LanguageId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::LanguageId;

    #[test]
    fn parses_and_formats_every_language_id() {
        for language in LanguageId::ALL {
            assert_eq!(LanguageId::parse(language.as_str()), Some(language));
            assert_eq!(language.to_string(), language.as_str());
        }
    }

    #[test]
    fn all_lists_the_documented_order() {
        let names: Vec<&str> = LanguageId::ALL.iter().map(|id| id.as_str()).collect();
        assert_eq!(
            names,
            vec![
                "rust",
                "typescript",
                "javascript",
                "json",
                "yaml",
                "toml",
                "xml",
                "html"
            ]
        );
    }

    #[test]
    fn parse_is_case_sensitive_and_rejects_unknown_ids() {
        for invalid in ["Rust", "RUST", "tsx", "jsx", " rust ", "Ts", ""] {
            assert_eq!(LanguageId::parse(invalid), None, "accepted {invalid:?}");
        }
    }
}
