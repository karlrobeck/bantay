//! End-to-end tests for the `bantay` binary: stdout, stderr, and exit codes.

use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicU64, Ordering};

use rstest::rstest;

const RULE_SAMPLE: &str = "rule sample {\n  pattern `a`\n}\n";

const TEST_SAMPLE: &str =
    "test sample {\n  valid \"ok\" {\n    path = p\"src/app.ts\",\n    source = \"x\",\n  },\n}\n";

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
                "bantay-integration-{label}-{}-{count}",
                std::process::id()
            ));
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

fn run_bantay(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_bantay"))
        .args(args)
        .output()
        .expect("bantay binary should run")
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

fn stderr(output: &Output) -> String {
    String::from_utf8_lossy(&output.stderr).into_owned()
}

#[test]
fn help_lists_the_ast_subcommand() {
    let output = run_bantay(&["--help"]);
    assert_eq!(output.status.code(), Some(0));
    let text = stdout(&output);
    assert!(text.contains("Usage: bantay"), "help was: {text}");
    assert!(text.contains("ast"), "help was: {text}");
    assert_eq!(stderr(&output), "");
}

#[test]
fn version_prints_package_version() {
    let output = run_bantay(&["--version"]);
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(stdout(&output).trim(), "bantay 0.1.0");
    assert_eq!(stderr(&output), "");
}

#[rstest]
#[case::no_arguments(&[])]
#[case::missing_path(&["ast"])]
#[case::unknown_subcommand(&["lint"])]
fn invalid_arguments_exit_with_clap_usage_error(#[case] args: &[&str]) {
    let output = run_bantay(args);
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(stdout(&output), "");
    assert_ne!(stderr(&output), "");
}

#[test]
fn ast_prints_rule_ast_to_stdout() {
    let temp = TempDir::new("rule");
    let path = temp.write("sample.bantay", RULE_SAMPLE.as_bytes());
    let output = run_bantay(&["ast", &path.to_string_lossy()]);
    assert_eq!(output.status.code(), Some(0));
    let text = stdout(&output);
    assert!(text.starts_with("RuleFile sample @1:1"), "stdout: {text}");
    assert!(text.contains("Snippet \"a\""), "stdout: {text}");
    assert_eq!(stderr(&output), "");
}

#[test]
fn ast_prints_test_ast_to_stdout() {
    let temp = TempDir::new("test");
    let path = temp.write("sample.test.bantay", TEST_SAMPLE.as_bytes());
    let output = run_bantay(&["ast", &path.to_string_lossy()]);
    assert_eq!(output.status.code(), Some(0));
    let text = stdout(&output);
    assert!(text.starts_with("TestFile sample @1:1"), "stdout: {text}");
    assert!(text.contains("Case valid \"ok\""), "stdout: {text}");
    assert_eq!(stderr(&output), "");
}

#[test]
fn ast_reports_lexical_errors_on_stderr() {
    let temp = TempDir::new("lexical");
    let path = temp.write(
        "broken.bantay",
        "rule broken {\n  pattern `unterminated }\n".as_bytes(),
    );
    let output = run_bantay(&["ast", &path.to_string_lossy()]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "");
    assert_eq!(
        stderr(&output),
        format!(
            "{}:2:11: error: unterminated snippet literal\n",
            path.display()
        )
    );
}

#[test]
fn ast_reports_syntax_errors_on_stderr() {
    let temp = TempDir::new("syntax");
    let path = temp.write("empty_body.bantay", b"rule r {}\n");
    let output = run_bantay(&["ast", &path.to_string_lossy()]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "");
    assert_eq!(
        stderr(&output),
        format!(
            "{}:1:9: error: expected rule body, found `}}`\n",
            path.display()
        )
    );
}

#[test]
fn ast_reports_unsupported_suffixes() {
    let temp = TempDir::new("suffix");
    let path = temp.write("notes.txt", b"rule r {}");
    let output = run_bantay(&["ast", &path.to_string_lossy()]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "");
    assert_eq!(
        stderr(&output),
        format!(
            "{}: error: expected a .bantay rule file or a .test.bantay test file\n",
            path.display()
        )
    );
}

#[test]
fn ast_reports_missing_files() {
    let temp = TempDir::new("missing");
    let path = temp.path().join("absent.bantay");
    let output = run_bantay(&["ast", &path.to_string_lossy()]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "");
    let message = stderr(&output);
    assert!(
        message.starts_with(&format!("{}: error:", path.display())),
        "stderr: {message}"
    );
}

#[test]
fn ast_reports_empty_files() {
    let temp = TempDir::new("empty");
    let path = temp.write("empty.bantay", b"");
    let output = run_bantay(&["ast", &path.to_string_lossy()]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "");
    assert_eq!(
        stderr(&output),
        format!(
            "{}:1:1: error: expected `rule` declaration, found end of file\n",
            path.display()
        )
    );
}

#[test]
fn ast_reports_invalid_utf8_files() {
    let temp = TempDir::new("utf8");
    let path = temp.write("invalid.bantay", &[0xFF, 0xFE]);
    let output = run_bantay(&["ast", &path.to_string_lossy()]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "");
    let message = stderr(&output);
    assert!(
        message.starts_with(&format!("{}: error:", path.display())),
        "stderr: {message}"
    );
}

#[test]
fn ast_reports_directory_paths() {
    let temp = TempDir::new("directory");
    let path = temp.path().join("folder.bantay");
    std::fs::create_dir(&path).expect("create directory");
    let output = run_bantay(&["ast", &path.to_string_lossy()]);
    assert_eq!(output.status.code(), Some(1));
    assert_eq!(stdout(&output), "");
    let message = stderr(&output);
    assert!(
        message.starts_with(&format!("{}: error:", path.display())),
        "stderr: {message}"
    );
}
