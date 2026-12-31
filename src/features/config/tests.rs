use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use rstest::rstest;

use crate::features::config::{
    AliasMapping, CONFIG_FILE_NAME, Config, ConfigError, Dialect, DiscoveredRoot, Level,
    LoadedConfig, RuleOverride, SchemaMapping, SourcePosition, discover, discover_in, load_from,
    parse_config,
};
use crate::shared::language::LanguageId;

const CONFIG_PATH: &str = "bantay.toml";

fn parse(source: &str) -> Result<Config, ConfigError> {
    parse_config(source, Path::new(CONFIG_PATH))
}

fn parse_ok(source: &str) -> Config {
    parse(source).expect("configuration should parse")
}

fn parse_err(source: &str) -> ConfigError {
    parse(source).expect_err("configuration should be rejected")
}

fn assert_error(source: &str, line: usize, column: usize, needle: &str) -> ConfigError {
    let error = parse_err(source);
    assert!(
        error.message().contains(needle),
        "expected message containing {needle:?}, got {:?}",
        error.message()
    );
    assert_eq!(error.line(), Some(line), "line for {error}");
    assert_eq!(error.column(), Some(column), "column for {error}");
    assert_eq!(error.path(), Some(Path::new(CONFIG_PATH)));
    let expected = format!("{CONFIG_PATH}:{line}:{column}: error: {}", error.message());
    assert_eq!(error.to_string(), expected);
    error
}

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        Self::create(&std::env::temp_dir(), label, true)
    }

    fn in_base(base: &Path, label: &str) -> Self {
        Self::create(base, label, false)
    }

    fn create(base: &Path, label: &str, require_outside_git: bool) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        fs::create_dir_all(base).expect("create temp base directory");
        loop {
            let count = COUNTER.fetch_add(1, Ordering::Relaxed);
            let mut path = base.to_path_buf();
            path.push(format!(
                "bantay-config-{label}-{}-{count}",
                std::process::id()
            ));
            match fs::create_dir(&path) {
                Ok(()) => {
                    if require_outside_git && has_git_ancestor(&path) {
                        let _ = fs::remove_dir(&path);
                        panic!(
                            "temp directory {} is inside a Git worktree; outside-Git tests need a non-repository temp location",
                            path.display()
                        );
                    }
                    return Self { path };
                }
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => panic!("failed to create temp dir: {error}"),
            }
        }
    }

    fn path(&self) -> &Path {
        &self.path
    }

    fn dir(&self, relative: &str) -> PathBuf {
        let path = self.path.join(relative);
        fs::create_dir_all(&path).expect("create temp directory");
        path
    }

    fn write(&self, relative: &str, contents: &str) -> PathBuf {
        self.write_bytes(relative, contents.as_bytes())
    }

    fn write_bytes(&self, relative: &str, contents: &[u8]) -> PathBuf {
        let path = self.path.join(relative);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).expect("create temp parent directory");
        }
        let mut file = fs::File::create(&path).expect("create temp file");
        file.write_all(contents).expect("write temp file");
        path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn has_git_ancestor(path: &Path) -> bool {
    let mut current = Some(path);
    while let Some(directory) = current {
        if directory.join(".git").exists() {
            return true;
        }
        current = directory.parent();
    }
    false
}

fn relative_path(from_dir: &Path, target: &Path) -> Option<PathBuf> {
    let from: Vec<_> = from_dir.components().collect();
    let to: Vec<_> = target.components().collect();
    let mut common = 0;
    while common < from.len() && common < to.len() && from[common] == to[common] {
        common += 1;
    }
    if common == 0 {
        return None;
    }
    let mut relative = PathBuf::new();
    for _ in common..from.len() {
        relative.push("..");
    }
    for component in &to[common..] {
        relative.push(component.as_os_str());
    }
    if relative.as_os_str().is_empty() {
        relative.push(".");
    }
    Some(relative)
}

#[test]
fn defaults_apply_when_configuration_is_empty() {
    let config = parse_ok("");
    assert_eq!(config, Config::defaults());
    assert_eq!(config.version(), "0.1");
    assert_eq!(config.rulebase(), ["rules"]);
    assert_eq!(config.languages(), LanguageId::ALL);
    assert_eq!(config.include(), ["**"]);
    assert_eq!(config.exclude().len(), 0);
    assert_eq!(config.rule_overrides().len(), 0);
    assert!(config.rule_override("no_console_log").is_none());
    assert_eq!(config.schemas().len(), 0);
    assert_eq!(config.aliases().len(), 0);
}

#[test]
fn parses_rulebase_reference_example() {
    let config = parse_ok(
        r#"version = "0.1"
rulebase = ["rules"]
languages = ["rust", "typescript", "javascript", "json", "yaml", "toml", "xml", "html"]
exclude = ["target/**", "node_modules/**", "dist/**"]

[[schemas]]
include = ["Cargo.toml"]
file = "schemas/cargo.schema.json"
dialect = "draft-07"
level = "error"

[rules.no_console_log]
level = "warn"

[rules.no_dbg]
level = "error"

[rules.vertical_slicing_layout]
level = "warn"
"#,
    );
    assert_eq!(config.version(), "0.1");
    assert_eq!(config.rulebase(), ["rules"]);
    assert_eq!(config.languages(), LanguageId::ALL);
    assert_eq!(config.include(), ["**"]);
    assert_eq!(
        config.exclude(),
        ["target/**", "node_modules/**", "dist/**"]
    );
    assert_eq!(config.schemas().len(), 1);
    let schema = &config.schemas()[0];
    assert_eq!(schema.include(), ["Cargo.toml"]);
    assert_eq!(schema.file(), "schemas/cargo.schema.json");
    assert_eq!(schema.dialect(), Some(Dialect::Draft07));
    assert_eq!(schema.level(), Level::Error);
    assert_eq!(
        config
            .rule_override("no_console_log")
            .map(RuleOverride::level),
        Some(Level::Warn)
    );
    assert_eq!(
        config.rule_override("no_dbg").map(RuleOverride::level),
        Some(Level::Error)
    );
    assert_eq!(
        config
            .rule_override("vertical_slicing_layout")
            .map(RuleOverride::level),
        Some(Level::Warn)
    );
    assert_eq!(config.aliases().len(), 0);
}

