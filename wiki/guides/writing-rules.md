# Writing rules

This guide walks through writing `.bantay` rules for code conventions, dependency boundaries,
repository structure, and tests. Rule files are one rule per `.bantay` file; the full grammar is in
[Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax), and test files are specified in
[Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing).

## 1. Set up a rulebase

Create `bantay.toml` at the repository root and a `rules/` directory:

```toml
version = "0.1"
rulebase = ["rules"]
languages = ["rust", "typescript", "javascript", "json", "yaml", "toml", "xml", "html"]
exclude = ["target/**", "node_modules/**", "dist/**"]
```

Add `.bantay` files under `rules/`. The file name should match the rule ID
(`no_console_log.bantay` declares `rule no_console_log`). Rule IDs are unique snake_case
identifiers.

## 2. Write a first code rule

A code rule starts with `pattern` and reports through `register_diagnostic`. This TypeScript rule
matches `console.log(...)` and attaches a safe rewrite:

```bantay
// rules/no_console_log.bantay
rule no_console_log {
  title = "Disallow console.log",
  description = "Use the project logger instead of console.log.",
  level = "warn",
  languages = [typescript],
  pattern `console.log($message)` as $call where {
    register_diagnostic(
      span = $call,
      message = "Use logger.info instead of console.log.",
      fix_kind = "safe"
    ),
    $call => `logger.info($message)`
  }
}
```

- The backtick snippet is parsed as TypeScript and lowered to UAST. It is valid because the rule's
  effective language set is one language (`typescript`).
- `as $call` binds the whole call expression so `span = $call` targets it.
- `$message` captures the argument and is reused in the rewrite; reusing a metavariable requires the
  same matched structure.
- `fix_kind = "safe"` marks the `=>` rewrite as semantics-preserving.

For `src/app.ts` containing `console.log("ready");`, the rule reports a diagnostic on the call with
message `Use logger.info instead of console.log.` and a safe fix to `logger.info("ready");`.

## 3. Prefer UAST node patterns for precision

Snippets are convenient, but node patterns express structure precisely and work across languages.
The TypeScript `any` type lowers to `type_reference(name = "any")`:

```bantay
rule no_explicit_any {
  level = "warn",
  description = "Avoid the any type.",
  languages = [typescript],
  pattern type_reference(name = "any") as $node where {
    register_diagnostic(
      span = $node,
      message = "Use unknown or a specific type instead of any."
    )
  }
}
```

