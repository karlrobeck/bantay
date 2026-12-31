use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use rstest::rstest;

use crate::features::config::{
    CONFIG_FILE_NAME, Config, ConfigError, Dialect, DiscoveredRoot, Level, LoadedConfig,
    RuleOverride, SchemaMapping, SourcePosition, discover, load_from, parse_config,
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
    error
}

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        loop {
            let count = COUNTER.fetch_add(1, Ordering::Relaxed);
            let mut path = std::env::temp_dir();
            path.push(format!(
                "bantay-config-{label}-{}-{count}",
                std::process::id()
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self { path },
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
    assert_eq!(config.schemas()[0].dialect(), Some(Dialect::Draft07));
    assert_eq!(config.schemas()[0].level(), Level::Error);
    assert_eq!(config.schemas()[1].dialect(), None);
    assert_eq!(config.schemas()[1].level(), Level::Error);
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
    let error = parse_err("version = \"0.1\"\n[broken\n");
    assert_eq!(error.path(), Some(Path::new(CONFIG_PATH)));
    assert!(error.line().is_some(), "syntax error should be located");
    assert!(error.column().is_some(), "syntax error should be located");
    assert_ne!(error.message(), "");
}

#[test]
fn rejects_duplicate_toml_keys() {
    let error = parse_err("version = \"0.1\"\nversion = \"0.1\"\n");
    assert!(error.line().is_some());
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
fn parses_rulebase_paths() {
    let config = parse_ok("rulebase = [\".\", \"rules\", \"nested/rules\"]\n");
    assert_eq!(config.rulebase(), [".", "rules", "nested/rules"]);
}

#[rstest]
#[case::empty("\"\"")]
#[case::absolute("\"/abs\"")]
#[case::leading_dot_slash("\"./rules\"")]
#[case::trailing_slash("\"rules/\"")]
#[case::empty_segment("\"a//b\"")]
#[case::dot_segment("\"a/./b\"")]
#[case::dot_dot_segment("\"a/../b\"")]
fn rejects_invalid_rulebase_paths(#[case] value: &str) {
    let source = format!("rulebase = [{value}]\n");
    let error = parse_err(&source);
    assert!(
        error.message().contains("invalid rulebase path"),
        "unexpected message: {}",
        error.message()
    );
    assert_eq!(error.line(), Some(1));
}

#[test]
fn rejects_backslash_in_rulebase_path() {
    let error = parse_err("rulebase = ['a\\b']\n");
    assert!(error.message().contains("cannot contain a backslash"));
}

#[test]
fn rejects_nul_in_rulebase_path() {
    let error = parse_err("rulebase = [\"a\\u0000b\"]\n");
    assert!(error.message().contains("cannot contain NUL"));
}

#[rstest]
#[case::not_array(
    "rulebase = \"rules\"\n",
    "expected array for `rulebase`, found string"
)]
#[case::non_string_entry("rulebase = [1]\n", "expected string at `rulebase[0]`, found integer")]
fn rejects_bad_rulebase_types(#[case] source: &str, #[case] needle: &str) {
    let error = parse_err(source);
    assert!(error.message().contains(needle), "got {}", error.message());
}

#[test]
fn languages_default_and_deduplicate() {
    let config = parse_ok("languages = [\"rust\", \"rust\", \"json\"]\n");
    assert_eq!(config.languages(), [LanguageId::Rust, LanguageId::Json]);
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

#[rstest]
#[case::empty("\"\"", "path pattern cannot be empty")]
#[case::absolute("\"/a\"", "path pattern cannot start with `/`")]
#[case::capture(
    "\"src/{name}\"",
    "capture `{name}` is not allowed in this path pattern"
)]
#[case::trailing_slash("\"a/\"", "path pattern cannot end with `/`")]
#[case::dot_segment("\"a/./b\"", "path pattern cannot contain a `.` segment")]
fn rejects_invalid_globs(#[case] value: &str, #[case] needle: &str) {
    let source = format!("include = [{value}]\n");
    let error = parse_err(&source);
    assert!(
        error.message().contains("invalid glob"),
        "unexpected message: {}",
        error.message()
    );
    assert!(
        error.message().contains(needle),
        "expected {needle:?} in {:?}",
        error.message()
    );
    assert_eq!(error.line(), Some(1));
}

#[test]
fn glob_error_column_counts_unicode_scalar_values() {
    let error = parse_err("include = [\"π\", \"src/{x}\"]\n");
    assert_eq!(error.line(), Some(1));
    assert_eq!(error.column(), Some(17));
}