#[test]
fn parses_full_schema_example() {
    let config = parse_ok(
        r#"version = "0.1"
rulebase = ["rules", "extra/rules"]
languages = ["rust", "typescript"]
include = ["src/**"]
exclude = ["target/**", "node_modules/**", "dist/**", ".git/**"]

[rules.no_console_log]
level = "warn"

[[schemas]]
include = ["Cargo.toml"]
file = "schemas/cargo.schema.json"
dialect = "draft-07"
level = "error"

[[schemas]]
include = ["pyproject.toml"]
file = "schemas/pyproject.schema.json"

[[imports.aliases]]
prefix = "@/"
target = "src"

[[imports.aliases]]
prefix = "~shared/"
target = "src/shared"
"#,
    );
    assert_eq!(config.version(), "0.1");
    assert_eq!(config.rulebase(), ["rules", "extra/rules"]);
    assert_eq!(
        config.languages(),
        [LanguageId::Rust, LanguageId::TypeScript]
    );
    assert_eq!(config.include(), ["src/**"]);
    assert_eq!(
        config.exclude(),
        ["target/**", "node_modules/**", "dist/**", ".git/**"]
    );
    assert_eq!(config.schemas().len(), 2);
    assert_eq!(config.schemas()[0].include(), ["Cargo.toml"]);
    assert_eq!(config.schemas()[0].file(), "schemas/cargo.schema.json");
    assert_eq!(config.schemas()[0].dialect(), Some(Dialect::Draft07));
    assert_eq!(config.schemas()[0].level(), Level::Error);
    assert_eq!(config.schemas()[1].include(), ["pyproject.toml"]);
    assert_eq!(config.schemas()[1].file(), "schemas/pyproject.schema.json");
    assert_eq!(config.schemas()[1].dialect(), None);
    assert_eq!(config.schemas()[1].level(), Level::Error);
    assert_eq!(
        config
            .rule_override("no_console_log")
            .map(RuleOverride::level),
        Some(Level::Warn)
    );
    assert_eq!(config.aliases().len(), 2);
    assert_eq!(config.aliases()[0].prefix(), "@/");
    assert_eq!(config.aliases()[0].target(), "src");
    assert_eq!(config.aliases()[1].prefix(), "~shared/");
    assert_eq!(config.aliases()[1].target(), "src/shared");
}

#[test]
fn rule_override_locations_are_recorded() {
    let config = parse_ok("version = \"0.1\"\n\n[rules.no_dbg]\nlevel = \"info\"\n");
    let rule = config.rule_override("no_dbg").expect("rule override");
    assert_eq!(rule.level(), Level::Info);
    let location = rule.location().expect("located override");
    assert_eq!(location.line(), 3);
    assert_eq!(location.column(), 8);
}

#[test]
fn enums_parse_and_format_documented_values() {
    for (text, level) in [
        ("error", Level::Error),
        ("warn", Level::Warn),
        ("info", Level::Info),
        ("hint", Level::Hint),
        ("off", Level::Off),
    ] {
        assert_eq!(Level::parse(text), Some(level));
        assert_eq!(level.as_str(), text);
    }
    assert_eq!(Level::parse("Error"), None);

    for (text, dialect) in [
        ("2020-12", Dialect::V2020_12),
        ("draft-07", Dialect::Draft07),
        ("draft-04", Dialect::Draft04),
    ] {
        assert_eq!(Dialect::parse(text), Some(dialect));
        assert_eq!(dialect.as_str(), text);
    }
    assert_eq!(Dialect::parse("draft-06"), None);
}

#[rstest]
#[case::unsupported_version(
    "version = \"0.2\"\n",
    1,
    11,
    "unsupported configuration version `0.2`; expected \"0.1\""
)]
#[case::wrong_version_type("version = 1\n", 1, 11, "expected string for `version`, found integer")]
fn rejects_bad_version(
    #[case] source: &str,
    #[case] line: usize,
    #[case] column: usize,
    #[case] needle: &str,
) {
    assert_error(source, line, column, needle);
}

#[test]
fn rejects_toml_syntax_errors_with_location() {
    let error = assert_error("version = \"0.1\"\n[broken\n", 2, 8, "");
    assert_ne!(error.message(), "");
}

#[test]
fn rejects_duplicate_toml_keys_with_location() {
    let error = assert_error("version = \"0.1\"\nversion = \"0.1\"\n", 2, 1, "");
    assert_ne!(error.message(), "");
}

#[test]
fn rejects_unknown_top_level_key_with_location() {
    assert_error(
        "version = \"0.1\"\nlanguags = [\"rust\"]\n",
        2,
        1,
        "unknown key `languags`",
    );
}

#[test]
fn rejects_unknown_top_level_tables_and_dotted_keys() {
    assert_error(
        "version = \"0.1\"\n[rules.a]\nlevel = \"warn\"\n[languags]\nx = 1\n",
        4,
        2,
        "unknown key `languags`",
    );
    assert_error(
        "version = \"0.1\"\n[[languags]]\nx = 1\n",
        2,
        3,
        "unknown key `languags`",
    );
    assert_error("foo.bar = 1\n", 1, 1, "unknown key `foo`");
}

#[test]
fn reports_the_first_error_in_source_order() {
    assert_error(
        "version = \"0.2\"\nlanguags = []\n",
        1,
        11,
        "unsupported configuration version",
    );
    assert_error(
        "languags = []\nversion = \"0.2\"\n",
        1,
        1,
        "unknown key `languags`",
    );
    assert_error(
        "include = [\"src/{x}\"]\nrulebase = [\"/abs\"]\n",
        1,
        12,
        "invalid glob",
    );
    assert_error(
        "rulebase = [\"/abs\"]\ninclude = [\"src/{x}\"]\n",
        1,
        13,
        "invalid rulebase path",
    );
    assert_error(
        "[rules.a]\nlevel = \"bad\"\n[rules.b]\nlevel = 9\n",
        2,
        9,
        "invalid level `bad`",
    );
    assert_error(
        "[[schemas]]\ninclude = [\"src/{x}\"]\nfile = \"s.json\"\n[[schemas]]\ninclude = [\"ok\"]\nfile = \"\"\n",
        2,
        12,
        "invalid glob",
    );
    assert_error(
        "[[imports.aliases]]\nprefix = \"\"\ntarget = \"src\"\n[[imports.aliases]]\nprefix = \"@\"\ntarget = \"..\"\n",
        2,
        10,
        "invalid import alias prefix",
    );
}

