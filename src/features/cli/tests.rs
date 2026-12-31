use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use clap::Parser;
use rstest::rstest;

use super::ast::{CliError, FileError, execute, render_source};
use super::{Cli, Command};

const SAMPLE_RULE: &str = r#"rule sample {
  title = "Sample",
  level = "warn",
  languages = [typescript],
  pattern `console.log($m)` as $call where {
    register_diagnostic(span = $call, message = "no"),
    $call => .
  }
}
"#;

const SAMPLE_TEST: &str = r#"test sample {
  valid "ok" {
    path = p"src/app.ts",
    source = """logger.info("ok");""",
  },
  invalid "bad" {
    path = p"src/app.ts",
    source = """console.log("x");""",
    diagnostic(
      message = "no",
      severity = "warn",
      path = p"src/app.ts",
      start_line = 1,
      start_column = 1,
      fix_kind = "safe"
    ),
    output = """logger.info("x");""",
  },
}
"#;

const EXPECTED_RULE_RENDER: &str = r#"RuleFile sample @1:1-9:2
  Title "Sample" @2:11-2:19
  Level "warn" @3:11-3:17
  Languages
    Language typescript @4:16-4:26
  Where @5:11-8:4
    As $call @5:11-5:37
      Snippet "console.log($m)" @5:11-5:28
    DiagnosticCall @6:5-6:54
      NamedArg span @6:25-6:37
        Metavar $call @6:32-6:37
      NamedArg message @6:39-6:53
        String "no" @6:49-6:53
    Rewrite $call @7:5-7:15
      Delete @7:14-7:15
"#;

const EXPECTED_TEST_RENDER: &str = r#"TestFile sample @1:1-19:2
  Case valid "ok" @2:3-5:4
    Path p"src/app.ts" @3:5-3:25
    Source text "logger.info(\"ok\");" @4:5-4:38
  Case invalid "bad" @6:3-18:4
    Path p"src/app.ts" @7:5-7:25
    Source text "console.log(\"x\");" @8:5-8:37
    Diagnostic @9:5-16:6
      Argument message string "no" @10:7-10:21
      Argument severity string "warn" @11:7-11:24
      Argument path p"src/app.ts" @12:7-12:27
      Argument start_line int 1 @13:7-13:21
      Argument start_column int 1 @14:7-14:23
      Argument fix_kind string "safe" @15:7-15:24
    Output text "logger.info(\"x\");" @17:5-17:37
"#;

const KITCHEN_PATTERN: &str = r#"rule kitchen_pattern {
  title = "T",
  description = "D",
  level = "warn",
  languages = [rust, typescript,],
  tags = ["a", "b"],
  profile = openapi,
  resolve_refs = true,
  pattern sequential {
    not `a`,
    maybe `b`,
    contains `c`,
    within `d`,
    after `e`,
    before `f`,
    and { `g`, },
    or { `h` },
    any { `i` },
    some { `j` },
    every { `k` },
    if ($x <: `a`) `b` else `c`,
    if ($x <: `a`) `b`,
    bubble { `a` },
    bubble($x, $y) { `a` },
    range(start_line = 1, end_line = 2,),
    program(name = "p"),
    node(field = $x),
    schema(file = p"s.json", dialect = "2020-12"),
    `snippet`,
    rust"tagged",
    p"src/**",
    jp"$.a",
    xp"//a",
    r"re"($a, $b),
    r"plain",
    "str",
    1,
    -1.5,
    true,
    false,
    null,
    $mv,
    $_,
    $...,
    .,
    [`l`, $m],
    `as` as $bound,
    (`where`) where { $w <: `t` },
    (`limit`) limit 2,
    (`rew`) => `replacement`,
    `del` => .,
    `mvrew` => $bound,
  },
}
"#;