#[rstest]
#[case::not_array("include = \"src/**\"\n", "expected array for `include`, found string")]
#[case::non_string_entry("exclude = [true]\n", "expected string at `exclude[0]`, found boolean")]
fn rejects_bad_glob_types(#[case] source: &str, #[case] needle: &str) {
    let error = parse_err(source);
    assert!(error.message().contains(needle), "got {}", error.message());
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
        ("a", Level::Error),
        ("b", Level::Warn),
        ("c", Level::Info),
        ("d", Level::Hint),
        ("e", Level::Off),
    ];
    assert_eq!(config.rule_overrides().len(), expected.len());
    for (rule, level) in expected {
        let entry = config.rule_override(rule).expect("override");
        assert_eq!(entry.level(), level);
        assert!(entry.location().is_some());
    }
}

#[test]
fn accepts_unknown_rule_ids_for_later_validation() {
    let config = parse_ok("[rules.not_a_real_rule]\nlevel = \"warn\"\n");
    let entry = config
        .rule_override("not_a_real_rule")
        .expect("override kept for rulebase validation");
    assert_eq!(entry.level(), Level::Warn);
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
    assert_eq!(config.schemas()[1].dialect(), Some(Dialect::V2020_12));
    assert_eq!(config.schemas()[1].level(), Level::Warn);
    assert_eq!(config.schemas()[2].dialect(), Some(Dialect::Draft04));
    assert_eq!(config.schemas()[2].level(), Level::Hint);
    assert_eq!(config.schemas()[2].include().len(), 0);
}

#[rstest]
#[case::info("\"info\"", Level::Info)]
#[case::error("\"error\"", Level::Error)]
fn schema_accepts_all_diagnostic_levels(#[case] value: &str, #[case] level: Level) {
    let source =
        format!("[[schemas]]\ninclude = [\"*.json\"]\nfile = \"s.json\"\nlevel = {value}\n");
    assert_eq!(parse_ok(&source).schemas()[0].level(), level);
}

#[test]
fn accepts_inline_schema_entries() {
    let config = parse_ok("schemas = [{ include = [\"*.json\"], file = \"s.json\" }]\n");
    assert_eq!(config.schemas().len(), 1);
    assert_eq!(config.schemas()[0].file(), "s.json");
    assert_eq!(config.schemas()[0].level(), Level::Error);
    assert_eq!(config.schemas()[0].dialect(), None);
}

#[rstest]
#[case::missing_include(
    "[[schemas]]\nfile = \"s.json\"\n",
    "missing required key `include` in `[[schemas]]`"
)]
#[case::missing_file(
    "[[schemas]]\ninclude = [\"*.json\"]\n",
    "missing required key `file` in `[[schemas]]`"
)]
#[case::unknown_key(
    "[[schemas]]\ninclude = [\"*.json\"]\nfile = \"s.json\"\nstrict = true\n",
    "unknown key `strict` in `[[schemas]]`"
)]
#[case::bad_include_type(
    "[[schemas]]\ninclude = \"*.json\"\nfile = \"s.json\"\n",
    "expected array for `schemas[0].include`, found string"
)]
#[case::bad_file_type(
    "[[schemas]]\ninclude = [\"*.json\"]\nfile = 1\n",
    "expected string for `schemas[0].file`, found integer"
)]
#[case::bad_dialect(
    "[[schemas]]\ninclude = [\"*.json\"]\nfile = \"s.json\"\ndialect = \"draft-06\"\n",
    "invalid dialect `draft-06`"
)]
#[case::off_level(
    "[[schemas]]\ninclude = [\"*.json\"]\nfile = \"s.json\"\nlevel = \"off\"\n",
    "invalid level `off`; expected error, warn, info, or hint"
)]
#[case::not_table_array(
    "schemas = \"x\"\n",
    "expected array of tables for `schemas`, found string"
)]
#[case::table_instead_of_array(
    "[schemas]\ninclude = [\"*.json\"]\nfile = \"s.json\"\n",
    "expected array of tables for `schemas`, found table"
)]
#[case::non_table_element("schemas = [\"x\"]\n", "expected table at `schemas[0]`, found string")]
fn rejects_bad_schemas(#[case] source: &str, #[case] needle: &str) {
    let error = parse_err(source);
    assert!(
        error.message().contains(needle),
        "expected {needle:?} in {:?}",
        error.message()
    );
    assert!(error.line().is_some(), "error should be located: {error}");
}

#[rstest]
#[case::absolute("\"/s.json\"")]
#[case::leading_dot("\"./s.json\"")]
#[case::trailing_slash("\"schemas/\"")]
#[case::empty_segment("\"schemas//s.json\"")]
#[case::dot_segment("\"schemas/./s.json\"")]
#[case::dot_dot_segment("\"schemas/../s.json\"")]
#[case::empty("\"\"")]
fn rejects_invalid_schema_file_paths(#[case] value: &str) {
    let source = format!("[[schemas]]\ninclude = [\"*.json\"]\nfile = {value}\n");
    let error = parse_err(&source);
    assert!(
        error.message().contains("invalid schema file path"),
        "unexpected message: {}",
        error.message()
    );
}