#[test]
fn parses_rulebase_paths() {
    let config = parse_ok("rulebase = [\".\", \"rules\", \"nested/rules\", \"rules:2024\"]\n");
    assert_eq!(
        config.rulebase(),
        [".", "rules", "nested/rules", "rules:2024"]
    );
}

#[rstest]
#[case::empty("\"\"", "path cannot be empty")]
#[case::absolute("\"/abs\"", "path cannot start with `/`")]
#[case::leading_dot_slash("\"./rules\"", "path cannot contain a `.` segment")]
#[case::trailing_slash("\"rules/\"", "path cannot end with `/`")]
#[case::empty_segment("\"a//b\"", "path cannot contain an empty segment")]
#[case::dot_segment("\"a/./b\"", "path cannot contain a `.` segment")]
#[case::dot_dot_segment("\"a/../b\"", "path cannot contain a `..` segment")]
#[case::drive_absolute("\"C:/abs\"", "Windows drive prefix")]
#[case::drive_relative("\"C:abs\"", "Windows drive prefix")]
#[case::url("\"https://example.test/x\"", "path cannot be a URL")]
fn rejects_invalid_rulebase_paths(#[case] value: &str, #[case] reason: &str) {
    let source = format!("rulebase = [{value}]\n");
    let error = assert_error(&source, 1, 13, reason);
    assert!(
        error.message().contains("invalid rulebase path"),
        "unexpected message: {}",
        error.message()
    );
}

#[test]
fn rejects_backslash_in_rulebase_path() {
    let error = assert_error("rulebase = ['a\\b']\n", 1, 13, "cannot contain a backslash");
    assert!(error.message().contains("invalid rulebase path"));
}

#[test]
fn rejects_nul_in_rulebase_path() {
    let error = assert_error("rulebase = [\"a\\u0000b\"]\n", 1, 13, "cannot contain NUL");
    assert!(error.message().contains("invalid rulebase path"));
}

#[rstest]
#[case::not_array(
    "rulebase = \"rules\"\n",
    1,
    12,
    "expected array for `rulebase`, found string"
)]
#[case::non_string_entry(
    "rulebase = [1]\n",
    1,
    13,
    "expected string at `rulebase[0]`, found integer"
)]
fn rejects_bad_rulebase_types(
    #[case] source: &str,
    #[case] line: usize,
    #[case] column: usize,
    #[case] needle: &str,
) {
    assert_error(source, line, column, needle);
}

#[test]
fn languages_default_and_deduplicate_in_declaration_order() {
    let config = parse_ok("languages = [\"toml\", \"rust\", \"toml\", \"json\"]\n");
    assert_eq!(
        config.languages(),
        [LanguageId::Toml, LanguageId::Rust, LanguageId::Json]
    );
    let empty = parse_ok("languages = []\n");
    assert_eq!(empty.languages().len(), 0);
}

#[rstest]
#[case::unknown("languages = [\"python\"]\n", 1, 14, "unknown language `python`")]
#[case::wrong_element_type(
    "languages = [1]\n",
    1,
    14,
    "expected string at `languages[0]`, found integer"
)]
#[case::not_array(
    "languages = \"rust\"\n",
    1,
    13,
    "expected array for `languages`, found string"
)]
fn rejects_bad_languages(
    #[case] source: &str,
    #[case] line: usize,
    #[case] column: usize,
    #[case] needle: &str,
) {
    assert_error(source, line, column, needle);
}

#[test]
fn include_and_exclude_globs_validate() {
    let config = parse_ok("include = [\"src/**\", \"*.{ts,tsx}\", \"?a\", \"a[bc]\"]\n");
    assert_eq!(config.include(), ["src/**", "*.{ts,tsx}", "?a", "a[bc]"]);
    let config = parse_ok("exclude = [\"target/**\"]\ninclude = []\n");
    assert_eq!(config.exclude(), ["target/**"]);
    assert_eq!(config.include().len(), 0);
}

const INVALID_GLOBS: &[(&str, &str)] = &[
    ("\"\"", "path pattern cannot be empty"),
    ("\"/a\"", "path pattern cannot start with `/`"),
    (
        "\"src/{name}\"",
        "capture `{name}` is not allowed in this path pattern",
    ),
    ("\"a/\"", "path pattern cannot end with `/`"),
    ("\"a/./b\"", "path pattern cannot contain a `.` segment"),
    ("\"a/../b\"", "path pattern cannot contain a `..` segment"),
    ("\"a//b\"", "path pattern cannot contain an empty segment"),
];

fn assert_invalid_glob_matrix(build: impl Fn(&str) -> (String, usize, usize)) {
    for (value, reason) in INVALID_GLOBS {
        let (source, line, column) = build(value);
        let error = assert_error(&source, line, column, reason);
        assert!(
            error.message().contains("invalid glob"),
            "unexpected message: {}",
            error.message()
        );
    }
}

#[test]
fn rejects_invalid_include_globs() {
    assert_invalid_glob_matrix(|value| (format!("include = [{value}]\n"), 1, 12));
}

#[test]
fn rejects_invalid_exclude_globs() {
    assert_invalid_glob_matrix(|value| (format!("exclude = [{value}]\n"), 1, 12));
}

#[test]
fn rejects_invalid_schema_include_globs() {
    assert_invalid_glob_matrix(|value| {
        (
            format!("[[schemas]]\ninclude = [{value}]\nfile = \"s.json\"\n"),
            2,
            12,
        )
    });
}

#[test]
fn glob_error_column_counts_unicode_scalar_values() {
    let error = assert_error("include = [\"π\", \"src/{x}\"]\n", 1, 17, "invalid glob");
    assert!(error.message().contains("capture `{x}`"));
}

#[rstest]
#[case::not_array(
    "include = \"src/**\"\n",
    1,
    11,
    "expected array for `include`, found string"
)]
#[case::non_string_entry(
    "exclude = [true]\n",
    1,
    12,
    "expected string at `exclude[0]`, found boolean"
)]
fn rejects_bad_glob_types(
    #[case] source: &str,
    #[case] line: usize,
    #[case] column: usize,
    #[case] needle: &str,
) {
    assert_error(source, line, column, needle);
}