const EXPECTED_KITCHEN_PATTERN: &str = r#"RuleFile kitchen_pattern @1:1-54:2
  Title "T" @2:11-2:14
  Description "D" @3:17-3:20
  Level "warn" @4:11-4:17
  Languages
    Language rust @5:16-5:20
    Language typescript @5:22-5:32
  Tags
    Tag "a" @6:11-6:14
    Tag "b" @6:16-6:19
  Profile openapi @7:13-7:20
  ResolveRefs true
  Sequential @9:11-53:4
    Not @10:5-10:12
      Snippet "a" @10:9-10:12
    Maybe @11:5-11:14
      Snippet "b" @11:11-11:14
    Contains @12:5-12:17
      Snippet "c" @12:14-12:17
    Within @13:5-13:15
      Snippet "d" @13:12-13:15
    After @14:5-14:14
      Snippet "e" @14:11-14:14
    Before @15:5-15:15
      Snippet "f" @15:12-15:15
    And @16:5-16:17
      Snippet "g" @16:11-16:14
    Or @17:5-17:15
      Snippet "h" @17:10-17:13
    Any @18:5-18:16
      Snippet "i" @18:11-18:14
    Some @19:5-19:17
      Snippet "j" @19:12-19:15
    Every @20:5-20:18
      Snippet "k" @20:13-20:16
    If @21:5-21:32
      Match @21:9-21:18
        Metavar $x @21:9-21:11
        Snippet "a" @21:15-21:18
      Snippet "b" @21:20-21:23
      Else
        Snippet "c" @21:29-21:32
    If @22:5-22:23
      Match @22:9-22:18
        Metavar $x @22:9-22:11
        Snippet "a" @22:15-22:18
      Snippet "b" @22:20-22:23
    Bubble @23:5-23:19
      Snippet "a" @23:14-23:17
    Bubble($x, $y) @24:5-24:27
      Snippet "a" @24:22-24:25
    Range @25:5-25:41
      NamedArg start_line @25:11-25:25
        Number 1 @25:24-25:25
      NamedArg end_line @25:27-25:39
        Number 2 @25:38-25:39
    Program @26:5-26:24
      Field name @26:13-26:23
        String "p" @26:20-26:23
    Node node @27:5-27:21
      Field field @27:10-27:20
        Metavar $x @27:18-27:20
    Schema @28:5-28:50
      NamedArg file @28:12-28:28
        PathPattern "s.json" @28:19-28:28
      NamedArg dialect @28:30-28:49
        String "2020-12" @28:40-28:49
    Snippet "snippet" @29:5-29:14
    Snippet rust "tagged" @30:5-30:17
    PathPattern "src/**" @31:5-31:14
    JsonPath "$.a" @32:5-32:12
    XPath "//a" @33:5-33:12
    Regex "re" ($a, $b) @34:5-34:18
    Regex "plain" @35:5-35:13
    String "str" @36:5-36:10
    Number 1 @37:5-37:6
    Number -1.5 @38:5-38:9
    Bool true @39:5-39:9
    Bool false @40:5-40:10
    Null @41:5-41:9
    Metavar $mv @42:5-42:8
    AnonMetavar @43:5-43:7
    SpreadMetavar @44:5-44:9
    Dot @45:5-45:6
    List @46:5-46:14
      Snippet "l" @46:6-46:9
      Metavar $m @46:11-46:13
    As $bound @47:5-47:19
      Snippet "as" @47:5-47:9
    Where @48:5-48:34
      Snippet "where" @48:6-48:13
      Match @48:23-48:32
        Metavar $w @48:23-48:25
        Snippet "t" @48:29-48:32
    Limit 2 @49:5-49:22
      Snippet "limit" @49:6-49:13
    Rewrite @50:5-50:29
      Snippet "rew" @50:6-50:11
      Snippet "replacement" @50:16-50:29
    Rewrite @51:5-51:15
      Snippet "del" @51:5-51:10
      Delete @51:14-51:15
    Rewrite @52:5-52:22
      Snippet "mvrew" @52:5-52:12
      Metavar $bound @52:16-52:22
"#;

const KITCHEN_CONDITIONS: &str = r#"rule kitchen_conditions {
  pattern `anchor` where {
    ! $x <: `a`,
    and { $x <: `b`, $x <: `c`, },
    or { $x <: `d` },
    if ($x <: `e`) { $x <: `f`, } else { $x <: `g`, },
    if ($x <: `h`) { $x <: `i` },
    $x <: `j`,
    $x = [1, "s", p"a/**", true, null,],
    $x += "concat",
    $x += 1,
    $x = $list[0],
    $x = $list[-2],
    $x = -3,
    $x = 1.5,
    $x => `fix`,
    $x => $y,
    $x => .,
    register_diagnostic(span = $x, message = "m", severity = "info", fix_kind = "unsafe"),
    register_diagnostic(),
  },
}
"#;

