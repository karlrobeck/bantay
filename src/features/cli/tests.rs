use std::path::Path;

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

const EXPECTED_RULE_RENDER: &str = "RuleFile sample @1:1-9:2
  Title \"Sample\" @2:11-2:19
  Level \"warn\" @3:11-3:17
  Languages
    Language typescript @4:16-4:26
  Where @5:11-8:4
    As $call @5:11-5:37
      Snippet \"console.log($m)\" @5:11-5:28
    DiagnosticCall @6:5-6:54
      NamedArg span @6:25-6:37
        Metavar $call @6:32-6:37
      NamedArg message @6:39-6:53
        String \"no\" @6:49-6:53
    Rewrite $call @7:5-7:15
      Delete @7:14-7:15
";

const EXPECTED_TEST_RENDER: &str = "TestFile sample @1:1-19:2
  Case valid \"ok\" @2:3-5:4
    Path p\"src/app.ts\" @3:5-3:25
    Source text \"logger.info(\\\"ok\\\");\" @4:5-4:38
  Case invalid \"bad\" @6:3-18:4
    Path p\"src/app.ts\" @7:5-7:25
    Source text \"console.log(\\\"x\\\");\" @8:5-8:37
    Diagnostic @9:5-16:6
      Argument message string \"no\" @10:7-10:21
      Argument severity string \"warn\" @11:7-11:24
      Argument path p\"src/app.ts\" @12:7-12:27
      Argument start_line int 1 @13:7-13:21
      Argument start_column int 1 @14:7-14:23
      Argument fix_kind string \"safe\" @15:7-15:24
    Output text \"logger.info(\\\"x\\\");\" @17:5-17:37
";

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
    assert!(Cli::try_parse_from(args).is_err());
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
fn reports_missing_files() {
    let error = execute(Path::new("definitely-missing-bantay-rule.bantay"))
        .expect_err("missing file should fail");
    assert!(matches!(error, CliError::Read { .. }));
    assert!(
        error
            .to_string()
            .starts_with("definitely-missing-bantay-rule.bantay: error:")
    );
}

#[test]
fn executes_ast_command_on_rule_file() {
    let mut path = std::env::temp_dir();
    path.push(format!("bantay-cli-test-{}.bantay", std::process::id()));
    std::fs::write(&path, SAMPLE_RULE).expect("write temp rule file");
    let rendered = execute(&path).expect("execute should succeed");
    let _ = std::fs::remove_file(&path);
    assert_eq!(rendered, EXPECTED_RULE_RENDER);
}
