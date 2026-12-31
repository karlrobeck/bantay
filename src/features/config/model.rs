//! Typed configuration model for `bantay.toml`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use crate::shared::language::LanguageId;

/// A 1-based line and Unicode scalar column in a configuration file.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SourcePosition {
    pub(crate) line: usize,
    pub(crate) column: usize,
}

impl SourcePosition {
    pub(crate) const fn new(line: usize, column: usize) -> Self {
        Self { line, column }
    }

    /// Returns the 1-based line number.
    pub const fn line(self) -> usize {
        self.line
    }

    /// Returns the 1-based column counted in Unicode scalar values.
    pub const fn column(self) -> usize {
        self.column
    }
}

/// Diagnostic or rule level configured in `bantay.toml`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Level {
    Error,
    Warn,
    Info,
    Hint,
    Off,
}

impl Level {
    /// Returns the lowercase spelling used in configuration values.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Error => "error",
            Self::Warn => "warn",
            Self::Info => "info",
            Self::Hint => "hint",
            Self::Off => "off",
        }
    }

    /// Parses a case-sensitive level spelling.
    pub fn parse(text: &str) -> Option<Self> {
        let level = match text {
            "error" => Self::Error,
            "warn" => Self::Warn,
            "info" => Self::Info,
            "hint" => Self::Hint,
            "off" => Self::Off,
            _ => return None,
        };
        Some(level)
    }
}

/// JSON Schema dialect configured for a `[[schemas]]` entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Dialect {
    V2020_12,
    Draft07,
    Draft04,
}

impl Dialect {
    /// Returns the configured spelling of the dialect.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::V2020_12 => "2020-12",
            Self::Draft07 => "draft-07",
            Self::Draft04 => "draft-04",
        }
    }

    /// Parses a case-sensitive dialect spelling.
    pub fn parse(text: &str) -> Option<Self> {
        let dialect = match text {
            "2020-12" => Self::V2020_12,
            "draft-07" => Self::Draft07,
            "draft-04" => Self::Draft04,
            _ => return None,
        };
        Some(dialect)
    }
}

/// A `[rules.<id>]` override table.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RuleOverride {
    pub(crate) level: Level,
    pub(crate) location: Option<SourcePosition>,
}

impl RuleOverride {
    /// Returns the override level.
    pub const fn level(&self) -> Level {
        self.level
    }

    /// Returns the location of the override table key, when available.
    pub const fn location(&self) -> Option<SourcePosition> {
        self.location
    }
}

/// A `[[schemas]]` schema mapping entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SchemaMapping {
    pub(crate) include: Vec<String>,
    pub(crate) file: String,
    pub(crate) dialect: Option<Dialect>,
    pub(crate) level: Level,
}

impl SchemaMapping {
    /// Returns the repository-relative globs selecting files.
    pub fn include(&self) -> &[String] {
        &self.include
    }

    /// Returns the repository-relative schema file path.
    pub fn file(&self) -> &str {
        &self.file
    }

    /// Returns the configured dialect, or `None` when it is inferred from `$schema`.
    pub const fn dialect(&self) -> Option<Dialect> {
        self.dialect
    }

    /// Returns the diagnostic level; never `off`.
    pub const fn level(&self) -> Level {
        self.level
    }
}

/// An `[[imports.aliases]]` import alias entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AliasMapping {
    pub(crate) prefix: String,
    pub(crate) target: String,
}

impl AliasMapping {
    /// Returns the literal import specifier prefix.
    pub fn prefix(&self) -> &str {
        &self.prefix
    }

    /// Returns the canonical repository-relative target prefix.
    pub fn target(&self) -> &str {
        &self.target
    }
}

/// Validated configuration values with defaults applied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Config {
    pub(crate) version: String,
    pub(crate) rulebase: Vec<String>,
    pub(crate) languages: Vec<LanguageId>,
    pub(crate) include: Vec<String>,
    pub(crate) exclude: Vec<String>,
    pub(crate) rule_overrides: BTreeMap<String, RuleOverride>,
    pub(crate) schemas: Vec<SchemaMapping>,
    pub(crate) aliases: Vec<AliasMapping>,
}

impl Config {
    /// Returns the default configuration for a missing `bantay.toml`.
    pub fn defaults() -> Self {
        Self {
            version: "0.1".to_owned(),
            rulebase: vec!["rules".to_owned()],
            languages: LanguageId::ALL.to_vec(),
            include: vec!["**".to_owned()],
            exclude: Vec::new(),
            rule_overrides: BTreeMap::new(),
            schemas: Vec::new(),
            aliases: Vec::new(),
        }
    }

    /// Returns the configuration schema version (`"0.1"`).
    pub fn version(&self) -> &str {
        &self.version
    }

    /// Returns the configured rulebase directories.
    pub fn rulebase(&self) -> &[String] {
        &self.rulebase
    }

    /// Returns the configured target languages in declaration order.
    pub fn languages(&self) -> &[LanguageId] {
        &self.languages
    }

    /// Returns the configured include globs.
    pub fn include(&self) -> &[String] {
        &self.include
    }

    /// Returns the configured exclude globs.
    pub fn exclude(&self) -> &[String] {
        &self.exclude
    }

    /// Returns the configured rule overrides keyed by rule ID.
    pub const fn rule_overrides(&self) -> &BTreeMap<String, RuleOverride> {
        &self.rule_overrides
    }

    /// Returns the override for `rule_id`, if configured.
    pub fn rule_override(&self, rule_id: &str) -> Option<&RuleOverride> {
        self.rule_overrides.get(rule_id)
    }

    /// Returns the configured schema mappings in declaration order.
    pub fn schemas(&self) -> &[SchemaMapping] {
        &self.schemas
    }

    /// Returns the configured import aliases in declaration order.
    pub fn aliases(&self) -> &[AliasMapping] {
        &self.aliases
    }
}

/// Discovered repository root and optional configuration path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiscoveredRoot {
    pub(crate) root: PathBuf,
    pub(crate) config_path: Option<PathBuf>,
}

impl DiscoveredRoot {
    /// Returns the repository root directory.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Returns the discovered configuration file path, if one exists.
    pub fn config_path(&self) -> Option<&Path> {
        self.config_path.as_deref()
    }
}

/// Repository root, configuration file path, and validated configuration.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LoadedConfig {
    pub(crate) root: PathBuf,
    pub(crate) config_path: Option<PathBuf>,
    pub(crate) config: Config,
}

impl LoadedConfig {
    /// Returns the repository root directory.
    pub fn root(&self) -> &Path {
        &self.root
    }

    /// Returns the discovered configuration file path, if one exists.
    pub fn config_path(&self) -> Option<&Path> {
        self.config_path.as_deref()
    }

    /// Returns the validated configuration.
    pub const fn config(&self) -> &Config {
        &self.config
    }

    /// Resolves a validated repository-relative path against the repository root.
    ///
    /// Validation rejects absolute paths and parent traversal, so the result stays inside
    /// the root.
    pub fn resolve(&self, repository_relative: &str) -> PathBuf {
        self.root.join(repository_relative)
    }
}