#[test]
fn rejects_backslash_and_metacharacters_in_alias_targets() {
    let backslash = parse_err("[[imports.aliases]]\nprefix = \"@\"\ntarget = 'src\\x'\n");
    assert!(backslash.message().contains("cannot contain a backslash"));
    for target in ["src/*", "src/a?b", "src/{a,b}", "src/x}"] {
        let source = format!("[[imports.aliases]]\nprefix = \"@\"\ntarget = \"{target}\"\n");
        let error = parse_err(&source);
        assert!(
            error.message().contains("path-pattern metacharacters"),
            "target {target}: {}",
            error.message()
        );
    }
}

#[test]
fn rejects_alias_table_instead_of_array() {
    let error = parse_err("[imports.aliases]\nprefix = \"@\"\ntarget = \"src\"\n");
    assert!(
        error
            .message()
            .contains("expected array of tables for `imports.aliases`")
    );
}

#[rstest]
#[case::not_table("imports = \"x\"\n", "expected table for `imports`, found string")]
#[case::unknown_key("[imports]\nextra = 1\n", "unknown key `extra` in `imports`")]
#[case::missing_prefix(
    "[[imports.aliases]]\ntarget = \"src\"\n",
    "missing required key `prefix` in `imports.aliases[0]`"
)]
#[case::missing_target(
    "[[imports.aliases]]\nprefix = \"@\"\n",
    "missing required key `target` in `imports.aliases[0]`"
)]
#[case::unknown_entry_key(
    "[[imports.aliases]]\nprefix = \"@\"\ntarget = \"src\"\nmode = \"x\"\n",
    "unknown key `mode` in `imports.aliases[0]`"
)]
#[case::prefix_type(
    "[[imports.aliases]]\nprefix = 1\ntarget = \"src\"\n",
    "expected string for `imports.aliases[0].prefix`, found integer"
)]
#[case::target_type(
    "[[imports.aliases]]\nprefix = \"@\"\ntarget = 1\n",
    "expected string for `imports.aliases[0].target`, found integer"
)]
fn rejects_bad_import_aliases(#[case] source: &str, #[case] needle: &str) {
    let error = parse_err(source);
    assert!(
        error.message().contains(needle),
        "expected {needle:?} in {:?}",
        error.message()
    );
    assert!(error.line().is_some(), "error should be located: {error}");
}

#[rstest]
#[case::empty("\"\"", "prefix cannot be empty")]
#[case::absolute("\"/x\"", "prefix cannot start with `/`")]
#[case::dot_slash("\"./x\"", "prefix cannot start with `./` or `../`")]
#[case::dot_dot_slash("\"../x\"", "prefix cannot start with `./` or `../`")]
#[case::backslash("'a\\b'", "prefix cannot contain a backslash")]
fn rejects_invalid_alias_prefixes(#[case] value: &str, #[case] needle: &str) {
    let source = format!("[[imports.aliases]]\nprefix = {value}\ntarget = \"src\"\n");
    let error = parse_err(&source);
    assert!(
        error.message().contains(needle),
        "expected {needle:?} in {:?}",
        error.message()
    );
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
    assert_eq!(config.aliases()[0].prefix(), "@");
    assert_eq!(config.aliases()[1].prefix(), "@/features");
    assert_eq!(config.aliases()[2].target(), "src/shared");
}

#[rstest]
#[case::leading_slash("\"/src\"")]
#[case::leading_dot_slash("\"./src\"")]
#[case::trailing_slash("\"src/\"")]
#[case::empty_segment("\"src//x\"")]
#[case::dot_segment("\"src/./x\"")]
#[case::dot_dot_segment("\"src/../x\"")]
#[case::dot("\".\"")]
#[case::dot_dot("\"..\"")]
#[case::empty("\"\"")]
fn rejects_invalid_alias_targets(#[case] value: &str) {
    let source = format!("[[imports.aliases]]\nprefix = \"@\"\ntarget = {value}\n");
    let error = parse_err(&source);
    assert!(
        error.message().contains("invalid import alias target"),
        "unexpected message: {}",
        error.message()
    );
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
fn load_reports_missing_or_invalid_configuration_file() {
    let temp = TempDir::new("bad-config");
    let path = temp.write(CONFIG_FILE_NAME, "version = \"0.1\"\n[broken\n");
    let error = load_from(temp.path()).expect_err("invalid configuration");
    assert_eq!(error.path(), Some(path.as_path()));
    assert!(error.line().is_some());
    assert_ne!(error.message(), "");
}

#[test]
fn load_reports_non_utf8_configuration_file() {
    let temp = TempDir::new("non-utf8");
    let path = temp.write_bytes(CONFIG_FILE_NAME, &[0xFF, 0xFE]);
    let error = load_from(temp.path()).expect_err("invalid utf8");
    assert_eq!(error.path(), Some(path.as_path()));
    assert_eq!(error.line(), None);
    assert!(error.message().contains("cannot read configuration file"));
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
