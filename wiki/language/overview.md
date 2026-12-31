# Language overview

The **bantay rule language** is a declarative language for linting code and enforcing repository
conventions. It is written in `.bantay` files (one rule per file) and configured by `bantay.toml`.
The v0.1.0 language targets Rust, TypeScript, and JavaScript.

> This page describes the v0.1.0 language contract. The CLI and rule engine are under development;
> see [Rules](https://github.com/karlrobeck/bantay/wiki/Language-Rules) for the normative rule
> semantics.

## Two rule families, one file format

Every `.bantay` file declares exactly one rule. The rule body selects what is checked:

| Body | Kind | Checks |
| --- | --- | --- |
| `pattern <pattern>` | Code rule | Source structure in Rust, TypeScript, or JavaScript through the shared UAST |
| `files <path-pattern> where { ... }` | File rule | Path conventions for each file selected by a path pattern |
| `layout { require ... }` | Layout rule | Repository-level existence requirements such as required files or directories |

Code rules use a GritQL-inspired pattern language: code snippets, metavariables, UAST node patterns,
combinators, `where` conditions, diagnostics, and safe/unsafe rewrites. File and layout rules use
path patterns (`p"..."`) with captures, globs, and backreferences.

## Minimal examples

A code rule that bans `console.log` in TypeScript and offers a safe fix:

```bantay
rule no_console_log {
  title = "Disallow console.log",
  description = "Use the project logger instead of console.log.",
  level = "warn",
  languages = [typescript],
  pattern `console.log($message)` as $call where {
    register_diagnostic(
      span = $call,
      message = "Use logger.info instead of console.log.",
      severity = "warn",
      fix_kind = "safe"
    ),
    $call => `logger.info($message)`
  }
}
```

A layout rule that requires `AGENTS.md` at the repository root:

```bantay
rule required_agents_md {
  level = "error",
  description = "Repositories document agent guidance in AGENTS.md.",
  layout {
    require p"AGENTS.md" message = "Add an AGENTS.md at the repository root."
  }
}
```

## Rulebase

A **rulebase** is a set of `.bantay` rules plus a `bantay.toml` configuration file. By default, bantay
looks for `.bantay` files recursively in the `rules/` directory next to `bantay.toml`. The
configuration can:

- point at one or more rulebase directories (`rulebase`),
- restrict target languages (`languages`),
- include or exclude repository paths (`include`, `exclude`), and
- override a rule's level, including disabling it with `"off"` (`[rules.<id>]`).

Rule IDs are snake_case identifiers declared in the rule file (`rule no_console_log { ... }`). The
file name should match the rule ID (`no_console_log.bantay`). Duplicate rule IDs across a rulebase
are an error. See [Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase)
for the schema and precedence rules.

## How evaluation works

1. **Discover rules.** bantay loads `bantay.toml`, scans the configured rulebase directories for
   `.bantay` files in a deterministic order, and validates each rule.
2. **Select entries.** Repository files and directories are enumerated relative to the directory
   containing `bantay.toml`, excluding `.git/`, Git-ignored paths, and paths matched by `exclude`.
   `include` and `exclude` apply to both rule families.
3. **Run code rules.** Each target source file is parsed in its language and lowered to the
   language-neutral [UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST). The rule's
   pattern is matched against the UAST; `where` conditions filter matches and register diagnostics.
   Rewrites replace matched source spans.
4. **Run file and layout rules.** `files` rules test each selected file path against the path
   selector and its `where` conditions. `layout` rules run once per repository and check each
   `require` item. All path matching uses normalized POSIX paths relative to the repository root.
5. **Apply configuration.** Effective levels and target languages are resolved from `bantay.toml`
   and rule metadata (see [Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase)).

Code rules require at least one `register_diagnostic(...)` call to report a finding. File rules
report through `register_diagnostic(path = ..., ...)`; layout requirements report automatically when
an item is missing. File conventions do not offer fixes in v0.1.0.

## Terms

| Term | Meaning |
| --- | --- |
| Rule | One `.bantay` file declaring an ID, metadata, and one body (`pattern`, `files`, or `layout`) |
| Rulebase | A directory of `.bantay` files plus `bantay.toml` |
| Code rule | A `pattern` rule matching UAST nodes or language snippets |
| File rule | A `files` rule matching repository file paths |
| Layout rule | A `layout` rule checking repository-level required paths |
| UAST | The shared tree representation every supported source language lowers to |
| Snippet | Source code in backticks (or a language-tagged string) that is parsed into UAST |
| Metavariable | A `$name` placeholder bound during matching; also used for path captures |
| Path pattern | A `p"..."` literal with globs and `{capture}` placeholders |
| Diagnostic | A reported finding with a rule ID, message, severity, and a span or path |
| Fix | A `=>` rewrite attached to a code-rule diagnostic, marked `safe` or `unsafe` |

## Prior art

bantay is an independent language; its syntax is inspired by, not compatible with, the following
projects:

- [GritQL](https://docs.grit.io/language/overview) and its
  [patterns](https://docs.grit.io/language/patterns),
  [conditions](https://docs.grit.io/language/conditions),
  [syntax reference](https://docs.grit.io/language/syntax),
  [target languages](https://docs.grit.io/language/target-languages), and
  [configuration](https://docs.grit.io/guides/config) — snippet patterns, metavariables, `where`
  conditions, combinators, and rule metadata.
- [Biome's GritQL plugins](https://biomejs.dev/reference/gritql/) and
  [plugin guide](https://biomejs.dev/guides/plugins/) — `register_diagnostic`, `fix_kind`
  (`safe` / `unsafe`), and plugin ergonomics.
- [GritQL source](https://github.com/biomejs/gritql) — implementation reference for pattern
  semantics.
- [JetBrains UAST](https://plugins.jetbrains.com/docs/intellij/uast.html) — a language-independent
  layer over language-specific syntax trees for analyzers that target several languages.
- [Semgrep](https://docs.semgrep.dev/writing-rules/overview) — a generic AST factorized across
  languages and rule authoring that separates matching from diagnostics.
- [ast-grep rule configuration](https://ast-grep.github.io/guide/rule-config.html) — declarative
  rule metadata and pattern composition.
- [Tree-sitter](https://tree-sitter.github.io/tree-sitter/) — incremental parsing foundations for
  per-language grammars.

## Versioning

This specification is the **v0.1.0** contract. Pre-1.0, breaking language changes bump the minor
version and everything else bumps the patch version (see
[CONTRIBUTING.md](https://github.com/karlrobeck/bantay/blob/main/CONTRIBUTING.md)). Language changes
update the wiki contract first: tokens and keywords in
[Tokens](https://github.com/karlrobeck/bantay/wiki/Reference-Tokens) and
[Keywords](https://github.com/karlrobeck/bantay/wiki/Reference-Keywords), grammar in
[Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax), and node kinds in
[UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST).