Look up kinds and fields in [UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST) and
[Supported languages](https://github.com/karlrobeck/bantay/wiki/Reference-Languages). Omitted node
fields match anything; use `as $x` on a node whose span you want to report.

## 4. Add conditions

Conditions in `where { ... }` are comma-separated and all must hold. Use `$x <: pattern` to test a
bound value, `! condition` to negate, and string/regex patterns to inspect captures:

```bantay
rule narrow_parameter_names {
  level = "info",
  description = "Single-letter parameter names hide intent.",
  languages = [typescript],
  pattern function_definition(parameters = $params) as $fn where {
    $params <: some { parameter(pattern = identifier_pattern(name = r"^[a-z]$")) },
    register_diagnostic(span = $fn, message = "Use a descriptive parameter name.")
  }
}
```

- `$params` is the `parameters` list; `some { ... }` requires at least one element to match.
- Regexes match the entire text; `r"^[a-z]$"` matches a one-letter lowercase name.
- `not` negates patterns; `!` negates conditions (`! $call <: within ...`).

Use `within` and `contains` for relationships:

```bantay
rule no_console_in_main {
  level = "warn",
  description = "Do not log from the entry function.",
  languages = [typescript],
  pattern `console.log($message)` as $call where {
    $call <: within function_definition(name = identifier(name = "main")),
    register_diagnostic(span = $call, message = "Do not log from main().")
  }
}
```

## 5. Write a multi-language rule

Target several languages with UAST node patterns. Bare backtick snippets are rejected in
multi-language rules; use language-tagged snippets for language-specific syntax:

```bantay
rule short_function_names {
  level = "warn",
  description = "Function names need at least two characters.",
  languages = [rust, typescript, javascript],
  pattern function_definition(name = identifier(name = r"^.$")) as $fn where {
    register_diagnostic(span = $fn, message = "Use a descriptive function name.")
  }
}
```

For fixes in a multi-language rule, write one language arm per target language and use
language-tagged snippets for the pattern and any snippet replacement; a metavariable bound to a
snippet/text or `.` (delete) needs no language tag (see
[Rules](https://github.com/karlrobeck/bantay/wiki/Language-Rules#multi-language-code-rules)).

## 6. Add repository conventions

File conventions use `files` for per-file path rules and `layout` for repository-level requirements.
Require `AGENTS.md` at the root:

```bantay
rule required_agents_md {
  level = "error",
  description = "Repositories document agent guidance in AGENTS.md.",
  layout {
    require p"AGENTS.md" message = "Add an AGENTS.md at the repository root."
  }
}
```

Keep `src/` limited to vertical slices, and enforce a filename format where the feature directory
name must equal the filename placeholder:

```bantay
// rules/vertical_slicing_layout.bantay
rule vertical_slicing_layout {
  level = "warn",
  description = "Source files live under src/features/ or src/shared/.",
  files p"src/**" where {
    ! $filename <: or { p"src/features/**", p"src/shared/**" },
    register_diagnostic(path = $filename, message = "Move this file under src/features/ or src/shared/.")
  }
}
```

```bantay
// rules/feature_file_naming.bantay
rule feature_file_naming {
  level = "warn",
  description = "Feature files follow <feature>.<type>.<ext>.",
  files p"src/features/**" where {
    $filename <: not (p"src/features/{feature}/{feature}.{type}.{ext}" where {
      $type <: or { "component", "hook", "util", "test" },
      $ext <: or { "ts", "tsx" }
    }),
    register_diagnostic(path = $filename, message = "Rename to <feature>.<type>.<ext>.")
  }
}
```

- `layout require` checks files or directories; `files` selects files only.
- In `files` rules, conditions describe when the rule **reports**. Use negation to report files
  that fail a convention.
- `{feature}` repeats in the path pattern, so it is a backreference: the folder name and filename
  placeholder must match.
- File and layout rules are diagnostics only in v0.1.0; they do not accept `fix_kind`, `=>`,
  `languages`, `profile`, or `resolve_refs`.

See [File conventions](https://github.com/karlrobeck/bantay/wiki/Language-File-Conventions) and
[Repository convention examples](https://github.com/karlrobeck/bantay/wiki/Examples-Repository-Conventions).

## 7. Lint documents and configuration

Data formats (JSON, YAML, TOML) and markup formats (XML, HTML) are pattern rules in their own
language families. Use selectors to reach nodes and document UAST node patterns for structural
checks. Document rules are diagnostics-only in v0.1.0.

```bantay
// rules/openapi_operation_summary.bantay
rule openapi_operation_summary {
  title = "Require operation summaries",
  description = "Every operation needs a summary.",
  level = "warn",
  profile = openapi,
  languages = [json, yaml],
  pattern jp"$.paths.*[?(@property == 'get' || @property == 'post')]" as $operation where {
    ! $operation <: jp"$.summary",
    register_diagnostic(span = $operation, message = "Add a summary to this operation.")
  }
}
```

```bantay
// rules/html_img_requires_alt.bantay
rule html_img_requires_alt {
  level = "warn",
  description = "Every HTML image must have an alt attribute.",
  languages = [html],
  pattern xp"//img[not(@alt)]" as $image where {
    register_diagnostic(span = $image, message = "Add an alt attribute to every image.")
  }
}
```

- Target selectors at the right family: `jp"..."` for `json`/`yaml`/`toml`, `xp"..."` for
  `xml`/`html`. Do not mix code, data, and markup languages in one rule.
- Selectors are subject-relative. At top level they start from the document subject (each YAML
  document for YAML); in conditions `$x <: jp"..."` starts from `$x`. Select the parent and negate a
  child selector to report missing members: `! $parent <: jp"$.summary"`.
- Use `profile = openapi | json_schema | compose | kubernetes` to gate rules to detected documents.
  Profiles do not bundle schemas or rules.
- Validate with repository-local JSON Schemas (dialects `"2020-12"`, `"draft-07"`, `"draft-04"`):
  use `schema(file = p"...", dialect = "...")` inside a rule, or `[[schemas]]` entries in
  `bantay.toml` for whole-file validation with one diagnostic per violation. Schema files and
  `$ref`s stay inside the repository.
- Set `resolve_refs = true` when selectors should see resolved `$ref` targets. A reference must be a
  mapping whose only entry is `$ref` with a string value; sibling entries leave it unresolved. Raw
  node patterns still see the `$ref` mapping.
- Document rules do not accept `=>`, `fix_kind`, or snippets.

See [Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats),
[Profiles](https://github.com/karlrobeck/bantay/wiki/Language-Profiles), and the
[OpenAPI](https://github.com/karlrobeck/bantay/wiki/Examples-OpenAPI),
[Kubernetes and Compose](https://github.com/karlrobeck/bantay/wiki/Examples-Kubernetes-Compose),
and [Data and markup](https://github.com/karlrobeck/bantay/wiki/Examples-Data-Markup) examples.

## 8. Add dependency boundaries

Use a `dependencies` rule to enforce direct resolved import/export boundaries between code files.
Declare TypeScript/JavaScript aliases explicitly in `bantay.toml` with `[[imports.aliases]]`:

```toml
version = "0.1"

[[imports.aliases]]
prefix = "@/"
target = "src"
```

```bantay
// rules/shared_no_feature_imports.bantay
rule shared_no_feature_imports {
  level = "warn",
  description = "Shared code must not depend on feature code.",
  languages = [typescript, javascript],
  dependencies {
    forbid from p"src/shared/**" to p"src/features/**"
      message = "Shared code must not import feature code.",
    allow from p"src/shared/**" to p"src/features/shared-contract/**",
  }
}
```

- `from` matches the importing file's final repository path; `to` matches the resolved target
  file's final repository path. Patterns accept globs and alternations, not captures.
- Any matching `allow` suppresses an edge regardless of declaration order; otherwise the first
  matching `forbid` supplies the message. A body requires at least one `forbid`.
- `languages` is optional and code-only (defaults to all three code languages, intersected with
  config `languages`). `profile`, `resolve_refs`, `where`, `register_diagnostic`, `=>`, and `fix_kind`
  are invalid on dependency rules; diagnostics are automatic and rules are diagnostics-only.
- TypeScript/JavaScript relative imports resolve by extension/index conventions; aliases use the
  configured `[[imports.aliases]]` prefixes (longest prefix wins). Rust uses file-convention
  `crate::`/`self::`/`super::` resolution without aliases. Dynamic `import()`, CommonJS `require()`,
  query/hash specifiers (diagnosed as unsupported), manifests, re-export facade following, transitive
  analysis, cycles, layers, and external-package bans are documented v0.1.0 gaps.

See [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies) and
[Dependency examples](https://github.com/karlrobeck/bantay/wiki/Examples-Dependencies).

## 9. Write tests for the rule

Add a separate `*.test.bantay` file next to each rule (recommended name `<rule_id>.test.bantay`) and
run the test suite with `bantay test`:

```bantay
// rules/no_console_log.test.bantay
test no_console_log {
  valid "accepts logger call" {
    path = p"src/app.ts",
    source = """logger.info("ready");""",
  },

  invalid "reports console.log" {
    path = p"src/app.ts",
    source = """console.log("ready");""",
    diagnostic(
      message = "Use logger.info instead of console.log.",
      severity = "warn",
      path = p"src/app.ts",
      start_line = 1,
      start_column = 1,
      fix_kind = "safe"
    ),
    output = """logger.info("ready");""",
  },
}
```

- A test file contains one contextual `test <rule_id> { ... }` declaration; `*.test.bantay` files
  are skipped by normal rule discovery and parsed only by `bantay test`.
- `valid` asserts zero diagnostics and no output. `invalid` asserts an ordered `diagnostic(...)` list
  or a count with `diagnostics = N`; omitted diagnostic fields are unconstrained.
- Use `output` (not `fix`) for expected fixed text. Omitting `output` asserts no rewrite is produced;
  multi-file cases use per-file `output` lists.
- Parameterized cases use `@{name}` placeholders in templates and row-wise inline `parameters` or an
  explicit `fixture = p"fixture.json"`. Write `@@{name}` for a literal `@{name}` in parameterized
  templates. Target files for `files`/`layout` use exact `path`/`entries`; `path = null` asserts a
  repository-level layout diagnostic.
- Tests run in a hermetic virtual repository. Supply `schema(...)` files as virtual `support file`
  entries (not target `file` entries); other `$ref` targets may be target or support files, and
  target files are also evaluated. Repository `[[imports.aliases]]` entries load in test mode, while
  `[[schemas]]` whole-file mappings are not executed.
- Test mode ignores repository `include`/`exclude`/Git-ignore selection, config `languages`, config
  level overrides, and `off` gating. For `pattern` and `dependencies` cases, target fixture languages
  are the effective test languages and must satisfy declared `languages` membership and profile
  compatibility/detection; `files` and `layout` cases are language-agnostic. Rule metadata
  `level = "off"` runs as severity `"warn"`.

See [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing) and
[Testing examples](https://github.com/karlrobeck/bantay/wiki/Examples-Testing).

## 10. Checklist before publishing a rule

- Rule ID is snake_case, matches the file name, and is unique in the rulebase.
- Exactly one rule body (`pattern`, `files`, `layout`, or `dependencies`).
- A pattern rule's non-empty effective languages target one family (code, data, or markup);
  `languages` is set when the target is narrower than the configured languages, and bare backtick
  snippets require exactly one effective code language (rules with an empty effective set are
  skipped).
- At least one `register_diagnostic` call exists in pattern and file rules, with `span` for
  code/data/markup rules and `path` for file rules; layout rules have at least one `require`;
  dependency rules have at least one `forbid` clause and automatic diagnostics.
- Fixes appear only in code-family `pattern` rules, use `fix_kind` when the default `unsafe` is not
  intended, and in multi-language rules use language-tagged replacements (or a metavariable bound to
  snippet/text, or `.` delete), never a bare backtick replacement.
- Document rules use selectors (`jp"..."`/`xp"..."`) and/or document UAST node patterns with span
  diagnostics, set `profile` only on data rules, and wire schemas with `schema(...)` or
  `[[schemas]]`.
- File rules use `not`/`!` to express violations; captures are tested with string or regex patterns.
- Path patterns use `/` separators, contain no leading/trailing slash or `.`/`..` segments, and do
  not rely on captures inside `layout require` or dependency `from`/`to` patterns.
- Dependency rules use code-only `languages` (when present), explicit `[[imports.aliases]]` for
  non-relative TypeScript/JavaScript imports, and account for documented resolver gaps; they never
  use `profile`, `resolve_refs`, `where`, `register_diagnostic`, `=>`, or `fix_kind`.
- A `*.test.bantay` suite covers valid and invalid fixtures (including parameterized rows where
  useful) and runs with `bantay test`; examples cover every rule body you add.
- All node kinds and fields exist in [UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST);
  handles for unknown constructs use `unknown(native_kind = ..., text = ...)`.