const EXPECTED_KITCHEN_CONDITIONS: &str = r#"RuleFile kitchen_conditions @1:1-22:2
  Where @2:11-21:4
    Snippet "anchor" @2:11-2:19
    Not @3:5-3:16
      Match @3:7-3:16
        Metavar $x @3:7-3:9
        Snippet "a" @3:13-3:16
    And @4:5-4:34
      Match @4:11-4:20
        Metavar $x @4:11-4:13
        Snippet "b" @4:17-4:20
      Match @4:22-4:31
        Metavar $x @4:22-4:24
        Snippet "c" @4:28-4:31
    Or @5:5-5:21
      Match @5:10-5:19
        Metavar $x @5:10-5:12
        Snippet "d" @5:16-5:19
    If @6:5-6:54
      Match @6:9-6:18
        Metavar $x @6:9-6:11
        Snippet "e" @6:15-6:18
      Then
        Match @6:22-6:31
          Metavar $x @6:22-6:24
          Snippet "f" @6:28-6:31
      Else
        Match @6:42-6:51
          Metavar $x @6:42-6:44
          Snippet "g" @6:48-6:51
    If @7:5-7:33
      Match @7:9-7:18
        Metavar $x @7:9-7:11
        Snippet "h" @7:15-7:18
      Then
        Match @7:22-7:31
          Metavar $x @7:22-7:24
          Snippet "i" @7:28-7:31
    Match @8:5-8:14
      Metavar $x @8:5-8:7
      Snippet "j" @8:11-8:14
    Assign $x @9:5-9:40
      List @9:10-9:40
        Number 1 @9:11-9:12
        String "s" @9:14-9:17
        PathPattern "a/**" @9:19-9:26
        Bool true @9:28-9:32
        Null @9:34-9:38
    Append $x @10:5-10:19
      String "concat" @10:11-10:19
    Append $x @11:5-11:12
      Number 1 @11:11-11:12
    Assign $x @12:5-12:18
      Index 0 @12:10-12:18
        Metavar $list @12:10-12:15
    Assign $x @13:5-13:19
      Index -2 @13:10-13:19
        Metavar $list @13:10-13:15
    Assign $x @14:5-14:12
      Number -3 @14:10-14:12
    Assign $x @15:5-15:13
      Number 1.5 @15:10-15:13
    Rewrite $x @16:5-16:16
      Snippet "fix" @16:11-16:16
    Rewrite $x @17:5-17:13
      Metavar $y @17:11-17:13
    Rewrite $x @18:5-18:12
      Delete @18:11-18:12
    DiagnosticCall @19:5-19:90
      NamedArg span @19:25-19:34
        Metavar $x @19:32-19:34
      NamedArg message @19:36-19:49
        String "m" @19:46-19:49
      NamedArg severity @19:51-19:68
        String "info" @19:62-19:68
      NamedArg fix_kind @19:70-19:89
        String "unsafe" @19:81-19:89
    DiagnosticCall @20:5-20:26
"#;

const KITCHEN_FILES: &str = r#"rule kitchen_files {
  files p"src/**" where {
    $filename <: p"src/**",
    register_diagnostic(path = $filename, message = "m"),
  }
}
"#;

const EXPECTED_KITCHEN_FILES: &str = r#"RuleFile kitchen_files @1:1-6:2
  Files
    PathPattern "src/**" @2:9-2:18
    Conditions
      Match @3:5-3:27
        Metavar $filename @3:5-3:14
        PathPattern "src/**" @3:18-3:27
      DiagnosticCall @4:5-4:57
        NamedArg path @4:25-4:41
          Metavar $filename @4:32-4:41
        NamedArg message @4:43-4:56
          String "m" @4:53-4:56
"#;

const KITCHEN_LAYOUT: &str = r#"rule kitchen_layout {
  layout {
    require p"AGENTS.md" message = "add",
    require p"src",
  }
}
"#;

const EXPECTED_KITCHEN_LAYOUT: &str = r#"RuleFile kitchen_layout @1:1-6:2
  Layout
    Require "AGENTS.md" message "add" @3:5-3:41
    Require "src" @4:5-4:19
