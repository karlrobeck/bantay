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

# Target languages for code rules. Defaults to all supported languages.
languages = ["rust", "typescript", "javascript"]

# Repository path filters applied to every rule kind. Defaults: include all, exclude none.
include = ["**"]
exclude = ["target/**", "node_modules/**", "dist/**"]

# Per-rule level overrides. "off" disables a rule.
[rules.no_console_log]
level = "warn"
```

| Key | Type | Default | Meaning |
| --- | --- | --- | --- |
| `version` | string | `"0.1"` | Configuration schema version; must be `"0.1"` in v0.1.0 |
| `rulebase` | list of strings | `["rules"]` | Directories scanned recursively for `*.bantay` files |
| `languages` | list of strings | `["rust", "typescript", "javascript"]` | Target languages for code rules; values must be supported language IDs |
| `include` | list of strings | `["**"]` | Repository-relative globs; an entry must match at least one pattern to be selected |
| `exclude` | list of strings | `[]` | Repository-relative globs; matching entries are skipped |
| `[rules.<id>]` | table | none | Per-rule overrides; currently only `level` is defined |
| `[rules.<id>].level` | string | none | Effective level: `"error"`, `"warn"`, `"info"`, `"hint"`, or `"off"` |

Unknown top-level keys, unknown keys in `[rules.<id>]`, unknown rule IDs in `[rules]`, unknown
language IDs, and invalid enum values are configuration errors.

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
4. **Run rules.** Code rules run against selected source files in their effective languages; file
   rules run against selected files; layout rules check `require` paths against selected entries.

Filter globs use the same syntax as path patterns without captures: `*` within a segment, `**` as a
whole segment for zero or more segments, `?` for one character, and `{a,b}` literal alternation.
Patterns are repository-relative, case-sensitive, and use `/` separators.

## Precedence

| Setting | Resolution |
| --- | --- |
| Rule level | `[rules.<id>].level` in `bantay.toml`, then the rule's `level` metadata, then `"warn"` |
| Diagnostic severity | `severity` argument of `register_diagnostic`, then the rule's effective level |
| Code rule languages | The rule's `languages` metadata intersected with config `languages`; when `languages` metadata is absent, config `languages` is used |
| File and layout rules | Not filtered by `languages`; `languages` metadata is a validation error; `include`/`exclude` apply |
| Fix safety | `fix_kind` argument of `register_diagnostic`, then `"unsafe"` |

- If a code rule's `languages` metadata and the configured `languages` have no language in common,
  the rule is skipped. This is not an error.
- `level = "off"` (in config or rule metadata) disables the rule; disabled rules still must pass
  validation.
- Bare backtick snippets are valid only when the rule's effective language set has exactly one
  language. A multi-language rule must use language-tagged snippets and/or UAST node patterns.
- A language-tagged snippet must name a language in the rule's effective language set.

## Rule metadata reference

| Metadata | Applies to | Notes |
| --- | --- | --- |
| `title` | all rules | Defaults to the rule ID |
| `description` | all rules | Used as the default message for layout `require` items without `message` |
| `level` | all rules | Defaults to `"warn"`; overridden by `[rules.<id>].level` |
| `languages` | code rules only | Invalid on `files` and `layout` rules |
| `tags` | all rules | Free-form list of strings |

See [Rules](https://github.com/karlrobeck/bantay/wiki/Language-Rules) for rule bodies, diagnostics,
and fixes, and [File conventions](https://github.com/karlrobeck/bantay/wiki/Language-File-Conventions)
for path-pattern semantics.

## Example

```toml
version = "0.1"
rulebase = ["rules"]
languages = ["rust", "typescript", "javascript"]
exclude = ["target/**", "node_modules/**", "dist/**"]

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