#[test]
fn parses_every_rule_level_and_location() {
    let source = r#"[rules.a]
level = "error"
[rules.b]
level = "warn"
[rules.c]
level = "info"
[rules.d]
level = "hint"
[rules.e]
level = "off"
"#;
    let config = parse_ok(source);
    let expected = [
        ("a", Level::Error, 1),
        ("b", Level::Warn, 3),
        ("c", Level::Info, 5),
        ("d", Level::Hint, 7),
        ("e", Level::Off, 9),
    ];
    assert_eq!(config.rule_overrides().len(), expected.len());
    for (rule, level, line) in expected {
        let entry = config.rule_override(rule).expect("override");
        assert_eq!(entry.level(), level);
        assert_eq!(entry.location(), Some(SourcePosition::new(line, 8)));
    }
}

#[test]
fn exposes_unknown_rule_ids_for_rulebase_validation_23() {
    // Rule ID existence is checked by the rulebase loader (#23) against discovered rules.
    let config = parse_ok("[rules.not_a_real_rule]\nlevel = \"warn\"\n");
    let entry = config
        .rule_override("not_a_real_rule")
        .expect("override kept for rulebase validation");
    assert_eq!(entry.level(), Level::Warn);
    assert_eq!(entry.location(), Some(SourcePosition::new(1, 8)));
    assert_eq!(config.rule_overrides().len(), 1);
}

#[test]
fn accepts_inline_rule_tables_and_empty_rules() {
    let config = parse_ok("rules = { inline = { level = \"hint\" } }\n");
    let entry = config.rule_override("inline").expect("inline override");
    assert_eq!(entry.level(), Level::Hint);
    let empty = parse_ok("[rules]\n");
    assert_eq!(empty.rule_overrides().len(), 0);
}

#[rstest]
#[case::unknown_key(
    "[rules.foo]\nlevel = \"warn\"\nseverity = \"x\"\n",
    3,
    1,
    "unknown key `severity` in `[rules.foo]`"
)]
#[case::invalid_level(
    "[rules.foo]\nlevel = \"fatal\"\n",
    2,
    9,
    "invalid level `fatal`; expected error, warn, info, hint, or off"
)]
#[case::wrong_level_type(
    "[rules.foo]\nlevel = 1\n",
    2,
    9,
    "expected string for `rules.foo.level`, found integer"
)]
#[case::missing_level("[rules.foo]\n", 1, 8, "missing required key `level` in `[rules.foo]`")]
#[case::not_a_table("rules = \"warn\"\n", 1, 9, "expected table for `rules`, found string")]
#[case::entry_not_a_table(
    "[rules]\nfoo = \"warn\"\n",
    2,
    7,
    "expected table for `rules.foo`, found string"
)]
#[case::rules_not_table("rules = []\n", 1, 9, "expected table for `rules`, found array")]
#[case::array_of_tables_entry(
    "[[rules.foo]]\nlevel = \"warn\"\n",
    1,
    1,
    "expected table for `rules.foo`, found array of tables"
)]
#[case::nested_unknown_table(
    "[rules.foo.other]\nvalue = 1\n",
    1,
    12,
    "unknown key `other` in `[rules.foo]`"
)]
fn rejects_bad_rule_overrides(
    #[case] source: &str,
    #[case] line: usize,
    #[case] column: usize,
    #[case] needle: &str,
) {
    assert_error(source, line, column, needle);
}

#[test]
fn schemas_defaults_and_all_fields() {
    let config = parse_ok(
        r#"[[schemas]]
include = ["Cargo.toml"]
file = "schemas/cargo.schema.json"

[[schemas]]
include = ["openapi/**/*.yaml", "openapi/**/*.json"]
file = "schemas/openapi-3.1.schema.json"
dialect = "2020-12"
level = "warn"

[[schemas]]
include = []
file = "schemas/empty.schema.json"
dialect = "draft-04"
level = "hint"
"#,
    );
    assert_eq!(config.schemas().len(), 3);
    let first = &config.schemas()[0];
    assert_eq!(first.include(), ["Cargo.toml"]);
    assert_eq!(first.file(), "schemas/cargo.schema.json");
    assert_eq!(first.dialect(), None);
    assert_eq!(first.level(), Level::Error);

    let second = &config.schemas()[1];
    assert_eq!(second.include(), ["openapi/**/*.yaml", "openapi/**/*.json"]);
    assert_eq!(second.file(), "schemas/openapi-3.1.schema.json");
    assert_eq!(second.dialect(), Some(Dialect::V2020_12));
    assert_eq!(second.level(), Level::Warn);

    let third = &config.schemas()[2];
    assert_eq!(third.include().len(), 0);
    assert_eq!(third.file(), "schemas/empty.schema.json");
    assert_eq!(third.dialect(), Some(Dialect::Draft04));
    assert_eq!(third.level(), Level::Hint);
}

#[rstest]
#[case::error("\"error\"", Level::Error)]
#[case::warn("\"warn\"", Level::Warn)]
#[case::info("\"info\"", Level::Info)]
#[case::hint("\"hint\"", Level::Hint)]
fn schema_accepts_all_diagnostic_levels(#[case] value: &str, #[case] level: Level) {
    let source =
        format!("[[schemas]]\ninclude = [\"*.json\"]\nfile = \"s.json\"\nlevel = {value}\n");
    assert_eq!(parse_ok(&source).schemas()[0].level(), level);
}

#[test]
fn accepts_inline_schema_entries() {
    let config = parse_ok(
        "schemas = [{ include = [\"*.json\"], file = \"s.json\", dialect = \"draft-04\", level = \"warn\" }]\n",
    );
    assert_eq!(config.schemas().len(), 1);
    assert_eq!(config.schemas()[0].include(), ["*.json"]);
    assert_eq!(config.schemas()[0].file(), "s.json");
    assert_eq!(config.schemas()[0].dialect(), Some(Dialect::Draft04));
    assert_eq!(config.schemas()[0].level(), Level::Warn);
}