"#;

const KITCHEN_DEPENDENCIES: &str = r#"rule kitchen_dependencies {
  dependencies {
    forbid from p"a/**" to p"b/**" message = "no",
    allow from p"a/x" to p"b/y",
  }
}
"#;

const EXPECTED_KITCHEN_DEPENDENCIES: &str = r#"RuleFile kitchen_dependencies @1:1-6:2
  Dependencies
    Forbid from "a/**" to "b/**" message "no" @3:5-3:50
    Allow from "a/x" to "b/y" @4:5-4:32
"#;

const KITCHEN_TEST: &str = r#"test kitchen {
  valid "plain" {
    language = typescript,
    path = p"src/app.ts",
    source = """text source""",
    file p"src/a.ts" = """inline a""",
    file p"src/b.ts" from p"fixtures/b.ts",
    support file p"schemas/s.json" = """{}""",
    support file p"schemas/t.json" from p"fixtures/t.json",
    entries = [p"src/a.ts", p"src/b.ts",],
    diagnostics = 2,
    diagnostic(message = "m", severity = "warn", path = p"src/a.ts", start_line = 1, start_column = 2, end_line = 3, end_column = 4, fix_kind = "safe"),
    diagnostic(path = null, message = "root"),
    output = """fixed""",
  },
  invalid "map" {
    output = [file p"src/a.ts" = """out a""", file p"src/b.ts" = """out b""",],
  },
  parameterized invalid "param" {
    parameters {
      row "one" { a = "s", b = """t""", c = 1, d = -2.5, e = true, f = false, },
      row "empty" {},
    },
    fixture = p"fx.json",
    path = @{p},
    source = @{s},
    entries = [p"a", @{e}],
    diagnostics = @{n},
    diagnostic(message = @{m}, path = @{pp}, start_line = @{l}),
    output = [file @{f} = @{t},],
  },
}
"#;

const EXPECTED_KITCHEN_TEST: &str = r#"TestFile kitchen @1:1-32:2
  Case valid "plain" @2:3-15:4
    Language typescript @3:5-3:26
    Path p"src/app.ts" @4:5-4:25
    Source text "text source" @5:5-5:31
    File p"src/a.ts" = text "inline a" @6:5-6:38
    File p"src/b.ts" from p"fixtures/b.ts" @7:5-7:43
    SupportFile p"schemas/s.json" = text "{}" @8:5-8:46
    SupportFile p"schemas/t.json" from p"fixtures/t.json" @9:5-9:59
    Entries @10:5-10:42
      p"src/a.ts" @10:16-10:27
      p"src/b.ts" @10:29-10:40
    Diagnostics int 2 @11:5-11:20
    Diagnostic @12:5-12:152
      Argument message string "m" @12:16-12:29
      Argument severity string "warn" @12:31-12:48
      Argument path p"src/a.ts" @12:50-12:68
      Argument start_line int 1 @12:70-12:84
      Argument start_column int 2 @12:86-12:102
      Argument end_line int 3 @12:104-12:116
      Argument end_column int 4 @12:118-12:132
      Argument fix_kind string "safe" @12:134-12:151
    Diagnostic @13:5-13:46
      Argument path null @13:16-13:27
      Argument message string "root" @13:29-13:45
    Output text "fixed" @14:5-14:25
  Case invalid "map" @16:3-18:4
    Output @17:5-17:79
      File p"src/a.ts" = text "out a" @17:15-17:45
      File p"src/b.ts" = text "out b" @17:47-17:77
  Case parameterized invalid "param" @19:3-31:4
    Parameters @20:5-23:6
      Row "one" @21:7-21:80
        Entry a string "s" @21:19-21:26
        Entry b text "t" @21:28-21:39
        Entry c number 1 @21:41-21:46
        Entry d number -2.5 @21:48-21:56
        Entry e bool true @21:58-21:66
        Entry f bool false @21:68-21:77
      Row "empty" @22:7-22:21
    Fixture "fx.json" @24:5-24:25
    Path @{p} @25:5-25:16
    Source @{s} @26:5-26:18
    Entries @27:5-27:27
      p"a" @27:16-27:20
      @{e} @27:22-27:26
    Diagnostics @{n} @28:5-28:23
    Diagnostic @29:5-29:64
      Argument message @{m} @29:16-29:30
      Argument path @{pp} @29:32-29:44
      Argument start_line @{l} @29:46-29:63
    Output @30:5-30:33
      File @{f} = @{t} @30:15-30:31
