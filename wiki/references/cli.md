# CLI

This page defines the v0.1.0 command-line contract for the `bantay` binary. `bantay lint` is
specified normatively here; `bantay ast` documents the AST inspection command and `bantay test`
summarizes the test command with its full contract in
[Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing). Configuration keys,
rule discovery, and precedence are in
[Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase).

## Synopsis

```text
bantay ast <FILE>
bantay lint [--fix] [--fix-unsafe]
bantay test [PATH...] [--filter <rule_id>]
bantay --help
bantay --version
```

`--help` and `--version` print to stdout and exit `0`. A missing subcommand, unknown subcommand, or
invalid arguments are usage errors: the usage message goes to stderr, stdout stays empty, and the
exit code is `2`.

## Conventions

These conventions apply to every subcommand:

- Command results and diagnostics are deterministic human-readable text: they contain no
  timestamps, durations, progress indicators, or ANSI color escapes, regardless of whether stdout
  or stderr is a TTY. Parser-generated `--help` and usage text may use the argument parser's
  default styling. v0.1.0 has no machine-readable output format.
- Results and diagnostics go to stdout. Errors and usage messages go to stderr.
- In `lint` and `test` output, repository paths are repository-relative POSIX paths using `/` as
  the separator, with no leading `/` or `./` and no trailing `/` on directories. Absolute paths
  are never printed. In error messages, `bantay ast` uses the path supplied on the command line
  as given.
- Line numbers are 1-based. Columns are 1-based and counted in Unicode scalar values; a tab counts
  as one column.
- Exit codes:

| Code | Meaning |
| --- | --- |
| `0` | Success: `lint` reported no remaining error-severity diagnostic; `ast` rendered the AST; `test` passed all selected tests. |
| `1` | `lint` has at least one remaining error-severity diagnostic; `ast` failed to read or parse its file; `test` had an assertion or fix failure. |
| `2` | Usage errors for any subcommand; for `lint` and `test`, configuration, rule, discovery or selection, schema-file, I/O, or validation errors before evaluation or test execution. |

## Configuration discovery and repository root

`bantay lint` and `bantay test` locate configuration and the repository root the same way:

- Starting at the current working directory, walk upward through ancestor directories. Inside a
  Git worktree, stop after checking the Git worktree root; outside a Git worktree, check only the
  current working directory.
- The first directory that contains `bantay.toml` is the **repository root**.
- When no checked directory contains `bantay.toml`, the repository root is the Git worktree root
  if the current working directory is inside one, otherwise the current working directory.