#[test]
fn inline_and_array_of_tables_forms_parse_equivalently() {
    let tables = parse_ok(
        r#"[rules.a]
level = "warn"

[[schemas]]
include = ["a.json", "b.json"]
file = "a.schema.json"
dialect = "draft-04"
level = "hint"

[[schemas]]
include = ["c.json"]
file = "c.schema.json"

[[imports.aliases]]
prefix = "@"
target = "src"

[[imports.aliases]]
prefix = "@/x"
target = "src/x"
"#,
    );
    let inline = parse_ok(
        r#"rules = { a = { level = "warn" } }
schemas = [
  { include = ["a.json", "b.json"], file = "a.schema.json", dialect = "draft-04", level = "hint" },
  { include = ["c.json"], file = "c.schema.json" },
]
imports = { aliases = [
  { prefix = "@", target = "src" },
  { prefix = "@/x", target = "src/x" },
] }
"#,
    );
    assert_eq!(tables.schemas().len(), 2);
    assert_eq!(tables.aliases().len(), 2);
    assert_eq!(tables.rule_overrides().len(), 1);
    assert_eq!(
        tables.rule_override("a").map(RuleOverride::level),
        Some(Level::Warn)
    );
    assert_eq!(
        inline.rule_override("a").map(RuleOverride::level),
        Some(Level::Warn)
    );
    assert_eq!(inline.schemas(), tables.schemas());
    assert_eq!(inline.aliases(), tables.aliases());
}

#[rstest]
#[case::missing_include(
    "[[schemas]]\nfile = \"s.json\"\n",
    1,
    1,
    "missing required key `include` in `[[schemas]]`"
)]
#[case::missing_file(
    "[[schemas]]\ninclude = [\"*.json\"]\n",
    1,
    1,
    "missing required key `file` in `[[schemas]]`"
)]
#[case::unknown_key(
    "[[schemas]]\ninclude = [\"*.json\"]\nfile = \"s.json\"\nstrict = true\n",
    4,
    1,
    "unknown key `strict` in `[[schemas]]`"
)]
#[case::bad_include_type(
    "[[schemas]]\ninclude = \"*.json\"\nfile = \"s.json\"\n",
    2,
    11,
    "expected array for `schemas[0].include`, found string"
)]
#[case::bad_file_type(
    "[[schemas]]\ninclude = [\"*.json\"]\nfile = 1\n",
    3,
    8,
    "expected string for `schemas[0].file`, found integer"
)]
#[case::bad_dialect(
    "[[schemas]]\ninclude = [\"*.json\"]\nfile = \"s.json\"\ndialect = \"draft-06\"\n",
    4,
    11,
    "invalid dialect `draft-06`"
)]
#[case::bad_dialect_type(
    "[[schemas]]\ninclude = [\"*.json\"]\nfile = \"s.json\"\ndialect = 1\n",
    4,
    11,
    "expected string for `schemas[0].dialect`, found integer"
)]
#[case::off_level(
    "[[schemas]]\ninclude = [\"*.json\"]\nfile = \"s.json\"\nlevel = \"off\"\n",
    4,
    9,
    "invalid level `off`; expected error, warn, info, or hint"
)]
#[case::bad_level_type(
    "[[schemas]]\ninclude = [\"*.json\"]\nfile = \"s.json\"\nlevel = true\n",
    4,
    9,
    "expected string for `schemas[0].level`, found boolean"
)]
#[case::not_table_array(
    "schemas = \"x\"\n",
    1,
    11,
    "expected array of tables for `schemas`, found string"
)]
#[case::table_instead_of_array(
    "[schemas]\ninclude = [\"*.json\"]\nfile = \"s.json\"\n",
    1,
    1,
    "expected array of tables for `schemas`, found table"
)]
#[case::non_table_element(
    "schemas = [\"x\"]\n",
    1,
    12,
    "expected table at `schemas[0]`, found string"
)]
#[case::inline_non_table_element(
    "schemas = [{ include = [\"*.json\"], file = \"s.json\" }, \"x\"]\n",
    1,
    55,
    "expected table at `schemas[1]`, found string"
)]
fn rejects_bad_schemas(
    #[case] source: &str,
    #[case] line: usize,
    #[case] column: usize,
    #[case] needle: &str,
) {
    assert_error(source, line, column, needle);
}

#[rstest]
#[case::empty("\"\"", "path cannot be empty")]
#[case::absolute("\"/s.json\"", "path cannot start with `/`")]
#[case::leading_dot("\"./s.json\"", "path cannot contain a `.` segment")]
#[case::trailing_slash("\"schemas/\"", "path cannot end with `/`")]
#[case::empty_segment("\"schemas//s.json\"", "path cannot contain an empty segment")]
#[case::dot_segment("\"schemas/./s.json\"", "path cannot contain a `.` segment")]
#[case::dot_dot_segment("\"schemas/../s.json\"", "path cannot contain a `..` segment")]
#[case::dot("\".\"", "path cannot contain a `.` segment")]
#[case::dot_dot("\"..\"", "path cannot contain a `..` segment")]
#[case::backslash("'schemas\\s.json'", "path cannot contain a backslash")]
#[case::nul("\"schemas\\u0000s.json\"", "path cannot contain NUL")]
#[case::url("\"https://example.test/s.json\"", "path cannot be a URL")]
#[case::drive_absolute("\"C:/abs.json\"", "Windows drive prefix")]
#[case::drive_relative("\"C:abs.json\"", "Windows drive prefix")]
fn rejects_invalid_schema_file_paths(#[case] value: &str, #[case] reason: &str) {
    let source = format!("[[schemas]]\ninclude = [\"*.json\"]\nfile = {value}\n");
    let error = assert_error(&source, 3, 8, reason);
    assert!(error.message().contains("invalid schema file path"));
}

#[rstest]
#[case::star("src/*", "path-pattern metacharacters")]
#[case::question("src/a?b", "path-pattern metacharacters")]
#[case::braces("src/{a,b}", "path-pattern metacharacters")]
#[case::close_brace("src/x}", "path-pattern metacharacters")]
fn rejects_metacharacters_in_alias_targets(#[case] target: &str, #[case] reason: &str) {
    let source = format!("[[imports.aliases]]\nprefix = \"@\"\ntarget = \"{target}\"\n");
    let error = assert_error(&source, 3, 10, reason);
    assert!(error.message().contains("invalid import alias target"));
}

#[test]
fn rejects_alias_table_instead_of_array() {
    let _ = assert_error(
        "[imports.aliases]\nprefix = \"@\"\ntarget = \"src\"\n",
        1,
        1,
        "expected array of tables for `imports.aliases`, found table",
    );
}

