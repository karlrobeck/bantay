# Rulebase and configuration

A **rulebase** is a set of `.bantay` rules plus a `bantay.toml` configuration file. This page is the
reference for `bantay.toml`, rule discovery, and how configuration overrides rule metadata. The
CLI and engine are under development in v0.1.0; this page defines the configuration contract.

## Root

The **repository root** is the directory containing `bantay.toml`. All configuration paths and all
path patterns are resolved relative to that directory. When no `bantay.toml` exists, the root is the
Git worktree root, or the current working directory outside a Git repository, and defaults apply.

## Schema

```toml
# bantay.toml — configuration schema version 0.1
version = "0.1"

# Directories containing .bantay rule files, relative to this file.
rulebase = ["rules"]

# Target languages for pattern rules. Defaults to all eight supported languages.
languages = ["rust", "typescript", "javascript", "json", "yaml", "toml", "xml", "html"]

# Repository path filters applied to every rule kind and [[schemas]] mappings. Defaults: include all, exclude none.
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
```

| Key | Type | Default | Meaning |
| --- | --- | --- | --- |
| `version` | string | `"0.1"` | Configuration schema version; must be `"0.1"` in v0.1.0 |
| `rulebase` | list of strings | `["rules"]` | Directories scanned recursively for `*.bantay` files |
| `languages` | list of strings | all eight supported IDs | Target languages for `pattern` rules; values must be supported language IDs |
| `include` | list of strings | `["**"]` | Repository-relative globs; an entry must match at least one pattern to be selected |
| `exclude` | list of strings | `[]` | Repository-relative globs; matching entries are skipped |
| `[rules.<id>]` | table | none | Per-rule overrides; currently only `level` is defined |
| `[rules.<id>].level` | string | none | Effective level: `"error"`, `"warn"`, `"info"`, `"hint"`, or `"off"` |
| `[[schemas]]` | array of tables | none | Whole-file JSON Schema validation entries for data files; see below |

Unknown top-level keys, unknown keys in `[rules.<id>]`, unknown rule IDs in `[rules]`, unknown
language IDs, invalid enum values, and invalid `[[schemas]]` entries are configuration errors.

## Discovery and selection

1. **Load configuration.** `bantay.toml` is parsed and validated. Missing configuration is not an
   error; defaults apply.
2. **Discover rules.** Each `rulebase` directory is resolved relative to the root and scanned
   recursively for `*.bantay` files in ascending lexicographic path order. A configured directory
   that does not exist is an error. Each file must contain exactly one rule; duplicate rule IDs
   across the rulebase are an error. Rule IDs and file names should match (`<rule_id>.bantay`), but
   a mismatch is not an error.
3. **Enumerate entries.** Files and directories are walked from the root in ascending lexicographic
   path order. `.git/` is always skipped, and Git-ignored paths are skipped when the root is inside
   a Git worktree. `include` and `exclude` filter entries: an entry is selected only when it
   matches at least one `include` glob and no `exclude` glob. A skipped directory is skipped with
   all of its descendants.
4. **Run rules.** Pattern rules run against selected files in their effective languages and family
   (code, data, or markup); `files` rules run against selected files; `layout` rules check
   `require` paths against selected entries.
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

## Precedence

| Setting | Resolution |
| --- | --- |
| Rule level | `[rules.<id>].level` in `bantay.toml`, then the rule's `level` metadata, then `"warn"` |
| Diagnostic severity | `severity` argument of `register_diagnostic`, then the rule's effective level |
| Pattern rule languages | The rule's `languages` metadata intersected with config `languages`; when `languages` metadata is absent, config `languages` is used. With `profile`, compatible languages are intersected with config `languages` when `languages` metadata is absent |
| Profile gate | A rule with `profile` runs only on documents detected as that profile (per document for YAML streams) |
| File and layout rules | Not filtered by `languages`; `languages`, `profile`, and `resolve_refs` metadata are validation errors; `include`/`exclude` apply |
| Fix safety | `fix_kind` argument of `register_diagnostic`, then `"unsafe"`; fixes are code-family only |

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

## Rule metadata reference

| Metadata | Applies to | Notes |
| --- | --- | --- |
| `title` | all rules | Defaults to the rule ID |
| `description` | all rules | Used as the default message for layout `require` items without `message` |
| `level` | all rules | Defaults to `"warn"`; overridden by `[rules.<id>].level` |
| `languages` | `pattern` rules only | Invalid on `files` and `layout` rules; effective languages must be one family |
| `profile` | data-family `pattern` rules only | `openapi`, `json_schema`, `compose`, or `kubernetes`; invalid on file/layout/code/markup rules |
| `resolve_refs` | data-family `pattern` rules only | Boolean; default `false`; resolves `$ref` mappings in the selector data view |
| `tags` | all rules | Free-form list of strings |

See [Rules](https://github.com/karlrobeck/bantay/wiki/Language-Rules) for rule bodies, diagnostics,
and fixes, [File conventions](https://github.com/karlrobeck/bantay/wiki/Language-File-Conventions)
for path-pattern semantics, [Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats)
for selector semantics, and [Profiles](https://github.com/karlrobeck/bantay/wiki/Language-Profiles)
for profile detection and schema wiring.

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
