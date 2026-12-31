# Rulebase and configuration

A **rulebase** is a set of `.bantay` rules plus a `bantay.toml` configuration file, with optional
`*.test.bantay` test files and `[[imports.aliases]]` mappings. This page is the reference for
`bantay.toml`, rule and test discovery, and how configuration overrides rule metadata. The CLI and
engine are under development in v0.1.0; this page defines the configuration contract.

## Root

The **repository root** is the directory containing the discovered `bantay.toml`. All configuration
paths and all path patterns are resolved relative to that directory. `bantay lint` and `bantay test`
locate the root and `bantay.toml` by walking upward from the current working directory through
ancestor directories to the Git worktree root, checking only the current working directory outside a
Git worktree; the first `bantay.toml` found is the configuration file. When no `bantay.toml` is
found, the root is the Git worktree root, or the current working directory outside a Git
repository, and defaults apply. See
[CLI](https://github.com/karlrobeck/bantay/wiki/Reference-CLI#configuration-discovery-and-repository-root).

## Schema

```toml
# bantay.toml — configuration schema version 0.1
version = "0.1"

# Directories containing .bantay rule files, relative to this file.
rulebase = ["rules"]

# Target languages for pattern and dependencies rules. Defaults to all eight supported languages.
languages = ["rust", "typescript", "javascript", "json", "yaml", "toml", "xml", "html"]

# Repository path filters applied to rule kinds and [[schemas]] mappings. Defaults: include all, exclude none.
include = ["**"]
exclude = ["target/**", "node_modules/**", "dist/**", ".git/**"]

# Per-rule level overrides. "off" disables a rule.
[rules.no_console_log]
level = "warn"

# Optional whole-file JSON Schema validation for data files.
[[schemas]]
include = ["Cargo.toml"]
file = "schemas/cargo.schema.json"
dialect = "draft-07"
level = "error"

# Optional TypeScript/JavaScript import aliases for dependency rules.
[[imports.aliases]]
prefix = "@/"
target = "src"
```

| Key | Type | Default | Meaning |
| --- | --- | --- | --- |
| `version` | string | `"0.1"` | Configuration schema version; must be `"0.1"` in v0.1.0 |
| `rulebase` | list of strings | `["rules"]` | Directories scanned recursively for `*.bantay` rule files (excluding `*.test.bantay`) |
| `languages` | list of strings | all eight supported IDs | Target languages for `pattern` and `dependencies` rules; values must be supported language IDs |
| `include` | list of strings | `["**"]` | Repository-relative globs; an entry must match at least one pattern to be selected |
| `exclude` | list of strings | `[]` | Repository-relative globs; matching entries are skipped |
| `[rules.<id>]` | table | none | Per-rule overrides; currently only `level` is defined |
| `[rules.<id>].level` | string | none | Effective level: `"error"`, `"warn"`, `"info"`, `"hint"`, or `"off"` |
| `[[schemas]]` | array of tables | none | Whole-file JSON Schema validation entries for data files; see below |
| `imports` | table | none | Optional dependency-analysis configuration; only `aliases` is defined |
| `[[imports.aliases]]` | array of tables | none | TypeScript/JavaScript import alias mappings for dependency rules; see below |

Unknown top-level keys, unknown keys in `[rules.<id>]` or `imports`, unknown rule IDs in `[rules]`,
unknown language IDs, invalid enum values, invalid `[[schemas]]` entries, and invalid
`[[imports.aliases]]` entries are configuration errors.

## Discovery and selection

1. **Load configuration.** `bantay.toml` is parsed and validated. Missing configuration is not an
   error; defaults apply.
2. **Discover rules.** Each `rulebase` directory is resolved relative to the root and scanned
   recursively for `*.bantay` files in ascending lexicographic path order, skipping
   `*.test.bantay` test files. A configured directory that does not exist is an error. Each rule
   file must contain exactly one rule; duplicate rule IDs across the rulebase are an error. Rule IDs
   and file names should match (`<rule_id>.bantay`), but a mismatch is not an error. Test files are
   discovered separately by `bantay test`; see [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing).
3. **Enumerate entries.** Files and directories are walked from the root in ascending lexicographic
   path order. `.git/` is always skipped, and Git-ignored paths are skipped when the root is inside
   a Git worktree. `include` and `exclude` filter entries: an entry is selected only when it
   matches at least one `include` glob and no `exclude` glob. A skipped directory is skipped with
   all of its descendants. The same selection applies to dependency-rule importer files; dependency
   resolution targets use the full repository file index, including excluded and Git-ignored files
   (see [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies)).
4. **Run rules.** Pattern rules run against selected files in their effective languages and family
   (code, data, or markup); `files` rules run against selected files; `layout` rules check
   `require` paths against selected entries; `dependencies` rules resolve static imports/exports from
   selected code files and check direct edges against `forbid`/`allow` clauses.
5. **Run schema mappings.** Each selected JSON/YAML/TOML file that matches a `[[schemas]]` entry is
   validated against that entry's schema; violations are reported as schema diagnostics.

Filter globs use the same syntax as path patterns without captures: `*` within a segment, `**` as a
whole segment for zero or more segments, `?` for one character, and `{a,b}` literal alternation.
Patterns are repository-relative, case-sensitive, and use `/` separators.

## Schema mappings (`[[schemas]]`)

`[[schemas]]` entries validate whole data files against a repository-local JSON Schema file and
report one diagnostic per violation. They are independent of bundled profiles; see
[Profiles](https://github.com/karlrobeck/bantay/wiki/Language-Profiles) for the full behavior.

| Key | Type | Required | Meaning |
| --- | --- | --- | --- |
| `include` | list of strings | yes | Repository-relative globs selecting data files to validate |
| `file` | string | yes | Repository-relative path to the JSON Schema file |
| `dialect` | string | no | `"2020-12"`, `"draft-07"`, or `"draft-04"`; inferred from `$schema`, else `"2020-12"` |
| `level` | string | no | Diagnostic level (`"error"`, `"warn"`, `"info"`, `"hint"`); default `"error"` |

- Entries are evaluated in declaration order; the first matching entry applies to a file.
- Matching files in code or markup families are ignored.
- Each document in a YAML multi-document file is validated separately against the same entry's
  schema; mixed-kind Kubernetes streams therefore need per-kind `schema(...)` rules instead of one
  entry covering the whole stream.
- Violations report a diagnostic at the invalid node's span with the JSON Pointer in the message.
- Schema files and their `$ref`s must stay inside the repository root; remote schema URLs are
  invalid. Missing or malformed schema files are configuration errors.

## Import aliases

`[[imports.aliases]]` configures explicit TypeScript/JavaScript import alias prefixes for
`dependencies` rules. bantay does not read `tsconfig.json`, `package.json`, or `Cargo.toml`.

| Key | Type | Required | Meaning |
| --- | --- | --- | --- |
| `prefix` | string | yes | Non-empty case-sensitive literal specifier prefix |
| `target` | string | yes | Canonical repository-relative path prefix (file or directory) |

- `imports` is optional. The only supported key is `aliases`, an array of tables; use
  `[[imports.aliases]]` for one or more entries. Unknown keys, wrong types, missing keys, non-table
  `imports`/`aliases`, and empty/invalid values are configuration errors.
- `prefix` cannot contain backslash, NUL, or a leading `/`, `./`, or `../`. Matching is raw literal
  prefix matching (no implicit segment boundary); longest matching prefix wins. Exact duplicate
  prefixes are configuration errors; overlapping prefixes are allowed and resolved by longest match.
- `target` must be a canonical repository-relative path prefix: no leading `/` or `./`, no trailing
  `/`, no empty/`.`/`..` segments, no backslash/NUL, and no path-pattern metacharacters. It may name
  a file or directory and need not exist at configuration validation time; missing targets become
  resolution diagnostics when used.
- Alias substitution is one pass: join `target` and the remaining specifier with a single `/` when
  the remainder is non-empty (stripping any leading `/` from the remainder), or `target` alone when
  the remainder is empty, then apply the normal TypeScript/JavaScript extension/index resolution
  algorithm. The result must stay inside the repository root.
- Aliases apply only to TypeScript/JavaScript specifiers; Rust aliases are not supported in v0.1.0.
  See [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies) for the
  resolution algorithm and diagnostics.

## Precedence

| Setting | Resolution |
| --- | --- |
| Rule level | `[rules.<id>].level` in `bantay.toml`, then the rule's `level` metadata, then `"warn"` |
| Diagnostic severity | `severity` argument of `register_diagnostic`, then the rule's effective level |
| Pattern rule languages | The rule's `languages` metadata intersected with config `languages`; when `languages` metadata is absent, config `languages` is used. With `profile`, compatible languages are intersected with config `languages` when `languages` metadata is absent |
| Dependency rule languages | Declared `languages` must contain only code language IDs; when absent, the declared-or-default set is all three code languages. Effective languages are that set intersected with config `languages`; an empty effective set skips the rule |
| Profile gate | A rule with `profile` runs only on documents detected as that profile (per document for YAML streams) |
| File, layout, and dependency rules | File and layout rules are not filtered by `languages`; `languages`, `profile`, and `resolve_refs` metadata are validation errors there. Dependency rules accept code-only `languages`; `profile`, `resolve_refs`, conditions, `register_diagnostic`, and fixes are validation errors. `include`/`exclude` apply to importers; dependency resolution targets use the full repository index |
| Fix safety | `fix_kind` argument of `register_diagnostic`, then `"unsafe"`; fixes are code-family pattern rules only |

- If a pattern rule's effective language set is empty, the rule is skipped. This is not an error.
  Structural and metadata validation still run, but family-specific and snippet-language checks apply
  only when the effective language set is non-empty.
- When the effective language set is non-empty, mixed language families in it are a validation
  error.
- `level = "off"` (in config or rule metadata) disables the rule; disabled rules still undergo
  structural/metadata validation and any family/snippet checks that apply to their effective
  language set.
- When the rule's effective language set is non-empty, bare backtick snippets are valid only if it
  has exactly one code language; rules with an empty effective set are skipped. Snippets are invalid
  in data and markup rules.
- When the effective language set is non-empty, a language-tagged snippet must name a language in
  the effective language set.
- Dependency rules skip when their effective language set is empty. Dependency resolution
  diagnostics are engine-scoped errors emitted once per unresolved statement node per run and are
  not suppressed by `level = "off"`; see
  [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies).

## Rule metadata reference

| Metadata | Applies to | Notes |
| --- | --- | --- |
| `title` | all rules | Defaults to the rule ID |
| `description` | all rules | Used as the default message for layout `require` items without `message`, and for dependency `forbid` clauses without `message` when non-empty |
| `level` | all rules | Defaults to `"warn"`; overridden by `[rules.<id>].level` |
| `languages` | `pattern` and `dependencies` rules | Invalid on `files` and `layout` rules; pattern effective languages must be one family; dependency `languages` accepts only code language IDs |
| `profile` | data-family `pattern` rules only | `openapi`, `json_schema`, `compose`, or `kubernetes`; invalid on file/layout/dependency/code/markup rules |
| `resolve_refs` | data-family `pattern` rules only | Boolean; default `false`; resolves `$ref` mappings in the selector data view; invalid on dependencies |
| `tags` | all rules | Free-form list of strings |

See [Rules](https://github.com/karlrobeck/bantay/wiki/Language-Rules) for rule bodies, diagnostics,
and fixes, [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies) for
dependency resolution and aliases, [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing)
for `bantay test`, [File conventions](https://github.com/karlrobeck/bantay/wiki/Language-File-Conventions)
for path-pattern semantics, [Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats)
for selector semantics, and [Profiles](https://github.com/karlrobeck/bantay/wiki/Language-Profiles)
for profile detection and schema wiring.

## Test discovery and `bantay test`

`bantay test [PATH...] [--filter <rule_id>]` runs `*.test.bantay` files in isolated unit-test mode.
Each test file contains one contextual top-level `test <rule_id> { ... }` declaration and at least
one case. `test` is not an active keyword and test files add no active keyword (`dependencies` is the
29th active keyword). The expected-fix assertion field is `output`; `fix` remains reserved.

- **Discovery:** default discovery scans configured `rulebase` directories recursively for
  `*.test.bantay` files in ascending repository-relative lexicographic path order. Explicit
  `PATH...` arguments are resolved relative to the repository root, replace default discovery, and
  must exist inside the repository root as `*.test.bantay` files or directories scanned recursively
  for `*.test.bantay` files. Symlinks outside the root are rejected; duplicate canonical paths are
  deduplicated; execution order is ascending repository-relative path order regardless of argument
  order.
- **Filtering:** `--filter <rule_id>` is repeatable, matches exact target rule IDs, and filters
  execution only after all discovered files are loaded and validated. An unknown filter rule ID or
  a filter matching no test declaration is exit 2.
- **Fixture paths:** `fixture = p"..."` parameter files and `file`/`support file` storage paths are
  repository-relative concrete paths resolved from the repository root and confined inside it; the
  `fixture` path is not placeholder-expanded (placeholder syntax there is a validation error) and
  there is no sidecar auto-discovery.
- **Validation order:** configuration, the complete rulebase, all discovered test files, referenced
  `fixture.json` files, and virtual schemas are validated before execution. Validation errors exit 2.
- **Zero tests:** default discovery finding zero test files exits 0 with a deterministic summary;
  explicit paths selecting zero files or a filter matching zero tests is exit 2.
- **Test isolation:** each case runs in a fresh hermetic in-memory virtual repository containing only
  its declared target files, `support file` entries, and explicitly loaded external fixtures; test
  mode writes no files and does not scan repository source files. Unit-test mode ignores repository
  selection (`include`, `exclude`, `.git/`, Git-ignore), config `languages`, config
  `[rules.<id>].level` overrides, and config-level `level = "off"` gating. Config syntax/keys are
  still validated, repository `[[imports.aliases]]` entries are loaded for dependency tests, and
  `[[schemas]]` whole-file mappings are not executed. For `pattern` and `dependencies` cases, target
  fixture languages are the effective test languages and must satisfy declared `languages` membership
  and profile compatibility; `files` and `layout` cases are language-agnostic (see
  [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing#test-isolation-and-configuration)).
  Rule metadata `level = "off"` runs tests with severity `"warn"`.
- **Output and exit codes:** deterministic human-readable stdout with repository-relative source
  locations and expected/actual diffs; errors on stderr; no timestamps, durations, absolute paths,
  or TTY-dependent colors. Exit `0` all selected tests passed, `1` test assertion/fix failure, `2`
  configuration, discovery selection, parse/lex/validation error.

The full test grammar, fixture modes, parameter schema, assertions, validation errors, and examples
are in [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing) and
[Testing examples](https://github.com/karlrobeck/bantay/wiki/Examples-Testing).

## Example

```toml
version = "0.1"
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
```

With `rules/no_dbg.bantay`:

```bantay
rule no_dbg {
  level = "info",
  description = "Remove dbg! macros before merging.",
  languages = [rust],
  pattern macro_invocation(name = "dbg") as $call where {
    register_diagnostic(span = $call, message = "Remove dbg! before committing.")
  }
}
```

The effective level of `no_dbg` is `"error"` from `bantay.toml`, overriding the rule's `"info"`, and
its diagnostics default to the effective level.