#[rstest]
#[case::not_table(
    "imports = \"x\"\n",
    1,
    11,
    "expected table for `imports`, found string"
)]
#[case::unknown_key("[imports]\nextra = 1\n", 2, 1, "unknown key `extra` in `imports`")]
#[case::missing_prefix(
    "[[imports.aliases]]\ntarget = \"src\"\n",
    1,
    1,
    "missing required key `prefix` in `imports.aliases[0]`"
)]
#[case::missing_target(
    "[[imports.aliases]]\nprefix = \"@\"\n",
    1,
    1,
    "missing required key `target` in `imports.aliases[0]`"
)]
#[case::unknown_entry_key(
    "[[imports.aliases]]\nprefix = \"@\"\ntarget = \"src\"\nmode = \"x\"\n",
    4,
    1,
    "unknown key `mode` in `imports.aliases[0]`"
)]
#[case::prefix_type(
    "[[imports.aliases]]\nprefix = 1\ntarget = \"src\"\n",
    2,
    10,
    "expected string for `imports.aliases[0].prefix`, found integer"
)]
#[case::target_type(
    "[[imports.aliases]]\nprefix = \"@\"\ntarget = 1\n",
    3,
    10,
    "expected string for `imports.aliases[0].target`, found integer"
)]
#[case::inline_non_table_element(
    "imports = { aliases = [\"x\"] }\n",
    1,
    24,
    "expected table at `imports.aliases[0]`, found string"
)]
fn rejects_bad_import_aliases(
    #[case] source: &str,
    #[case] line: usize,
    #[case] column: usize,
    #[case] needle: &str,
) {
    assert_error(source, line, column, needle);
}

#[rstest]
#[case::empty("\"\"", "prefix cannot be empty")]
#[case::absolute("\"/x\"", "prefix cannot start with `/`")]
#[case::double_slash("\"//\"", "prefix cannot start with `/`")]
#[case::dot_slash("\"./x\"", "prefix cannot start with `./` or `../`")]
#[case::dot_dot_slash("\"../x\"", "prefix cannot start with `./` or `../`")]
#[case::backslash("'a\\b'", "prefix cannot contain a backslash")]
#[case::nul("\"a\\u0000b\"", "prefix cannot contain NUL")]
fn rejects_invalid_alias_prefixes(#[case] value: &str, #[case] needle: &str) {
    let source = format!("[[imports.aliases]]\nprefix = {value}\ntarget = \"src\"\n");
    let error = assert_error(&source, 2, 10, needle);
    assert!(error.message().contains("invalid import alias prefix"));
}

#[test]
fn rejects_duplicate_alias_prefixes_at_the_second_entry() {
    let error = assert_error(
        "[[imports.aliases]]\nprefix = \"@\"\ntarget = \"src\"\n[[imports.aliases]]\nprefix = \"@\"\ntarget = \"lib\"\n",
        5,
        10,
        "duplicate import alias prefix `@`",
    );
    assert_eq!(error.path(), Some(Path::new(CONFIG_PATH)));
}

#[test]
fn accepts_literal_prefix_edge_cases_and_case_sensitive_prefixes() {
    let config = parse_ok(
        r#"[[imports.aliases]]
prefix = "."
target = "src"

[[imports.aliases]]
prefix = "..x"
target = "src"

[[imports.aliases]]
prefix = "@"
target = "src/[id]"

[[imports.aliases]]
prefix = "@X"
target = "lib"

[[imports.aliases]]
prefix = "@x"
target = "other"
"#,
    );
    let prefixes: Vec<&str> = config.aliases().iter().map(AliasMapping::prefix).collect();
    assert_eq!(prefixes, [".", "..x", "@", "@X", "@x"]);
    assert_eq!(config.aliases()[2].target(), "src/[id]");
}

#[test]
fn accepts_overlapping_alias_prefixes() {
    let config = parse_ok(
        r#"[[imports.aliases]]
prefix = "@"
target = "src"

[[imports.aliases]]
prefix = "@/features"
target = "src/features"

[[imports.aliases]]
prefix = "@shared"
target = "src/shared"
"#,
    );
    assert_eq!(config.aliases().len(), 3);
    let pairs: Vec<(&str, &str)> = config
        .aliases()
        .iter()
        .map(|alias| (alias.prefix(), alias.target()))
        .collect();
    assert_eq!(
        pairs,
        [
            ("@", "src"),
            ("@/features", "src/features"),
            ("@shared", "src/shared")
        ]
    );
}

#[rstest]
#[case::leading_slash("\"/src\"", "path cannot start with `/`")]
#[case::leading_dot_slash("\"./src\"", "path cannot contain a `.` segment")]
#[case::trailing_slash("\"src/\"", "path cannot end with `/`")]
#[case::empty_segment("\"src//x\"", "path cannot contain an empty segment")]
#[case::dot_segment("\"src/./x\"", "path cannot contain a `.` segment")]
#[case::dot_dot_segment("\"src/../x\"", "path cannot contain a `..` segment")]
#[case::dot("\".\"", "path cannot contain a `.` segment")]
#[case::dot_dot("\"..\"", "path cannot contain a `..` segment")]
#[case::empty("\"\"", "path cannot be empty")]
#[case::backslash("'src\\x'", "path cannot contain a backslash")]
#[case::nul("\"src\\u0000x\"", "path cannot contain NUL")]
#[case::url("\"https://example.test/src\"", "path cannot be a URL")]
#[case::drive_absolute("\"C:/src\"", "Windows drive prefix")]
#[case::drive_relative("\"C:src\"", "Windows drive prefix")]
fn rejects_invalid_alias_targets(#[case] value: &str, #[case] reason: &str) {
    let source = format!("[[imports.aliases]]\nprefix = \"@\"\ntarget = {value}\n");
    let error = assert_error(&source, 3, 10, reason);
    assert!(error.message().contains("invalid import alias target"));
}

#[test]
fn accepts_valid_alias_targets_without_requiring_existence() {
    let config = parse_ok(
        r#"[[imports.aliases]]
prefix = "@"
target = "does/not/exist"
"#,
    );
    assert_eq!(config.aliases()[0].target(), "does/not/exist");
}

