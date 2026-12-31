# bantay wiki

bantay is an all-in-one rule enforcer and linter for codebases, powered by a custom file extension
and DSL. This wiki is the **v0.1.0 language specification**: the contract for `.bantay` rule files,
`*.test.bantay` test files, the shared UAST, repository file conventions, dependency boundaries,
document formats, and profile-gated rules.

> The CLI and rule engine are under active development. The pages here define the v0.1.0 language
> contract; behavior that is not documented here is not part of v0.1.0.

## What bantay enforces

bantay has four rule bodies that share one `.bantay` file format and one rulebase:

- **Code pattern rules** match structure, not text, over a shared Code UAST for Rust, TypeScript,
  and JavaScript. Patterns use code snippets, metavariables, and UAST node patterns; rules report
  diagnostics and can apply safe or unsafe fixes.
- **Document pattern rules** lint structured data and markup: JSON/YAML/TOML through `jp"..."`
  JSONPath selectors and XML/HTML through `xp"..."` XPath selectors, using the shared Document UAST.
  `profile` metadata gates rules to OpenAPI, JSON Schema, Docker Compose, and Kubernetes documents;
  custom JSON Schema validation is wired with `schema(...)` or `[[schemas]]`.
- **File convention rules** (`files`, `layout`) enforce repository design conventions: required
  files such as `AGENTS.md`, directory layouts such as vertical slicing (`src/features/**`,
  `src/shared/**`), forbidden paths, and filename formats such as `{feature}.{type}.{ext}`.
- **Dependency rules** (`dependencies`) check direct resolved import/export boundaries between code
  files, using conventions plus `[[imports.aliases]]` in `bantay.toml`; they are diagnostics-only.

Rule tests live in separate `*.test.bantay` files and run with `bantay test` in isolated virtual
repositories; see [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing).

## Start here

| If you want to... | Read |
| --- | --- |
| Understand the language and rulebase concepts | [Language overview](https://github.com/karlrobeck/bantay/wiki/Language-Overview) |
| Learn the syntax, patterns, and evaluation rules | [Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax) · [Patterns](https://github.com/karlrobeck/bantay/wiki/Language-Patterns) · [Rules](https://github.com/karlrobeck/bantay/wiki/Language-Rules) |
| Run the CLI and read diagnostics and exit codes | [CLI](https://github.com/karlrobeck/bantay/wiki/Reference-CLI) |
| Enforce repository structure and naming | [File conventions](https://github.com/karlrobeck/bantay/wiki/Language-File-Conventions) · [Repository convention examples](https://github.com/karlrobeck/bantay/wiki/Examples-Repository-Conventions) |
| Enforce dependency boundaries between code files | [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies) · [Dependency examples](https://github.com/karlrobeck/bantay/wiki/Examples-Dependencies) |
| Test rules with fixtures and assertions | [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing) · [Testing examples](https://github.com/karlrobeck/bantay/wiki/Examples-Testing) |
| Lint JSON, YAML, TOML, XML, and HTML | [Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats) · [Data and markup examples](https://github.com/karlrobeck/bantay/wiki/Examples-Data-Markup) |
| Gate rules to OpenAPI, Compose, Kubernetes, JSON Schema | [Profiles and schema validation](https://github.com/karlrobeck/bantay/wiki/Language-Profiles) · [OpenAPI examples](https://github.com/karlrobeck/bantay/wiki/Examples-OpenAPI) · [Kubernetes and Compose examples](https://github.com/karlrobeck/bantay/wiki/Examples-Kubernetes-Compose) |
| Look up a token or keyword | [Tokens](https://github.com/karlrobeck/bantay/wiki/Reference-Tokens) · [Keywords](https://github.com/karlrobeck/bantay/wiki/Reference-Keywords) |
| Map Rust, TypeScript, and JavaScript syntax to UAST | [Supported languages](https://github.com/karlrobeck/bantay/wiki/Reference-Languages) |
| Look up the specifications behind the language | [External references](https://github.com/karlrobeck/bantay/wiki/External-References) |
| Understand the shared AST | [UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST) |
| Configure rulebases and rule levels | [Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase) |
| Write a first rule | [Writing rules](https://github.com/karlrobeck/bantay/wiki/Guide-Writing-Rules) · [Rust examples](https://github.com/karlrobeck/bantay/wiki/Examples-Rust) · [TypeScript/JavaScript examples](https://github.com/karlrobeck/bantay/wiki/Examples-TypeScript-JavaScript) |

## v0.1.0 at a glance

- **Rule files:** `.bantay`, one rule per file, UTF-8, LF line endings.
- **Test files:** `*.test.bantay`, one contextual `test <rule_id> { ... }` declaration per file,
  parsed only by `bantay test`; `test` is contextual-only and is not an active keyword.
- **Configuration:** `bantay.toml` at the repository root of the rulebase, including optional
  `[[imports.aliases]]` for TypeScript/JavaScript dependency resolution.
- **Languages:** Rust (`rust`), TypeScript (`typescript`), JavaScript (`javascript`); data formats
  JSON (`json`), YAML (`yaml`), TOML (`toml`); markup formats XML (`xml`), HTML (`html`).
- **Code representation:** UAST 0.2 — Code UAST plus the Document UAST for data and markup.
- **Rule bodies:** `pattern` (code, data, or markup depending on its language family), `files`
  (per-file convention rule), `layout` (repository-level requirement), and `dependencies` (direct
  resolved code import/export boundaries).
- **Selectors:** `jp"..."` (RFC 9535 JSONPath plus the JSONPath Plus subset `~`, `@property`
  with bantay alias `@key`, `@path`) for data; `xp"..."` (XPath 1.0 subset) for markup.
- **Profiles:** `openapi` (3.0/3.1/3.2), `json_schema`, `compose`, `kubernetes` — detection and
  gating only; no bundled schemas or rulesets.
- **Schema validation:** repository-local JSON Schemas via `schema(file = p"...")` or
  `[[schemas]]` entries in `bantay.toml` (2020-12, draft-07, and draft-04).
- **Fixes:** code-family `pattern` rules can attach `safe` or `unsafe` rewrites; data, markup, file,
  layout, and dependency rules report diagnostics only in v0.1.0.

## Source and license

bantay is licensed under the MIT License. The source repository is
[`karlrobeck/bantay`](https://github.com/karlrobeck/bantay); the wiki source lives in
[`wiki/`](https://github.com/karlrobeck/bantay/tree/main/wiki). See
[CONTRIBUTING.md](https://github.com/karlrobeck/bantay/blob/main/CONTRIBUTING.md) for how the wiki
is published.
