# Language overview

The **bantay rule language** is a declarative language for linting code and documents and enforcing
repository conventions. It is written in `.bantay` files (one rule per file) and configured by
`bantay.toml`. The v0.1.0 language targets:

- **Code:** Rust, TypeScript, JavaScript (UAST 0.2 Code UAST).
- **Data:** JSON, YAML, TOML (UAST 0.2 data nodes).
- **Markup:** XML, HTML (UAST 0.2 markup nodes).

> This page describes the v0.1.0 language contract. The CLI and rule engine are under development;
> see [Rules](https://github.com/karlrobeck/bantay/wiki/Language-Rules) for the normative rule
> semantics.

## Rule bodies and language families

Every `.bantay` file declares exactly one rule. The rule body selects what is checked:

| Body | Kind | Checks |
| --- | --- | --- |
| `pattern <pattern>` | Pattern rule | Code structure (Rust/TypeScript/JavaScript), data documents (JSON/YAML/TOML), or markup documents (XML/HTML) |
| `files <path-pattern> where { ... }` | File rule | Path conventions for each file selected by a path pattern |
| `layout { require ... }` | Layout rule | Repository-level existence requirements such as required files or directories |
| `dependencies { forbid ... allow ... }` | Dependency rule | Direct resolved import/export boundaries between repository code files |

A `pattern` rule belongs to one **language family**:

| Family | Languages | Primitives |
| --- | --- | --- |
| code | `rust`, `typescript`, `javascript` | Code snippets, Code UAST node patterns, diagnostics, safe/unsafe fixes (`=>`) |
| data | `json`, `yaml`, `toml` | `jp"..."` JSONPath selectors, Document UAST node patterns, `profile`, `resolve_refs`, `schema(...)` |
| markup | `xml`, `html` | `xp"..."` XPath selectors, Document UAST node patterns |

Mixing families in a rule's non-empty effective languages is a validation error. Document rules
(data and markup), file rules, layout rules, and dependency rules are diagnostics-only in v0.1.0.
File rules use path patterns (`p"..."`) with captures, globs, and backreferences; layout `require`
items and dependency `from`/`to` patterns accept globs and alternations only (no captures).
Dependency rules target code languages only and check direct resolved edges with
`forbid`/`allow`; see [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies)
for resolution and
[limitations and prior-art differences](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies#limitations-and-prior-art-differences).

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

A data rule for OpenAPI documents (JSON or YAML) that requires operation summaries:

```bantay
rule openapi_operation_summary {
  level = "warn",
  description = "Every operation needs a summary.",
  profile = openapi,
  languages = [json, yaml],
  pattern jp"$.paths.*[?(@property == 'get' || @property == 'post')]" as $operation where {
    ! $operation <: jp"$.summary",
    register_diagnostic(span = $operation, message = "Add a summary to this operation.")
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
- include or exclude repository paths (`include`, `exclude`),
- override a rule's level, including disabling it with `"off"` (`[rules.<id>]`),
- validate data files against repository-local JSON Schemas (`[[schemas]]`), and
- declare TypeScript/JavaScript import aliases for dependency rules (`[[imports.aliases]]`).

Rule tests use separate `*.test.bantay` files and the dedicated `bantay test` subcommand; see
[Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing).

Rule IDs are snake_case identifiers declared in the rule file (`rule no_console_log { ... }`). The
file name should match the rule ID (`no_console_log.bantay`). Duplicate rule IDs across a rulebase
are an error. See [Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase)
for the schema and precedence rules.

## Profiles

Profiles identify well-known documents layered over JSON/YAML that custom rules can target:
`openapi` (OpenAPI 3.0/3.1/3.2), `json_schema`, `compose`, and `kubernetes`. A rule with
`profile = openapi` runs only on documents detected as OpenAPI; YAML multi-document files are
detected per document.

Profiles only detect and gate in v0.1.0; bantay does not bundle schemas or rulesets. Validate with
repository-local JSON Schema files (dialects 2020-12, draft-07, and draft-04) using
`schema(file = p"...")` in a rule or `[[schemas]]` in `bantay.toml`. `resolve_refs = true` resolves
`$ref` mappings in the data view (internal JSON Pointers and repo-relative files). See
[Profiles](https://github.com/karlrobeck/bantay/wiki/Language-Profiles) for detection rules and
schema wiring, [Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats)
for selector dialects (`jp"..."`, `xp"..."`) and parser behavior, and
[External references](https://github.com/karlrobeck/bantay/wiki/External-References) for the
specifications the language is grounded in.

## How evaluation works

1. **Discover rules.** bantay loads `bantay.toml`, scans the configured rulebase directories for
   `.bantay` files (skipping `*.test.bantay`) in a deterministic order, and validates each rule
   (metadata, family, selectors, schemas, profiles). Test files are discovered separately by
   `bantay test`.
2. **Select entries.** Repository files and directories are enumerated relative to the directory
   containing `bantay.toml`, excluding `.git/`, Git-ignored paths, and paths matched by `exclude`.
   `include` and `exclude` apply to rule importer/entry selection and schema mappings; dependency
   resolution targets use the full repository file index.
3. **Run code rules.** Each target source file is parsed in its language and lowered to the Code
   UAST. Code patterns are tested at every UAST node; `where` conditions filter matches and register
   diagnostics; rewrites replace matched source spans.
4. **Run document rules.** Data files (JSON/YAML/TOML) are parsed into the data UAST and markup files
   (XML/HTML) into the markup UAST. A document rule's top-level pattern matches each document
   subject (per YAML document for data; the `document` node for markup) using selectors and node
   patterns; `where` conditions register diagnostics on node spans. Profile rules run only on
   detected documents; `resolve_refs` and `schema(...)` act on the data view.
5. **Run file and layout rules.** `files` rules test each selected file path against the path
   selector and its `where` conditions. `layout` rules run once per repository and check each
   `require` item. All path matching uses normalized POSIX paths relative to the repository root.
6. **Run dependency rules.** Dependency rules resolve static imports/exports from selected code
   files, match direct edges against `forbid`/`allow` clauses, and report diagnostics at import or
   export statement spans. Engine-scoped resolution diagnostics report unresolved repository-local
   imports, unmatched repository-like prefixes (`@/` or `~/`), escaping/invalid paths, unsupported
   query/hash specifiers, and ambiguous Rust modules once per statement node per run.
7. **Run schema mappings.** Selected JSON/YAML/TOML files matching a `[[schemas]]` entry are
   validated against that entry's local JSON Schema; violations report diagnostics at node spans with
   JSON Pointers.
8. **Apply configuration.** Effective levels, languages, alias mappings, and profile intersections
   are resolved from `bantay.toml` and rule metadata (see
   [Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase)).

Pattern rules require at least one `register_diagnostic(...)` call to report a finding. File rules
report through `register_diagnostic(path = ..., ...)`; layout requirements and dependency rules
report automatically when an item is missing or a forbidden edge matches. Only code-family `pattern`
rules support fixes (`=>`, `fix_kind`); document, file, layout, and dependency rules are
diagnostics-only in v0.1.0. Malformed JSON, YAML, TOML, and XML documents report parse diagnostics
and are skipped by pattern rules; HTML5 parse errors report diagnostics but the recovered tree is
still evaluated. Code `pattern` rules evaluate each file independently and match raw import nodes;
`dependencies` rules perform resolved cross-file import boundary checks for direct edges (see
[Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies)). Rule fixtures and
assertions are specified in
[Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing).

## Terms

| Term | Meaning |
| --- | --- |
| Rule | One `.bantay` file declaring an ID, metadata, and one body (`pattern`, `files`, `layout`, or `dependencies`) |
| Rulebase | A directory of `.bantay` files plus `bantay.toml` (with optional `*.test.bantay` test files) |
| Code rule | A `pattern` rule matching Rust/TypeScript/JavaScript UAST or snippets |
| Data rule | A `pattern` rule matching JSON/YAML/TOML documents with `jp"..."` and data nodes |
| Markup rule | A `pattern` rule matching XML/HTML documents with `xp"..."` and markup nodes |
| File rule | A `files` rule matching repository file paths |
| Layout rule | A `layout` rule checking repository-level required paths |
| Dependency rule | A `dependencies` rule checking direct resolved import/export edges between repository code files |
| Import edge | A resolved static `import_statement`/`export_statement`/Rust `use` leaf from an importing file to a target repository file |
| Resolution diagnostic | An engine-scoped error diagnostic for an unresolved repository-local import, unmatched repository-like prefix (`@/` or `~/`), escaping/invalid path, unsupported query/hash specifier, or ambiguous Rust module |
| External specifier | A bare package, protocol/URL, or external crate that does not resolve to a repository file and is skipped by dependency `to` clauses |
| UAST | The shared tree representation (UAST 0.2): Code UAST plus Document UAST |
| Document UAST | The `document` root with data nodes (`mapping`, `entry`, `sequence`, `scalar`, `alias`) and markup nodes (`element`, `attribute`, `text`, `comment`, ...) |
| Snippet | Source code in backticks (or a language-tagged string) parsed into Code UAST; code-family rules only |
| Metavariable | A `$name` placeholder bound during matching; also used for path captures |
| Path pattern | A `p"..."` literal with globs and `{capture}` placeholders |
| Selector | A `jp"..."` JSONPath or `xp"..."` XPath pattern selecting document nodes |
| Data view | The resolved view that selectors traverse: YAML anchors/merge keys expanded, TOML normalized, `$ref` resolved only when `resolve_refs = true`; results are UAST nodes with spans (raw-backed nodes where present, synthesized TOML normalization nodes otherwise) |
| Profile | A detected document kind (`openapi`, `json_schema`, `compose`, `kubernetes`) used to gate data rules |
| Schema predicate | The built-in `schema(file = p"...", dialect = ...)` pattern for data nodes |
| Diagnostic | A reported finding with a message, severity, and a span or path; rule diagnostics also carry a rule ID, while parse, resolution, and `[[schemas]]` mapping diagnostics are engine-scoped and have no rule ID |
| Fix | A `=>` rewrite attached to a code-family `pattern` rule diagnostic, marked `safe` or `unsafe` |
| Test file | A `*.test.bantay` file containing one contextual `test <rule_id> { ... }` declaration and fixtures/assertions; parsed only by `bantay test` |
| Test case | A named `valid`, `invalid`, or `parameterized` case in a test file |
| Fixture | Virtual repository content declared in a test case (inline text, logical/storage file entries, or support files) |
| Parameterized case | A test case expanded row-wise from inline `parameters { row ... }` or an external `fixture.json` file using `@{name}` placeholders |
| Output assertion | The test `output` field asserting exact fixed text (single file or per-file map) |

## Prior art

bantay is an independent language; its syntax and semantics are inspired by, not compatible with,
the following projects:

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
- [Spectral rules](https://github.com/stoplightio/spectral/blob/develop/docs/guides/4a-rules.md) —
  `given`/`then` document rules with JSONPath, severity, and per-rule resolution.
- [Redocly configurable rules](https://redocly.com/docs/cli/rules/configurable-rules) — subject and
  assertion style for OpenAPI checks.
- [RFC 9535 JSONPath](https://www.rfc-editor.org/rfc/rfc9535.html) and
  [JSONPath Plus](https://github.com/JSONPath-Plus/JSONPath) — selector semantics and the supported
  JSONPath Plus subset (`~`, `@property` with bantay alias `@key`, `@path`).
- [OpenAPI Specification 3.1](https://spec.openapis.org/oas/v3.1.0.html),
  [Compose specification](https://github.com/compose-spec/compose-spec), and
  [kubeconform](https://github.com/yannh/kubeconform) — document formats and schema validation
  models for OpenAPI, Compose, and Kubernetes manifests.
- [Taplo](https://taplo.tamasfe.dev/) and [JSON Schema](https://json-schema.org/) — TOML parsing and
  JSON Schema-based validation.
- [WHATWG: HTML vs. XHTML](https://wiki.whatwg.org/wiki/HTML_vs._XHTML) and
  [ISO Schematron](https://schematron.com/document/2760.html) — HTML5 parsing differences and
  XPath-based XML validation.
- [dependency-cruiser](https://github.com/sverweij/dependency-cruiser/blob/main/doc/rules-reference.md),
  [ESLint `no-restricted-imports`](https://eslint.org/docs/latest/rules/no-restricted-imports),
  [import-linter](https://import-linter.readthedocs.io/en/stable/contract_types.html), and
  [Nx module boundaries](https://nx.dev/docs/core-features/code-organization/enforce-module-boundaries) —
  dependency boundary rules and prior art for `dependencies` rules.
- [Semgrep rule testing](https://docs.semgrep.dev/writing-rules/testing-rules),
  [ast-grep rule testing](https://ast-grep.github.io/guide/test-rule.html), and
  [ESLint RuleTester](https://eslint.org/docs/latest/integrate/nodejs-api#ruletester) — prior art for
  `*.test.bantay` fixtures and diagnostic assertions.

## Versioning

This specification is the **v0.1.0** contract, using **UAST 0.2**. Pre-1.0, breaking language
changes bump the minor version and everything else bumps the patch version (see
[CONTRIBUTING.md](https://github.com/karlrobeck/bantay/blob/main/CONTRIBUTING.md)). Language changes
update the wiki contract first: tokens and keywords in
[Tokens](https://github.com/karlrobeck/bantay/wiki/Reference-Tokens) and
[Keywords](https://github.com/karlrobeck/bantay/wiki/Reference-Keywords), grammar in
[Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax), matrices in
[Supported languages](https://github.com/karlrobeck/bantay/wiki/Reference-Languages) and
[Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats), and node
kinds in [UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST).