#[test]
fn accepts_colons_in_posix_names_outside_drive_prefixes_and_urls() {
    let config = parse_ok(
        "rulebase = [\"rules:2024\"]\n\
         [[schemas]]\ninclude = [\"*.json\"]\nfile = \"schemas/a:b.json\"\n\
         [[imports.aliases]]\nprefix = \"@\"\ntarget = \"src/foo:bar\"\n",
    );
    assert_eq!(config.rulebase(), ["rules:2024"]);
    assert_eq!(config.schemas()[0].file(), "schemas/a:b.json");
    assert_eq!(config.aliases()[0].target(), "src/foo:bar");
}

#[test]
fn accepts_inline_imports_aliases() {
    let config = parse_ok("imports = { aliases = [{ prefix = \"@\", target = \"src\" }] }\n");
    assert_eq!(config.aliases().len(), 1);
    assert_eq!(config.aliases()[0].prefix(), "@");
    assert_eq!(config.aliases()[0].target(), "src");
}

#[test]
fn error_display_matches_cli_format() {
    let located = parse_err("version = \"0.1\"\nlanguags = []\n");
    assert_eq!(
        located.to_string(),
        "bantay.toml:2:1: error: unknown key `languags`"
    );
    let file_only = ConfigError::in_file(Path::new("bantay.toml"), "cannot read");
    assert_eq!(file_only.to_string(), "bantay.toml: error: cannot read");
    assert_eq!(file_only.path(), Some(Path::new("bantay.toml")));
    assert_eq!(file_only.line(), None);
    assert_eq!(file_only.column(), None);
    let global = ConfigError::global("no directory");
    assert_eq!(global.to_string(), "error: no directory");
    assert_eq!(global.path(), None);
    let _: &dyn std::error::Error = &located;
}

#[test]
fn source_position_accessors() {
    let position = SourcePosition::new(3, 7);
    assert_eq!(position.line(), 3);
    assert_eq!(position.column(), 7);
    assert!(position < SourcePosition::new(3, 8));
}

#[test]
fn discovers_configuration_in_start_directory_outside_git() {
    let temp = TempDir::new("start-config");
    temp.write(
        CONFIG_FILE_NAME,
        "version = \"0.1\"\ninclude = [\"src/**\"]\n",
    );
    let discovered = discover(temp.path()).expect("discover");
    assert_eq!(discovered.root(), temp.path());
    assert_eq!(
        discovered.config_path(),
        Some(temp.path().join(CONFIG_FILE_NAME).as_path())
    );
    let loaded = load_from(temp.path()).expect("load");
    assert_eq!(loaded.root(), temp.path());
    assert_eq!(
        loaded.config_path(),
        Some(temp.path().join(CONFIG_FILE_NAME).as_path())
    );
    assert_eq!(loaded.config().include(), ["src/**"]);
    assert_eq!(
        loaded.resolve("src/app.ts"),
        temp.path().join("src").join("app.ts")
    );
}

#[test]
fn outside_git_only_checks_the_start_directory() {
    let temp = TempDir::new("outside-git");
    temp.write(CONFIG_FILE_NAME, "include = [\"parent/**\"]\n");
    let child = temp.dir("child");
    let discovered = discover(&child).expect("discover");
    assert_eq!(discovered.root(), child.as_path());
    assert_eq!(discovered.config_path(), None);
    let loaded = load_from(&child).expect("load defaults");
    assert_eq!(loaded.root(), child.as_path());
    assert_eq!(loaded.config_path(), None);
    assert_eq!(loaded.config().include(), ["**"]);
    assert_eq!(loaded.config(), &Config::defaults());
}

#[test]
fn discovers_configuration_in_git_worktree_ancestors() {
    let temp = TempDir::new("git-ancestors");
    temp.dir(".git");
    temp.write(CONFIG_FILE_NAME, "include = [\"root/**\"]\n");
    let nested = temp.dir("a").join("b");
    fs::create_dir_all(&nested).expect("nested dir");
    let discovered = discover(&nested).expect("discover");
    assert_eq!(discovered.root(), temp.path());
    assert_eq!(
        discovered.config_path(),
        Some(temp.path().join(CONFIG_FILE_NAME).as_path())
    );
}

#[test]
fn nearest_configuration_wins_inside_a_worktree() {
    let temp = TempDir::new("nearest");
    temp.dir(".git");
    temp.write(CONFIG_FILE_NAME, "include = [\"root/**\"]\n");
    temp.write("a/bantay.toml", "include = [\"a/**\"]\n");
    let nested = temp.dir("a").join("b");
    fs::create_dir_all(&nested).expect("nested dir");
    let loaded = load_from(&nested).expect("load");
    assert_eq!(loaded.root(), temp.path().join("a"));
    assert_eq!(loaded.config().include(), ["a/**"]);
}

#[test]
fn git_worktree_root_is_the_fallback_root_without_configuration() {
    let temp = TempDir::new("fallback-root");
    temp.dir(".git");
    let nested = temp.dir("src").join("features");
    fs::create_dir_all(&nested).expect("nested dir");
    let discovered = discover(&nested).expect("discover");
    assert_eq!(discovered.root(), temp.path());
    assert_eq!(discovered.config_path(), None);
    let loaded = load_from(&nested).expect("load");
    assert_eq!(loaded.root(), temp.path());
    assert_eq!(loaded.config_path(), None);
    assert_eq!(loaded.config(), &Config::defaults());
    assert_eq!(
        loaded.resolve("bantay.toml"),
        temp.path().join("bantay.toml")
    );
}

#[test]
fn walk_stops_at_the_git_worktree_root() {
    let temp = TempDir::new("stop-at-worktree");
    temp.write(CONFIG_FILE_NAME, "include = [\"parent/**\"]\n");
    let repo = temp.dir("repo");
    fs::create_dir_all(repo.join(".git")).expect("git dir");
    let nested = repo.join("src");
    fs::create_dir_all(&nested).expect("nested dir");
    let discovered = discover(&nested).expect("discover");
    assert_eq!(discovered.root(), repo.as_path());
    assert_eq!(discovered.config_path(), None);
}

#[test]
fn recognizes_a_git_file_as_worktree_root() {
    let temp = TempDir::new("git-file");
    let repo = temp.dir("repo");
    temp.write("repo/.git", "gitdir: /elsewhere/worktrees/repo\n");
    let nested = repo.join("src").join("deep");
    fs::create_dir_all(&nested).expect("nested dir");
    let discovered = discover(&nested).expect("discover");
    assert_eq!(discovered.root(), repo.as_path());
    assert_eq!(discovered.config_path(), None);
}