"#;

struct TempDir {
    path: PathBuf,
}

impl TempDir {
    fn new(label: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        loop {
            let count = COUNTER.fetch_add(1, Ordering::Relaxed);
            let mut path = std::env::temp_dir();
            path.push(format!("bantay-cli-{label}-{}-{count}", std::process::id()));
            match std::fs::create_dir(&path) {
                Ok(()) => return Self { path },
                Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => {}
                Err(error) => panic!("failed to create temp dir: {error}"),
            }
        }
    }

    fn write(&self, name: &str, contents: &[u8]) -> PathBuf {
        let path = self.path.join(name);
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
            .expect("create temp file");
        file.write_all(contents).expect("write temp file");
        path
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

#[test]
fn parses_ast_subcommand() {
    let cli = Cli::try_parse_from(["bantay", "ast", "rules/no_console_log.bantay"])
        .expect("valid arguments");
    match cli.command {
        Command::Ast { path } => {
            assert_eq!(path, Path::new("rules/no_console_log.bantay"));
        }
    }
}

#[rstest]
#[case::missing_path(vec!["bantay", "ast"])]
#[case::unknown_subcommand(vec!["bantay", "lint"])]
#[case::no_arguments(vec!["bantay"])]
fn rejects_invalid_arguments(#[case] args: Vec<&str>) {
    let error = Cli::try_parse_from(args).expect_err("invalid arguments");
    assert_eq!(error.exit_code(), 2);
}

#[test]
fn renders_rule_files() {
    let rendered = render_source("sample.bantay", SAMPLE_RULE).expect("sample rule should parse");
    assert_eq!(rendered, EXPECTED_RULE_RENDER);
}

#[test]
fn renders_test_files() {
    let rendered =
        render_source("sample.test.bantay", SAMPLE_TEST).expect("sample test should parse");
    assert_eq!(rendered, EXPECTED_TEST_RENDER);
}

fn assert_render(file_name: &str, source: &str, expected: &str) {
    let rendered = render_source(file_name, source).expect("kitchen fixture should parse");
    assert_eq!(rendered, expected);
}

#[test]
fn renders_every_pattern_kind() {
    assert_render(
        "kitchen_pattern.bantay",
        KITCHEN_PATTERN,
        EXPECTED_KITCHEN_PATTERN,
    );
}

#[test]
fn renders_every_condition_and_value_kind() {
    assert_render(
        "kitchen_conditions.bantay",
        KITCHEN_CONDITIONS,
        EXPECTED_KITCHEN_CONDITIONS,
    );
}

#[test]
fn renders_files_body() {
    assert_render(
        "kitchen_files.bantay",
        KITCHEN_FILES,
        EXPECTED_KITCHEN_FILES,
    );
}

#[test]
fn renders_layout_body() {
    assert_render(
        "kitchen_layout.bantay",
        KITCHEN_LAYOUT,
        EXPECTED_KITCHEN_LAYOUT,
    );
}

#[test]
fn renders_dependencies_body() {
    assert_render(
        "kitchen_dependencies.bantay",
        KITCHEN_DEPENDENCIES,
        EXPECTED_KITCHEN_DEPENDENCIES,
    );
}

#[test]
fn renders_every_test_item_kind() {
    assert_render("kitchen.test.bantay", KITCHEN_TEST, EXPECTED_KITCHEN_TEST);
}

#[test]
fn test_suffix_selects_test_grammar() {
    let error = render_source("sample.bantay", SAMPLE_TEST).expect_err("rule grammar rejects test");
    let FileError::Parse(error) = error else {
        panic!("expected parse error");
    };
    assert!(error.to_string().starts_with("expected `rule` declaration"));

    let error =
        render_source("sample.test.bantay", SAMPLE_RULE).expect_err("test grammar rejects rule");
    let FileError::Parse(error) = error else {
        panic!("expected parse error");
    };
    assert!(error.to_string().starts_with("expected `test` declaration"));
}

#[test]
fn rejects_unsupported_suffix() {
    let error = render_source("rules.txt", "rule sample {}").expect_err("suffix is unsupported");
    assert!(matches!(error, FileError::Unsupported));
}

#[test]
fn formats_source_errors_with_position() {
    let error = render_source("bad.bantay", "rule broken {\n  pattern `unterminated }\n")
        .expect_err("unterminated snippet should fail");
    let FileError::Parse(parse_error) = error else {
        panic!("expected parse error");
    };
    let cli_error = CliError::Source {
        path: "bad.bantay".into(),
        error: parse_error,
    };
    assert_eq!(
        cli_error.to_string(),
        "bad.bantay:2:11: error: unterminated snippet literal"
    );
}

#[test]
fn formats_syntax_errors_with_expected_and_found() {
    let error = render_source("bad.bantay", "rule r {}").expect_err("missing body should fail");
    let FileError::Parse(parse_error) = error else {
        panic!("expected parse error");
    };
    let cli_error = CliError::Source {
        path: "bad.bantay".into(),
        error: parse_error,
    };
    assert_eq!(
        cli_error.to_string(),
        "bad.bantay:1:9: error: expected rule body, found `}`"
    );
}

#[test]
fn reports_unsupported_file_errors() {
    let error = CliError::UnsupportedFile {
        path: "rules.txt".into(),
    };
    assert_eq!(
        error.to_string(),
        "rules.txt: error: expected a .bantay rule file or a .test.bantay test file"
    );
}

#[test]
fn executes_rule_and_test_files() {
    let temp = TempDir::new("execute");
    let rule_path = temp.write("sample.bantay", SAMPLE_RULE.as_bytes());
    assert_eq!(
        execute(&rule_path).expect("rule should render"),
        EXPECTED_RULE_RENDER
    );

    let test_path = temp.write("sample.test.bantay", SAMPLE_TEST.as_bytes());
    assert_eq!(
        execute(&test_path).expect("test file should render"),
        EXPECTED_TEST_RENDER
    );
}

#[test]
fn execute_checks_suffix_before_reading() {
    let temp = TempDir::new("suffix");
    let existing = temp.write("notes.txt", b"rule r {}");
    let error = execute(&existing).expect_err("txt is unsupported");
    assert!(matches!(error, CliError::UnsupportedFile { .. }));

    let missing_unsupported = temp.path().join("missing.txt");
    let error = execute(&missing_unsupported).expect_err("suffix wins over read error");
    assert!(matches!(error, CliError::UnsupportedFile { .. }));
}

#[test]
fn execute_reports_missing_files() {
    let temp = TempDir::new("missing");
    let path = temp.path().join("absent.bantay");
    let error = execute(&path).expect_err("missing file should fail");
    assert!(matches!(error, CliError::Read { .. }));
    assert!(
        error
            .to_string()
            .starts_with(&format!("{}: error:", path.display()))
    );
}

#[test]
fn execute_reports_invalid_utf8() {
    let temp = TempDir::new("utf8");
    let path = temp.write("invalid.bantay", &[0xFF, 0xFE]);
    let error = execute(&path).expect_err("invalid UTF-8 should fail");
    assert!(matches!(error, CliError::Read { .. }));
    assert!(
        error
            .to_string()
            .starts_with(&format!("{}: error:", path.display()))
    );
}

#[test]
fn execute_reports_directory_paths() {
    let temp = TempDir::new("directory");
    let dir = temp.path().join("folder.bantay");
    std::fs::create_dir(&dir).expect("create directory");
    let error = execute(&dir).expect_err("directory should fail");
    assert!(matches!(error, CliError::Read { .. }));
    assert!(
        error
            .to_string()
            .starts_with(&format!("{}: error:", dir.display()))
    );
}

#[test]
fn execute_reports_empty_files_as_parse_errors() {
    let temp = TempDir::new("empty");
    let path = temp.write("empty.bantay", b"");
    let error = execute(&path).expect_err("empty rule file should fail");
    assert!(matches!(error, CliError::Source { .. }));
    assert_eq!(
        error.to_string(),
        format!(
            "{}:1:1: error: expected `rule` declaration, found end of file",
            path.display()
        )
    );
}
