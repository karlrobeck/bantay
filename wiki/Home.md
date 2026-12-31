# bantay wiki

bantay is an all-in-one rule enforcer and linter for codebases, powered by a custom file extension
and DSL. This wiki is the **v0.1.0 language specification**: the contract for `.bantay` rule files,
the shared UAST, and the file conventions enforced through `bantay.toml`.

> The CLI and rule engine are under active development. The pages here define the v0.1.0 language
> contract; behavior that is not documented here is not part of v0.1.0.

## What bantay enforces

bantay has two rule families that share one `.bantay` file format and one rulebase:

- **Code rules** match structure, not text. Patterns use code snippets, metavariables, and UAST
  node patterns over a shared representation of Rust, TypeScript, and JavaScript. Rules report
  diagnostics and can apply safe or unsafe fixes.
- **File convention rules** enforce repository design conventions: required files such as
  `AGENTS.md`, directory layouts such as vertical slicing (`src/features/**`, `src/shared/**`),
  forbidden paths, and filename formats such as `{feature}.{type}.{ext}`.

## Start here

| If you want to... | Read |
| --- | --- |
| Understand the language and rulebase concepts | [Language overview](https://github.com/karlrobeck/bantay/wiki/Language-Overview) |
| Learn the syntax, patterns, and evaluation rules | [Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax) · [Patterns](https://github.com/karlrobeck/bantay/wiki/Language-Patterns) · [Rules](https://github.com/karlrobeck/bantay/wiki/Language-Rules) |
| Enforce repository structure and naming | [File conventions](https://github.com/karlrobeck/bantay/wiki/Language-File-Conventions) · [Repository convention examples](https://github.com/karlrobeck/bantay/wiki/Examples-Repository-Conventions) |
| Look up a token or keyword | [Tokens](https://github.com/karlrobeck/bantay/wiki/Reference-Tokens) · [Keywords](https://github.com/karlrobeck/bantay/wiki/Reference-Keywords) |
| Understand the shared AST | [UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST) |
| See which source languages are supported | [Supported languages](https://github.com/karlrobeck/bantay/wiki/Reference-Languages) |
| Configure rulebases and rule levels | [Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase) |
| Write a first rule | [Writing rules](https://github.com/karlrobeck/bantay/wiki/Guide-Writing-Rules) · [Rust examples](https://github.com/karlrobeck/bantay/wiki/Examples-Rust) · [TypeScript/JavaScript examples](https://github.com/karlrobeck/bantay/wiki/Examples-TypeScript-JavaScript) |

## v0.1.0 at a glance

- **Rule files:** `.bantay`, one rule per file, UTF-8, LF line endings.
- **Configuration:** `bantay.toml` at the repository root of the rulebase.
- **Source languages:** Rust (`rust`), TypeScript (`typescript`), JavaScript (`javascript`).
- **Code representation:** a language-neutral [UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST)
  lowered from each supported language.
- **Rule bodies:** `pattern` (code rule), `files` (per-file convention rule), and `layout`
  (repository-level requirement).
- **Fixes:** code rules can attach `safe` or `unsafe` rewrites; file conventions report
  diagnostics only in v0.1.0.

## Source and license

bantay is licensed under the MIT License. The source repository is
[`karlrobeck/bantay`](https://github.com/karlrobeck/bantay); the wiki source lives in
[`wiki/`](https://github.com/karlrobeck/bantay/tree/main/wiki). See
[CONTRIBUTING.md](https://github.com/karlrobeck/bantay/blob/main/CONTRIBUTING.md) for how the wiki
is published.