#[test]
fn configuration_directory_is_not_a_configuration_file() {
    let temp = TempDir::new("config-is-dir");
    temp.dir(CONFIG_FILE_NAME);
    let discovered = discover(temp.path()).expect("discover");
    assert_eq!(discovered.root(), temp.path());
    assert_eq!(discovered.config_path(), None);
}

#[test]
fn empty_configuration_file_loads_defaults() {
    let temp = TempDir::new("empty-config");
    temp.write(CONFIG_FILE_NAME, "");
    let loaded = load_from(temp.path()).expect("load");
    assert_eq!(loaded.config(), &Config::defaults());
}

#[test]
fn load_reports_invalid_configuration_with_relative_posix_path() {
    let temp = TempDir::new("bad-config");
    temp.write(CONFIG_FILE_NAME, "version = \"0.1\"\nlanguags = []\n");
    let error = load_from(temp.path()).expect_err("invalid configuration");
    assert_eq!(error.path(), Some(Path::new(CONFIG_FILE_NAME)));
    assert_eq!(error.line(), Some(2));
    assert_eq!(error.column(), Some(1));
    assert_eq!(error.message(), "unknown key `languags`");
    assert_eq!(
        error.to_string(),
        "bantay.toml:2:1: error: unknown key `languags`"
    );
}

#[test]
fn load_reports_toml_syntax_errors_with_relative_path_and_location() {
    let temp = TempDir::new("bad-syntax");
    temp.write(CONFIG_FILE_NAME, "version = \"0.1\"\n[broken\n");
    let error = load_from(temp.path()).expect_err("invalid syntax");
    assert_eq!(error.path(), Some(Path::new(CONFIG_FILE_NAME)));
    assert_eq!(error.line(), Some(2));
    assert_eq!(error.column(), Some(8));
    assert!(error.to_string().starts_with("bantay.toml:2:8: error: "));
    assert!(!error.to_string().contains('\\'));
}

#[test]
fn load_reports_non_utf8_configuration_file_with_relative_path() {
    let temp = TempDir::new("non-utf8");
    temp.write_bytes(CONFIG_FILE_NAME, &[0xFF, 0xFE]);
    let error = load_from(temp.path()).expect_err("invalid utf8");
    assert_eq!(error.path(), Some(Path::new(CONFIG_FILE_NAME)));
    assert_eq!(error.line(), None);
    assert!(error.message().contains("cannot read configuration file"));
    assert!(
        error
            .to_string()
            .starts_with("bantay.toml: error: cannot read configuration file")
    );
}

#[test]
fn relative_start_paths_resolve_against_cwd_and_normalize() {
    let temp = TempDir::new("relative");
    temp.write(CONFIG_FILE_NAME, "include = [\"root/**\"]\n");
    let child = temp.dir("child");

    let dot = discover_in(Path::new("."), temp.path());
    assert_eq!(dot.root(), temp.path());
    assert_eq!(
        dot.config_path(),
        Some(temp.path().join(CONFIG_FILE_NAME).as_path())
    );

    for start in [
        Path::new("child"),
        Path::new("./child"),
        Path::new("child/../child"),
    ] {
        let discovered = discover_in(start, temp.path());
        assert_eq!(
            discovered.root(),
            child.as_path(),
            "start {}",
            start.display()
        );
        assert_eq!(discovered.config_path(), None);
        assert!(!discovered.root().to_string_lossy().contains(".."));
    }
}

#[test]
fn relative_start_walks_to_git_worktree_root_and_finds_configuration() {
    let temp = TempDir::new("relative-git");
    fs::create_dir_all(temp.path().join(".git")).expect("git dir");
    temp.write(CONFIG_FILE_NAME, "include = [\"root/**\"]\n");
    temp.dir("a/b");

    let discovered = discover_in(Path::new("a/b"), temp.path());
    assert_eq!(discovered.root(), temp.path());
    assert_eq!(
        discovered.config_path(),
        Some(temp.path().join(CONFIG_FILE_NAME).as_path())
    );
}

#[test]
fn public_discover_accepts_relative_start_from_current_directory() {
    let cwd = std::env::current_dir().expect("current directory");
    let temp = TempDir::in_base(&cwd.join("target"), "relative-public");
    temp.write(CONFIG_FILE_NAME, "include = [\"root/**\"]\n");
    let relative = relative_path(&cwd, temp.path()).expect("fixture is under cwd");
    assert!(relative.is_relative());
    let discovered = discover(&relative).expect("discover");
    assert_eq!(discovered.root(), temp.path());
    assert_eq!(
        discovered.config_path(),
        Some(temp.path().join(CONFIG_FILE_NAME).as_path())
    );
}

#[test]
fn nearest_nested_worktree_stops_outer_configuration_lookup() {
    let temp = TempDir::new("nested-worktree");
    fs::create_dir_all(temp.path().join(".git")).expect("outer git dir");
    temp.write(CONFIG_FILE_NAME, "include = [\"outer/**\"]\n");
    let inner = temp.dir("inner");
    fs::create_dir_all(inner.join(".git")).expect("inner git dir");
    let nested = temp.dir("inner/src");

    let without_config = discover(&nested).expect("discover");
    assert_eq!(without_config.root(), inner.as_path());
    assert_eq!(without_config.config_path(), None);

    temp.write("inner/bantay.toml", "include = [\"inner/**\"]\n");
    let with_config = discover(&nested).expect("discover");
    assert_eq!(with_config.root(), inner.as_path());
    assert_eq!(
        with_config.config_path(),
        Some(inner.join(CONFIG_FILE_NAME).as_path())
    );
}

#[test]
fn discovered_root_and_loaded_config_public_accessors() {
    let temp = TempDir::new("accessors");
    let path = temp.write(CONFIG_FILE_NAME, "languages = [\"rust\"]\n");
    let discovered: DiscoveredRoot = discover(temp.path()).expect("discover");
    assert_eq!(discovered.root(), temp.path());
    assert_eq!(discovered.config_path(), Some(path.as_path()));
    let loaded: LoadedConfig = load_from(temp.path()).expect("load");
    assert_eq!(loaded.root(), temp.path());
    assert_eq!(loaded.config_path(), Some(path.as_path()));
    assert_eq!(loaded.config().version(), "0.1");
    let _: &[SchemaMapping] = loaded.config().schemas();
}
