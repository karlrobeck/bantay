# Testing rules

bantay's v0.1.0 test model validates a rule against small, targeted fixtures before running it over a
repository. Tests live in separate `*.test.bantay` files and run through the dedicated `bantay test`
subcommand in an isolated, in-memory test mode.

The normative test-file grammar is in
[Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax#test-files); validation errors are
in [Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax#test-file-validation-errors)
and summarized below. Tokens are defined in
[Tokens](https://github.com/karlrobeck/bantay/wiki/Reference-Tokens). This page defines the test
model, fixtures, assertions, and CLI contract.

## Test files and declarations

- Test files use the `*.test.bantay` suffix and must be UTF-8 with LF line endings. The recommended
  filename is `<rule_id>.test.bantay`.
- A test file contains exactly one top-level `test <rule_id> { ... }` declaration and at least one
  test case. The declaration targets one loaded rule ID.
- `test` is a **contextual identifier**, not an active keyword. It is recognized as the declaration
  keyword only in `*.test.bantay` files. Existing rule IDs, path captures named `test`, `$test`
  metavariables, and UAST `test` fields remain valid; test files do not change the active keyword
  count.
- Normal rule discovery scans for `*.bantay` rule files and **skips** `*.test.bantay` files; test
  files are parsed only by `bantay test`.
- Multiple test files may target the same rule. Test and case names must be non-empty and case
  display names must be unique within a test file after row expansion.
- The expected-fix assertion field is `output`, not `fix`; `fix` remains reserved for future fix
  declarations.

## Lexical rules and placeholders

### `TEXT` raw text

`TEXT` is a raw text token valid only in test files. It uses either `"""..."""` or the alternate
delimiter `'''...'''`:

- No escape processing, `$` metavariable substitution, or `@{...}` expansion occurs in the lexer.
- The first newline immediately after the opening delimiter is trimmed. Remaining indentation,
  trailing newlines, and content are preserved; there is no dedent.
- Content cannot contain the matching closing delimiter. Use the alternate delimiter (for example,
  `'''...'''` for TOML content containing `"""`) or an external fixture file.
- Carriage returns are lexical errors in test files.

`source`, inline `file` content, `output`, and inline parameter row values may use `STRING` instead
of `TEXT` for single-line content; `STRING` uses the existing escape rules.

### Placeholders (`@{name}`)

Parameterized templates use `@{name}` placeholders:

- `name` matches `[A-Za-z_][A-Za-z0-9_]*` and is not an active or future-reserved keyword.
- `PARAM` is the standalone `@{name}` token in test files. Inside `STRING`, `TEXT`, and
  `PATH_PATTERN` tokens in parameterized template fields, the template pass scans the decoded token
  value for exact `@{name}` placeholders.
- In parameterized template fields, write `@@{name}` for a literal `@{name}`. Any `@{` that does
  not form a valid placeholder or `@@{name}` escape is a validation error.
- In non-parameterized cases, `@` and braces are ordinary literal characters inside fixture text;
  standalone `PARAM` tokens are validation errors outside `parameterized` cases.
- Expansion runs after lexing, `STRING` escape decoding, and `TEXT` newline trimming, and before
  fixture parsing, path validation, or assertion matching. Expansion is **single-pass**:
  parameter values are opaque and inserted text is never rescanned for placeholders.
- Placeholders are allowed only in parameterized template fields: `path`, `source`, `file` and
  `support file` logical/storage paths, `entries`, `output` texts and paths, `diagnostic(...)` fields
  (`message`, `severity`, `path`, `start_line`, `start_column`, `end_line`, `end_column`,
  `fix_kind`), and `diagnostics` count.
- The template pass scans only parameterized template fields. In parameterized cases, placeholder
  syntax (`@{name}`) in a prohibited field — `language`, `fixture` paths, declaration/case names, row
  names, row keys, or row values — is not substituted and is a validation error ("placeholders in
  forbidden fields"). Identifier fields (`language`, row keys) and concrete path fields (`fixture`)
  also fail their grammar or concrete-path validation for such syntax. In non-parameterized cases,
  template scanning is not active; `@` and braces inside `STRING`/`TEXT` literals are ordinary
  literal characters, and standalone `PARAM` tokens are validation errors.

## Fixture source modes and virtual repository

Every case builds a fresh **hermetic virtual repository** containing only its declared target files,
`support file` entries, and explicitly loaded external fixture files. Real repository source files
are never visible to the tested rule.

### Shared path and virtual-repository rules

- All fixture paths are repository-relative concrete POSIX paths after placeholder expansion: no
  leading `/` or `./`, no trailing `/`, no empty/`.`/`..` segments, no `//`, no globs, alternations,
  or captures, and never escaping the repository root. Symlinks outside the root are rejected.
- `fixture` JSON files, `file ... from ...` storage paths, and `support file ... from ...` storage
  paths are the only repository files read from disk. External fixture contents are loaded as-is
  (not placeholder-expanded) and must be UTF-8; CRLF/CR is normalized to LF for virtual content and
  output comparison.
- Rule-level `schema(file = p"...")` and `$ref` file resolution operate only on the case virtual
  repository. Schema existence, validity, remote `$ref`, and `$ref` escape checks for `schema(...)`
  are deferred from rule load time to each test case; a missing or invalid schema, remote schema
  reference, or referenced virtual file escaping the root in a case is a validation error (exit 2).
- Schema files referenced by `schema(...)` must be declared as `support file` entries (not target
  `file` entries) so they are not evaluated as target documents. Other `$ref` target files may be
  target or support files; target files are also evaluated by the target rule.
- `support file` entries participate in schema/`$ref`/import resolution but are not evaluated by the
  target rule.
- `[[schemas]]` whole-file mappings in `bantay.toml` are **not executed** by `bantay test` in
  v0.1.0; rule-level `schema(...)` predicates are testable with virtual support files.

### Fixture entries by target rule kind

| Target rule | Required fixture entries | Allowed `diagnostic(...)` fields | `output` |
| --- | --- | --- | --- |
| `pattern` code | `source` + `path`, or one or more target `file` entries | `message`, `severity`, `path`, `start_line`, `start_column`, `end_line`, `end_column`, `fix_kind` | Allowed (single text or per-file list) |
| `pattern` data/markup | `source` + `path`, or one or more target `file` entries | `message`, `severity`, `path`, `start_line`, `start_column`, `end_line`, `end_column` | Forbidden |
| `files` | Exactly one concrete `path` matching the rule selector | `message`, `severity`, `path` (required concrete path) | Forbidden |
| `layout` | `entries` (may be empty) | `message`, `severity`, `path` (concrete path or `null`) | Forbidden |
| `dependencies` | One or more target `file` entries | `message`, `severity`, `path` (required importer path), `start_line`, `start_column`, `end_line`, `end_column` | Forbidden |

### Pattern rules

- **Inline single-file case:** requires concrete `path = p"..."`, `source = TEXT | STRING`, and an
  optional `language = <id>`. The path extension determines the language using the table in
  [Supported languages](https://github.com/karlrobeck/bantay/wiki/Reference-Languages#languages-and-extensions);
  when `language` is also supplied it must agree with the extension. Unknown extensions require
  explicit `language`. `support file` entries are allowed.
- **Multi-file case:** one or more target `file` entries:
  - inline: `file p"logical/path" = TEXT | STRING`
  - external: `file p"logical/path" from p"storage/path"`
  - Each target file's language is inferred from its logical path extension (case-sensitive).
    Case-level `language`, `path`, and `source` are invalid with target `file` entries. Target files
    must use supported extensions and belong to one family. Inline and external target entries may
    be mixed in one case.
  - `support` files use the same inline/external forms and may have any supported extension; they
    are not evaluated.
- For single-file cases, `diagnostic(path = ...)` is optional and must equal the case file path when
  supplied. For multi-file cases, every `diagnostic(...)` must include `path = p"..."` identifying
  the producing virtual target file.
- Duplicate singleton entries (`language`, `path`, `source`, `diagnostics`, `output`, `entries`,
  `fixture`, `parameters`) and duplicate logical file paths are validation errors.

### `files` rules

- A case declares exactly one concrete `path = p"..."` candidate. The candidate must match the
  rule's `files` selector; a non-matching candidate is a validation error (it cannot pass
  vacuously).
- `source`, target `file`, `support file`, `language`, `entries`, `output`, and `fix_kind` fields
  are invalid.
- `diagnostic(...)` requires `path = p"..."` (the concrete target path) and does not accept span
  fields.

### `layout` rules

- `entries = [p"...", ...]` is required and is the **exact** virtual repository entry set (files or
  directories). No parent directories are implied; duplicates are validation errors; `entries = []`
  represents an empty repository.
- `source`, target/support `file`, `language`, case-level `path`, `output`, and `fix_kind` fields
  are invalid.
- `path = p"..."` in `diagnostic(...)` asserts a concrete-path diagnostic; `path = null` asserts a
  repository-level (no-path) wildcard diagnostic; omitting `path` leaves it unconstrained.
- Layout diagnostics are ordered by `require` declaration order.

### `dependencies` rules

- Dependency test cases use one or more target `file` entries (multi-file mode, inline or external
  logical/storage form) and optional `support file` entries. Case-level `source`, `path`,
  `language`, `entries`, `output`, and `fix_kind` are invalid.
- Each target file's language is inferred from its logical path extension (code languages only);
  target files must belong to the code family.
- Resolution runs against the case's hermetic virtual repository index. Repository
  `[[imports.aliases]]` entries from `bantay.toml` are loaded, but alias targets and resolved modules
  must be declared in the case. The real repository file index is not consulted.
- Every multi-file dependency `diagnostic(...)` assertion requires `path = p"..."` identifying the
  importing virtual file and may assert `message`, `severity`, span fields, and `path`; `fix_kind`
  and `output` are invalid. Engine resolution diagnostics are included in the observed diagnostic
  list and can be asserted with `diagnostic(...)` or `diagnostics = N`.

## Parameterized cases and `fixture.json`

A `parameterized` case expands each parameter row into one complete test case; there is no Cartesian
product expansion. Generated display names use `<template case name> [<row name>]`. Generated cases
follow the external `fixture.json` `rows` array order or the inline `row` declaration order; this
order drives execution and output. `fixture` paths are explicit, concrete repository-relative paths
inside the repository root; there is no implicit sidecar discovery and no placeholder expansion in
the `fixture` path.

- A parameterized case must contain exactly one parameter source: `fixture = p"concrete/path.json"`
  or an inline `parameters { row "name" { key = value, ... }, ... }` block. Non-parameterized cases
  must not contain either.
- A parameterized template must reference at least one placeholder. After merging `defaults` beneath
  a row's `values` (row values win), the merged map must contain exactly the referenced placeholder
  names. Unknown placeholders, missing values, and unreferenced merged values (including unreferenced
  `defaults`) are validation errors.
- Inline row names are non-empty, unique, and paired with a non-empty `parameters` block of scalar
  values: `STRING`, `TEXT`, `NUMBER`, `"-" NUMBER`, or `BOOL`. `null`, `PATH_PATTERN`, placeholders,
  lists, and objects are invalid. Duplicate keys in a row are invalid.
- Parameter and placeholder names match `[A-Za-z_][A-Za-z0-9_]*` and are not active or future-reserved
  keywords.

### `fixture.json` schema

```json
{
  "version": "0.1",
  "defaults": { "severity": "warn" },
  "rows": [
    { "name": "string literal", "values": { "argument": "\"ready\"" } },
    { "name": "identifier", "values": { "argument": "value" } }
  ]
}
```

- Strict UTF-8 JSON with LF line endings, no comments, and no duplicate object keys (duplicate keys
  are validation errors, unlike document parsing). The file must be a regular file inside the
  repository root.
- Root object: required `"version": "0.1"`, optional `"defaults"` object, required non-empty
  `"rows"` array. Unknown root keys are errors.
- Row object: required unique non-empty `"name"` string and required `"values"` object. Unknown row
  keys are errors. `"values"` may be empty only when `defaults` supply every referenced placeholder.
- Parameter values must be JSON strings, numbers, or booleans. `null`, objects, and arrays are
  invalid. Numbers must be integers or fixed decimals without exponent, matching bantay `NUMBER`
  syntax (negative allowed).
- `defaults` values merge beneath each row's `values` (row values win). Unreferenced merged values
  and unreferenced `defaults` keys are validation errors.
- Duplicate row names, duplicate keys, empty row names, non-scalar values, invalid names, and unknown
  keys are validation errors.

### Scalar coercion and stringification

- Strings are inserted verbatim.
- Integers are inserted as base-10 digits. Fixed decimals are inserted as decimal text without
  exponent (inline values preserve their literal spelling; JSON numbers use canonical shortest
  decimal form without exponent).
- Booleans are inserted as `true` or `false`.
- `template_int` fields accept an integer or a string of decimal digits only; fractional, boolean,
  negative where a positive value is required, or out-of-range values are validation errors.
- Diagnostic span fields (`start_line`, `start_column`, `end_line`, `end_column`) must resolve to
  positive integers and `end` must not precede `start`. `diagnostics` count must resolve to an
  integer >= 1 in `invalid` cases.

## Assertions and diagnostics

### Observed diagnostic list

The observed diagnostic list for a case is the complete ordered diagnostics produced while
evaluating the target rule on the case virtual repository, including target-rule diagnostics and
engine diagnostics from fixture parsing, `$ref` resolution, and dependency import resolution.

Ordering is deterministic:

- Pattern and dependency rules process target files in ascending repository-relative POSIX path
  order.
- Within a file, diagnostics sort by source start byte, then source end byte, then kind (`parse` <
  `resolution` < `rule`), then rulebase discovery order, then resolved target repository path
  ascending (dependency rule diagnostics only), then leaf source order (dependency rule diagnostics
  only), then emission order.
- `files` cases have one candidate; `layout` diagnostics follow `require` declaration order.

### `valid` and `invalid`

- `valid` asserts zero observed diagnostics and no fix output. `diagnostic`, `diagnostics`, and
  `output` are invalid in `valid` cases.
- `invalid` requires at least one observed diagnostic and must specify exactly one of:
  - `diagnostics = N` (count-only; `N >= 1` or a placeholder resolving to an integer >= 1 per row),
    or
  - one or more `diagnostic(...)` entries matching the exact ordered observed diagnostic list.
- `diagnostics = N` is rejected together with explicit `diagnostic(...)` entries. `diagnostics = 0`
  is invalid in `invalid` cases.

### `diagnostic(...)` arguments

`diagnostic(...)` requires at least one argument. Fields are contextual identifiers:

- `message`: exact expected diagnostic message.
- `severity`: `"hint"`, `"info"`, `"warn"`, or `"error"`.
- `path`: concrete repository-relative path or `null` for repository-level layout diagnostics.
- `start_line`, `start_column`, `end_line`, `end_column`: span coordinates using UAST conventions —
  1-based line and column, start inclusive, end exclusive.
- `fix_kind`: `"safe"` or `"unsafe"`; valid only for code-family `pattern` rules.

Omitted fields are unconstrained; supplied fields must match exactly. Duplicate arguments, unknown
arguments, non-concrete expected paths (except `path = null`), and wrong fields for the rule kind are
validation errors. See the fixture matrix for per-rule-kind field restrictions.

### Fix output assertions

- `output = TEXT | STRING | PARAM` asserts exact fixed text for a case with exactly one target file.
- `output = [file p"path" = TEXT | STRING | PARAM, ...]` asserts per-file fixed text for a multi-target
  case. Listed paths must be target virtual files; unlisted target files and all support files must
  remain unchanged.
- Omitting `output` asserts that zero rewrite instructions are attached to reported diagnostics.
  When `output` is supplied, at least one rewrite must be attached and at least one listed target
  file's final text must differ from its original text. An empty output list is a validation error.
- All rewrite instructions attached to reported diagnostics apply in one pass in deterministic source
  order (start byte ascending, then end byte ascending, then emission order). Both `"safe"` and
  `"unsafe"` rewrites apply; `fix_kind` assertions check labels only.
- Overlapping or conflicting rewrite spans fail the case as a test failure (exit 1) with a clear
  message. Fixed output must parse cleanly without parser error diagnostics for the code language.
- `output` and `fix_kind` assertions are invalid for data/markup pattern rules and for `files`,
  `layout`, and `dependencies` rules.

## CLI contract

General CLI conventions (streams, repository-relative paths, line and column numbering, colors and
timestamps, exit-code meanings, and repository-root/configuration discovery) are defined in
[CLI](https://github.com/karlrobeck/bantay/wiki/Reference-CLI). This section defines the
`bantay test` command.

`bantay test [PATH...] [--filter <rule_id>]` runs test files in isolated unit-test mode.

### Discovery and filtering

- **Default discovery:** scan configured `rulebase` directories recursively for `*.test.bantay` in
  ascending repository-relative lexicographic path order. Configured rulebase directories that do
  not exist are configuration errors (exit 2).
- **Explicit paths:** `PATH...` are resolved relative to the repository root (not the current
  working directory); each must exist inside the repository root and either be a `*.test.bantay`
  file or a directory scanned recursively for `*.test.bantay` files. Explicit paths replace default
  discovery. Symlinks outside the repository root are rejected. Duplicate canonical paths are
  deduplicated; execution order is ascending repository-relative path order regardless of argument
  order.
- **Filtering:** `--filter <rule_id>` is repeatable and matches exact target rule IDs. Filtering
  applies to execution only, not loading/validation. An unknown filter rule ID or a filter matching
  no test declaration is exit 2.
- **Loading and validation order:** load and validate configuration; load and validate the complete
  rulebase (all rule files) and all discovered test files and referenced fixture JSON; then execute
  selected test declarations. Configuration, rule, test, fixture, or virtual-schema validation
  errors are exit 2 before any test executes.
- **Zero tests:** default discovery finding zero test files prints a deterministic summary and exits
  0; an explicit path selection that finds zero test files, or a filter matching zero tests, is exit
  2.

### Execution, output, and exit codes

- Write no files and do not scan repository source files for lint evaluation.
- Print deterministic per-file and per-generated-case results to stdout with repository-relative
  test file source locations and expected-vs-actual diagnostic/output diffs; errors go to stderr.
  Output contains no timestamps, durations, absolute paths, or TTY-dependent colors.
- Exit codes: `0` all selected tests passed; `1` one or more test assertion/fix failures; `2`
  configuration, discovery selection, parse/lex/validation errors (including invalid fixture JSON,
  missing/invalid virtual schema or referenced virtual file, unknown rule/filter, path escape, or
  malformed test file).

### Test isolation and configuration

- Unit-test mode ignores repository selection (`include`, `exclude`, `.git/`, Git-ignore), config
  `languages`, config `[rules.<id>].level` overrides, and config-level `level = "off"` gating.
- Config file syntax/keys are still validated, and `[[imports.aliases]]` entries from `bantay.toml`
  are loaded for dependency-rule tests. `[[schemas]]` whole-file mappings are not executed.
- Test-mode language rules apply only to `pattern` and `dependencies` cases. `files` and `layout`
  rules are language-agnostic and skip fixture-language, family, and profile validation.
- For a `pattern` or `dependencies` case, let `F` be the set of target fixture languages inferred
  from logical path extensions (or explicit `language` for an inline `source` case); support files
  are excluded. `F` must be non-empty because a case requires target files.
  - `F` is the effective test language set used for family, snippet, selector, profile, and
    dependency-family validation; config `languages` is ignored.
  - If the rule declares `languages`, every language in `F` must belong to that declared set;
    otherwise the case fails validation. Declared `languages` is a membership constraint and does not
    replace `F` as the effective test set. A rule declaring `languages = []` therefore rejects any
    target fixture language by this check.
  - For `pattern` rules, `F` must belong to one family. When the rule declares `profile`, every
    language in `F` must be profile-compatible and at least one target fixture document must be
    detected as that profile (per document for YAML streams); otherwise the case fails validation.
    This profile requirement applies whether or not `languages` is declared.
  - For `dependencies` rules, every language in `F` must be a code language (`rust`, `typescript`,
    `javascript`); declared code-only `languages`, when present, is a membership constraint as above.
- Rule metadata `level = "off"` runs tests with severity `"warn"`, since `"off"` is not a diagnostic
  severity. Other metadata levels and `register_diagnostic` severity overrides apply normally.

## Validation errors

Test files, fixture files, and test mode reject:

- Lexical/template errors: unterminated `TEXT`, invalid `TEXT` delimiter or carriage return, invalid
  `PARAM`/placeholder names, malformed `@{` in parameterized template fields, standalone `PARAM`
  tokens outside `parameterized` cases, reserved keywords as parameter/placeholder names, and
  unserializable values.
- Test declarations: zero or multiple `test` declarations, empty `test` declarations, duplicate case
  names or post-expansion display names, and unknown target rule IDs.
- Fixture fields: missing/unknown fields, invalid entry combinations by rule kind, duplicate
  singleton entries, duplicate file paths, mixing `source` with target `file` entries, mixing target
  files across families, invalid/inconsistent `language` versus path extension, unknown target
  extensions, `files` candidate paths not matching the rule selector, missing/duplicate layout
  `entries`, and schema files referenced by `schema(...)` declared as target `file` entries instead
  of `support file` entries.
- Parameterization: `parameterized` cases with both/neither `fixture` and `parameters` or duplicate
  `fixture`/`parameters` sources, non-parameterized cases with `fixture`/`parameters`, empty
  `parameters` blocks or rows, duplicate inline row names/keys, and parameterized templates with no
  placeholders.
- `fixture.json`: invalid version, unknown keys, duplicate object keys, invalid/duplicate/empty row
  names, empty rows array, non-scalar/null/exponent values, and invalid parameter names.
- Placeholders: unknown/missing/unreferenced placeholders, unreferenced defaults, placeholder syntax
  in prohibited fields of parameterized cases (`language`, `fixture` paths, names, row keys, row
  values), invalid scalar coercion, and unresolved/invalid span or count values.
- Test-mode language/profile errors: pattern or dependency cases with an empty target-language set;
  target fixture language outside declared `languages` (including `languages = []`); pattern effective
  languages mixing families; profile-incompatible fixture languages or no target fixture document
  detected as the rule's profile; dependency target fixture language not in the code family.
- Assertions: `valid` with `diagnostic`/`diagnostics`/`output`; `invalid` with neither assertion; both
  `diagnostics` and `diagnostic(...)`; `diagnostics = 0`; empty `diagnostic()` or duplicate/unknown
  arguments; wrong target fields for the rule kind; `fix_kind` outside code-family pattern rules;
  `output` outside code-family pattern rules or with an empty/wrong-shape output; multi-file pattern
  diagnostics missing `path` or naming a non-target file; diagnostic `path` naming a support file;
  `output` paths naming non-target or support files; `path = null` outside layout;
  non-concrete/duplicate output paths; and invalid enum values.
- Paths/schema content: globs, captures, or alternations where concrete paths are required; invalid
  concrete paths; fixture/storage/support/schema/referenced paths escaping the repository root;
  symlink escapes; missing, unreadable, invalid, or non-UTF-8 files; and remote schema `$ref`s or
  schema `$ref`s escaping the repository root.
- Placement: a rule body in a test file, test declarations or test-only entries in a rule file, and
  `*.test.bantay` treated as a rule file by normal discovery.

## Scope and non-goals (v0.1.0)

- Explicit assertions only; snapshot/golden update mode is deferred.
- Row-wise parameter expansion only; no Cartesian product matrices.
- No inline test blocks in `.bantay` rule files; tests live in `*.test.bantay`.
- `[[schemas]]` whole-file mappings are not executed by `bantay test`; rule-level `schema(...)`
  predicates are testable through virtual support files.
- No machine-readable/JUnit/JSON test report format in v0.1.0; output is deterministic
  human-readable text.
- No repository lint scan, config `include`/`exclude`/Git-ignore selection, or config language/level
  gating; test mode is isolated unit-test execution.
- Multi-file fix output assertions use per-file `output` maps; cross-file edits or creating,
  renaming, or deleting files are not part of rule fixes.

## Related pages

- [Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax#test-files) — test-file grammar
  and [validation errors](https://github.com/karlrobeck/bantay/wiki/Language-Syntax#test-file-validation-errors)
- [Tokens](https://github.com/karlrobeck/bantay/wiki/Reference-Tokens) —
  `TEXT`/`PARAM` tokens and lexical rules
- [Keywords](https://github.com/karlrobeck/bantay/wiki/Reference-Keywords) — contextual test
  identifiers
- [Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase) —
  `bantay test` discovery and config behavior
- [Rules](https://github.com/karlrobeck/bantay/wiki/Language-Rules) — rule bodies and diagnostics
- [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies) — dependency-rule
  testing details
- [Testing examples](https://github.com/karlrobeck/bantay/wiki/Examples-Testing)