- All configuration paths and path patterns are resolved relative to the repository root, which
  is also the directory containing `bantay.toml` when one exists. Configuration keys, defaults,
  and validation rules are defined in
  [Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase#root).
- There is no `--config` flag in v0.1.0. To use a different root, run the command from inside it.

## `bantay ast`

`bantay ast <FILE>` reads a `.bantay` rule file or a `*.test.bantay` test file, chosen by the file
name suffix, and prints its parsed AST as a deterministic indented tree to stdout.

- Success exits `0`; stdout contains only the rendered AST.
- A read error, an unsupported suffix, or a lexical or syntax error prints `<path>: error: <message>`
  or `<path>:<line>:<column>: error: <message>` to stderr with the path as supplied, leaves stdout
  empty, and exits `1`.
- Missing or extra arguments are usage errors (exit `2`).
- `bantay ast` does not load configuration, validate rules, or evaluate anything.

## `bantay lint`

### Invocation

```text
bantay lint [--fix] [--fix-unsafe]
```

- `bantay lint` accepts no positional paths. It always runs over the repository rooted as described
  above; a positional argument is a usage error (exit `2`).
- `--fix` applies rewrite instructions with `fix_kind = "safe"`.
- `--fix-unsafe` applies both `"safe"` and `"unsafe"` rewrite instructions and implies `--fix`.
- No other flags exist in v0.1.0: there is no configuration path override, warning threshold, or
  machine-readable format.

### Loading and validation

Before any rule evaluates, `bantay lint`:

1. locates the repository root and loads and validates `bantay.toml`;
2. discovers `*.bantay` rule files in the configured `rulebase` directories (skipping
   `*.test.bantay`) in ascending repository-relative path order and validates the complete
   rulebase;
3. enumerates repository entries and applies `include`/`exclude`, `.git/`, and Git-ignore selection
   as defined in [Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase#discovery-and-selection)
   and [File conventions](https://github.com/karlrobeck/bantay/wiki/Language-File-Conventions).

A configuration, rule, usage, or I/O error detected during loading or validation prints an error
to stderr, leaves stdout empty, and exits `2` without evaluating any rule. Errors that have a
source location print `<path>:<line>:<column>: error: <message>`; other errors print
`<path>: error: <message>`.

### Evaluation

- Rules evaluate in rulebase discovery order per the rule kinds and selection rules in
  [Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase#discovery-and-selection),
  [File conventions](https://github.com/karlrobeck/bantay/wiki/Language-File-Conventions),
  [Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats), and
  [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies).
- A rule with `level = "off"`, and a `pattern` or `dependencies` rule with an empty effective
  language set, behaves exactly as defined by the precedence rules in
  [Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase#precedence).
  Disabled rules are still validated; they report no rule diagnostics and contribute no fixes.
  Engine resolution diagnostics follow the exception documented in
  [Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase#precedence)
  and [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies): they are not
  suppressed by `level = "off"`. There is no lint-specific behavior for disabled or skipped rules.
- Data and markup parse failures follow
  [Rules](https://github.com/karlrobeck/bantay/wiki/Language-Rules#document-rules-data-and-markup): JSON,
  YAML, TOML, and XML syntax errors report parse diagnostics and skip pattern rules for the
  affected document; HTML5 parse errors report diagnostics and rules still evaluate the recovered
  tree. `files` and `layout` rules still run.
- **Code parse failures.** When a code file cannot be parsed, `bantay lint` reports error-severity
  `parse` diagnostics at the parser's error spans. `pattern` rules and dependency import resolution
  skip that file; `files` and `layout` rules still run because they depend only on the repository
  path or entry set. Parse diagnostics have no fixes and make the run exit `1` unless another
  error overrides evaluation.
- `[[schemas]]` whole-file mappings run as defined in
  [Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase#schema-mappings-schemas)
  and [Profiles and schema validation](https://github.com/karlrobeck/bantay/wiki/Language-Profiles#schema-validation-with-schemas);
  violations are reported as engine diagnostics.
- Evaluation happens once. Files changed by `--fix` or `--fix-unsafe` are not re-linted in the same
  run.

### Output

Diagnostics are printed to stdout, one per line, in the order defined below. No summary, progress,
or other text is printed; a run with zero diagnostics prints nothing to stdout.

| Diagnostic | Format |
| --- | --- |
| Rule, source span | `<path>:<line>:<column>: <severity>: <message> (<rule_id>)` |
| Rule, repository path (no span) | `<path>: <severity>: <message> (<rule_id>)` |
| Rule, repository level | `<severity>: <message> (<rule_id>)` |
| Engine, source span | `<path>:<line>:<column>: <severity>: <message>` |
| Engine, repository path | `<path>: <severity>: <message>` |
| Engine, repository level | `<severity>: <message>` |

- `<severity>` is one of `hint`, `info`, `warn`, or `error`.
- `<line>:<column>` is the start position of the diagnostic span.
- **Engine diagnostics** — parse diagnostics, dependency and `$ref` resolution diagnostics, and
  `[[schemas]]` mapping violations — have no owning rule and are printed without a
  ` (<rule_id>)` suffix. An engine diagnostic uses the source-span, path, or repository-level form
  according to its target.
- A rule diagnostic whose rewrite was applied by `--fix` or `--fix-unsafe` is still printed in its
  normal position with ` [fixed]` appended after the rule-ID suffix, for example
  `src/app.ts:3:11: warn: Use logger.info instead of console.log. (no_console_log) [fixed]`.
  Diagnostics without an applied rewrite, including rewrites skipped because they overlap, are
  printed without ` [fixed]`.

#### Deterministic ordering

Diagnostics are ordered by the following total order, independent of argument order, filesystem
iteration order, and TTY.

- **Per-file diagnostics** sort first by repository-relative POSIX path ascending (lexicographic
  Unicode code-point order, equivalently UTF-8 byte order). Within one file they sort by source
  start byte ascending, then source end byte ascending, then kind (`parse` < `resolution` <
  `rule`), then rulebase discovery order, then resolved target repository path ascending
  (dependency rule diagnostics only), then leaf source order (dependency rule diagnostics only),
  then emission order. Path diagnostics without a span sort with start and end byte `0`. `$ref`
  resolution diagnostics sort as kind `resolution`. `[[schemas]]` mapping diagnostics sort as kind
  `rule`; their rulebase discovery order sorts after all rulebase rules, ordered by `[[schemas]]`
  declaration order and then emission order.
- **Layout diagnostics** — both concrete path diagnostics and repository-level diagnostics — follow
  all per-file diagnostics as a final group, ordered by rulebase discovery order and then by
  `require` declaration order. Any repository-level engine diagnostic follows that group, ordered
  by the evaluation order of its source (rulebase or `[[schemas]]` declaration order) and then
  emission order.

### Fixes

- Only code-family `pattern` rules attach rewrite instructions, through `=>` and `fix_kind` (see
  [Rules](https://github.com/karlrobeck/bantay/wiki/Language-Rules#diagnostics-and-fixes) and
  [Patterns](https://github.com/karlrobeck/bantay/wiki/Language-Patterns)). Data, markup, `files`,
  `layout`, and `dependencies` diagnostics, parse diagnostics, resolution diagnostics, and schema
  mapping violations have no rewrites.
- Without `--fix` or `--fix-unsafe`, no file is modified and rewrite instructions are ignored.
- `--fix` selects rewrites attached to reported diagnostics whose `fix_kind` is `"safe"`.
  `--fix-unsafe` selects both `"safe"` and `"unsafe"` rewrites. `fix_kind` omitted on
  `register_diagnostic` defaults to `"unsafe"`, so it is applied only with `--fix-unsafe`.
- All selected rewrite instructions are collected first, then applied in one pass in deterministic
  source order: start byte ascending, then end byte ascending, then emission order (the same order
  as [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing#fix-output-assertions)).
- **Overlap handling.** When a rewrite overlaps an already-applied rewrite, the later rewrite is
  skipped and its diagnostic remains unfixed and is reported without ` [fixed]`. Earlier rewrites in
  source order win. Overlap does not abort the run and is not an error.
- Rewrites replace only their matched source spans with the rendered replacement text. Surrounding
  text and bytes are unchanged; the file is not reformatted and comments inside a replaced span are
  not preserved. There are no cross-file edits, file creations, or renames. A target file is
  written only when at least one of its rewrites was applied.
- The exit code reflects the single evaluation after fixes are applied: `0` when no error-severity
  diagnostic remains unfixed (fixed errors and remaining `warn`, `info`, or `hint` diagnostics do
  not fail the run), and `1` when at least one error-severity diagnostic remains unfixed,
  including errors whose rewrite was skipped.

### Errors

- Usage errors print the usage message to stderr, leave stdout empty, and exit `2`.
- Configuration, rule, and schema-file errors found before evaluation, and I/O errors reading or
  writing files, print an error to stderr and exit `2`. Source-located errors use
  `<path>:<line>:<column>: error: <message>`; other errors use `<path>: error: <message>`.

### Examples

Span diagnostics with warnings only (exit `0`):

```text
$ bantay lint
src/app.ts:3:11: warn: Use logger.info instead of console.log. (no_console_log)
```

A path diagnostic has no line or column (exit `1` because `no_log_files_in_src` is an error rule):

```text
$ bantay lint
src/app.log: error: Remove log files from src/. (no_log_files_in_src)
```

An error-severity diagnostic (exit `1`; `no_dbg` can be promoted by `[rules.no_dbg]` in
`bantay.toml` as in the rulebase example):

```text
$ bantay lint
src/app.ts:3:11: error: Remove dbg! before committing. (no_dbg)
```

Repository-level layout diagnostics have no location prefix:

```text
$ bantay lint
warn: Every feature directory needs a README. (feature_readmes)
```

Engine diagnostics for an unresolved import and a code parse failure, without a rule-ID suffix
(exit `1`):

```text
$ bantay lint
src/app.ts:1:1: error: Unresolved repository-local import "./missing.ts" in src/app.ts (tried src/missing.ts).
src/broken.ts:1:15: error: unexpected token `}` in expression
```

Applying a safe fix marks the diagnostic (exit `0` when no error remains):

```text
$ bantay lint --fix
src/app.ts:3:11: warn: Use logger.info instead of console.log. (prefer_logger) [fixed]
```

A skipped overlapping rewrite stays unfixed:

```text
$ bantay lint --fix
src/app.ts:3:11: warn: Use logger.info instead of console.log. (prefer_logger) [fixed]
src/app.ts:3:11: warn: Prefer structured logging. (structured_logs)
```

Configuration and rule errors go to stderr and exit `2` with empty stdout:

```text
$ bantay lint
bantay.toml:6:1: error: unknown key `languags`
```

```text
$ bantay lint
rules/no_dbg.bantay:4:3: error: unknown metadata key `levl`
```

A positional argument is a usage error (exit `2`):

```text
$ bantay lint src/app.ts
error: unexpected argument 'src/app.ts' found
```

## `bantay test`

`bantay test [PATH...] [--filter <rule_id>]` runs `*.test.bantay` test files in isolated
unit-test mode. Its discovery, filtering, execution, validation, output, and exit conditions are
defined in the
[CLI contract](https://github.com/karlrobeck/bantay/wiki/Language-Testing#cli-contract) of
[Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing). The conventions on
this page (stdout/stderr split, repository-relative POSIX paths, line and column numbering, no
colors or timestamps, exit-code meanings, and configuration discovery above) also apply to
`bantay test`. Test mode writes no files and never applies fixes.

## Related pages

- [Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase)
- [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing)
- [Rules](https://github.com/karlrobeck/bantay/wiki/Language-Rules)
- [File conventions](https://github.com/karlrobeck/bantay/wiki/Language-File-Conventions)
