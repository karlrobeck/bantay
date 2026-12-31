# Rules

A `.bantay` file declares one rule: an identifier, metadata, and exactly one body. This page
describes the four rule bodies (`pattern`, `files`, `layout`, and `dependencies`), the code and
document rule families, and the diagnostics and fixes they produce. The normative grammar is in
[Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax); dependency resolution details
are in [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies); rule tests
are in [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing).

## Rule anatomy

```bantay
rule no_console_log {
  title = "Disallow console.log",
  description = "Use the project logger instead of console.log.",
  level = "warn",
  languages = [typescript],
  tags = ["style", "logging"],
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

| Part | Rules |
| --- | --- |
| Rule ID | Snake_case identifier; must be unique across the rulebase; the file name should be `<rule_id>.bantay` |
| `title` | Optional human-readable name; defaults to the rule ID |
| `description` | Optional explanation; also used as the default message for layout requirements and dependency `forbid` clauses |
| `level` | Optional `"error"`, `"warn"`, `"info"`, `"hint"`, or `"off"`; defaults to `"warn"` |
| `languages` | `pattern` and `dependencies` rules; pattern defaults to configured languages (all eight), dependencies defaults to all three code languages; pattern effective languages must belong to one family and dependency languages must be code-only |
| `profile` | Data-family `pattern` rules only; profile ID (`openapi`, `json_schema`, `compose`, `kubernetes`) |
| `resolve_refs` | Data-family `pattern` rules only; boolean, default `false` |
| `tags` | Optional list of strings |
| Body | Exactly one of `pattern`, `files`, `layout`, or `dependencies` |

`level` in `bantay.toml` overrides the rule's level; see
[Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase).
`languages`, `profile`, and `resolve_refs` are invalid on `files` and `layout` rules; `profile` and
`resolve_refs` are invalid on `dependencies` rules, which also reject `where`/conditions,
`register_diagnostic`, `=>`, and `fix_kind`.

## Pattern rules

A `pattern` rule's non-empty effective languages come from one language family: **code** (`rust`,
`typescript`, `javascript`), **data** (`json`, `yaml`, `toml`), or **markup** (`xml`, `html`). It
matches the [UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST) of each target file,
reports findings through `register_diagnostic`, and (for code rules only) can attach rewrites.
Mixing language families in a rule's effective languages is a validation error.

### Code rules

A code rule matches the Code UAST of each target file. It reports findings through
`register_diagnostic` and can attach rewrites.

- **Languages and snippets.** When the rule's effective language set is non-empty and has exactly one
  code language, bare backtick snippets are parsed in that language. When the effective language set
  contains several code languages, use language-tagged snippets (`typescript"..."`) and/or
  language-neutral UAST node patterns. Bare backtick snippets in a multi-language rule (more than one
  effective code language) are a validation error. A language-tagged snippet matches only files of
  its tagged language; when the effective language set is non-empty, its language must be in that
  set. Snippets are invalid in data and markup rules. An empty effective language set skips the rule.
- **Matching.** The top-level pattern is tested at every node in the file. Use `contains`, `within`,
  `program(...)`, or node fields to express relationships.
- **Diagnostic target.** `register_diagnostic(span = ...)` requires a metavariable bound to a UAST
  node, typically bound with `as $x` on the node or parent pattern.
- **Severity.** `severity` in `register_diagnostic` overrides the rule's effective level for that
  diagnostic. Allowed values are `"hint"`, `"info"`, `"warn"`, and `"error"`.
- **Fixes.** `fix_kind` (`"safe"` or `"unsafe"`, default `"unsafe"`) labels the rewrite attached to
  the matched span. A rule must contain at least one `register_diagnostic` call.

Minimal diagnostic-only rule:

```bantay
rule no_dbg {
  level = "warn",
  description = "Remove dbg! macros before merging.",
  languages = [rust],
  pattern macro_invocation(name = "dbg") as $call where {
    register_diagnostic(span = $call, message = "Remove dbg! before committing.")
  }
}
```

Rule with a fix:

```bantay
rule prefer_logger {
  level = "warn",
  description = "Replace console.log with the project logger.",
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

### Multi-language code rules

When a rule's effective language set contains several code languages, pair each language with its
own tagged snippets and rewrite, or use UAST node patterns when no rewrite is needed:

```bantay
rule no_console_log {
  level = "warn",
  description = "Use the project logger instead of console methods.",
  languages = [typescript, javascript],
  pattern or {
    typescript"console.log($message)" as $call where {
      register_diagnostic(span = $call, message = "Use logger.info instead of console.log.", fix_kind = "safe"),
      $call => typescript"logger.info($message)"
    },
    javascript"console.log($message)" as $call where {
      register_diagnostic(span = $call, message = "Use logger.info instead of console.log.", fix_kind = "safe"),
      $call => javascript"logger.info($message)"
    }
  }
}
```

UAST node patterns match all effective languages directly. In a rule with more than one effective
code language, a bare backtick snippet replacement is a validation error: use a language-tagged
replacement, a metavariable bound to a snippet/text, or `.` (delete). A language-tagged replacement
whose tag does not match the current file language does not apply, so prefer per-language arms for
rules with fixes.

### Import and dependency analysis

v0.1.0 `pattern` rules are **per-file**. Import nodes expose raw `import_statement.source` text
(`export_statement.source` for TypeScript/JavaScript re-exports), but pattern rules do not resolve
imports to repository files, apply package aliases or Rust module paths, or analyze a cross-file
dependency graph. `multifile` remains reserved for future cross-file pattern matching, and `files`
and `layout` rules inspect paths only.

Use the `dependencies` body for resolved import/export boundaries:

```bantay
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

Dependency rules resolve relative paths, explicit TypeScript/JavaScript aliases from
`[[imports.aliases]]`, and direct Rust module paths by file convention. Remaining v0.1.0 gaps include
transitive/cycle/layer analysis, manifest parsing (`tsconfig.json`/`package.json`/`Cargo.toml`),
external package bans, dynamic `import()`/CommonJS `require()`, re-export facade following, and Rust
aliases. See [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies) for the
resolution algorithms, supported forms, diagnostics, and limits.

### Document rules (data and markup)

Document rules match the Document UAST using selector literals (`jp"..."` for data, `xp"..."` for
markup) and document node patterns. Their top-level pattern is matched against the **document
subject**: each YAML document root value (or the single root value for JSON/TOML) for data rules,
and the `document` node for markup rules. They are diagnostics only in v0.1.0.

- **Selectors.** `jp"..."` traverses the data view (RFC 9535 JSONPath plus the JSONPath Plus subset
  `~`, `@property` with bantay alias `@key`, and `@path`); `xp"..."` uses an XPath 1.0 subset over
  the XML/HTML tree with XML document-root namespace resolution. At top level the selector subject
  is the document subject; inside `$x <: jp"..."` it is `$x`. Each selected result is a UAST node
  with a span (a backing raw UAST node, or a synthesized TOML normalization node; see
  [Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats)) and binds
  in turn with `as $x`; zero matches means no match. Node patterns on a raw-backed bound value
  inspect raw fields; on a synthesized node they inspect synthesized fields. See
  [Patterns](https://github.com/karlrobeck/bantay/wiki/Language-Patterns) and
  [Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats).
- **Diagnostic target.** `register_diagnostic(span = ...)` requires a metavariable bound to a
  document UAST node (selector result, synthesized TOML normalization node, `mapping`, `element`,
  `scalar`, `~` key node, ...). Data and markup rules must not use `path` diagnostics; `files` rules
  use `path`.
- **Profiles.** `profile = openapi | json_schema | compose | kubernetes` restricts the rule to
  documents detected as that profile (per document for YAML multi-document files). Profiles detect
  and gate only; they do not bundle schemas or rules. See
  [Profiles](https://github.com/karlrobeck/bantay/wiki/Language-Profiles).
- **References and schema.** `resolve_refs = true` resolves `$ref` mappings in the data view
  (internal JSON Pointers and repo-relative files; errors for external references, escapes outside
  the repository root, and cycles). `schema(file = p"...", dialect = "...")` is a built-in pattern
  that matches a data node validating against a repository-local JSON Schema file. Both are valid
  only in data-family rules.
- **Predefined metavariables.** `$document` is the file's root `document` node; `$filename` is the
  file path. `$program` is not available in document rules.
- **No fixes.** Data and markup rules are diagnostics only: `=>` and `fix_kind` are validation
  errors. JSON, YAML, TOML, and XML syntax errors report parse diagnostics and skip pattern rules for
  the affected document; HTML5 parse errors report diagnostics but rules still evaluate the recovered
  tree. `files` and `layout` rules still run.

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

```bantay
rule html_img_requires_alt {
  level = "warn",
  description = "Images need alt text.",
  languages = [html],
  pattern xp"//img[not(@alt)]" as $img where {
    register_diagnostic(span = $img, message = "Add an alt attribute to every image.")
  }
}
```

## File rules (`files`)

A file rule evaluates each repository file whose path matches the selector and reports when all
`where` conditions hold. File rules are for repository conventions such as allowed directory
layouts, forbidden paths, and filename formats.

```bantay
rule vertical_slicing_layout {
  level = "warn",
  description = "Source files live under src/features/ or src/shared/.",
  files p"src/**" where {
    ! $filename <: or { p"src/features/**", p"src/shared/**" },
    register_diagnostic(
      path = $filename,
      message = "Move this file under src/features/ or src/shared/."
    )
  }
}
```

- `files` takes a path pattern selector and a required `where { ... }` block.
- Directories are not selected; use `layout` for required directories.
- `register_diagnostic(path = ..., message = ...)` requires a path value (`$filename` or a `p"..."`
  literal) and a message. `span` is invalid on file rules.
- File rules are diagnostics only in v0.1.0: `fix_kind` and `=>` are invalid.
- `languages`, `profile`, and `resolve_refs` metadata are invalid on file rules.

The full path pattern language, capture rules, and required-layout patterns are documented in
[File conventions](https://github.com/karlrobeck/bantay/wiki/Language-File-Conventions).

## Layout rules (`layout`)

A layout rule runs once per repository and checks repository-level requirements. Each `require`
item must match at least one repository file or directory.

```bantay
rule repository_baseline {
  level = "error",
  description = "Repositories provide agent guidance and vertical-slice roots.",
  layout {
    require p"AGENTS.md" message = "Add an AGENTS.md at the repository root.",
    require p"src/features" message = "Add src/features/ for vertical slices.",
    require p"src/shared" message = "Add src/shared/ for shared code."
  }
}
```

- `require` accepts a path pattern with globs and alternations, but not captures.
- When a `require` item has no match, bantay reports a diagnostic at the rule's effective level
  using the item's `message`, or the rule's `description` when `message` is omitted.
- Concrete required paths are targeted as path diagnostics; patterns with wildcards are reported at
  the repository level.
- Layout rules have no `where` block and no fixes. `languages`, `profile`, and `resolve_refs`
  metadata are invalid on layout rules.

## Dependency rules (`dependencies`)

A dependency rule runs over selected code files and checks direct resolved import/export edges
against `forbid` and `allow` clauses:

```bantay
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

- `from p"..."` matches the importing file's final repository-relative path; `to p"..."` matches the
  resolved target file's final repository-relative path. Both accept globs and alternations only;
  captures are validation errors.
- A body requires at least one `forbid` clause. For each edge, any matching `allow` suppresses the
  edge regardless of declaration order; otherwise the first matching `forbid` in declaration order
  supplies the message (falling back to rule `description`, then a synthesized default).
- One diagnostic is reported per violating resolved target edge per rule at the full
  `import_statement`/`export_statement`/Rust `use` node span, with the rule's effective severity.
  Dependency diagnostics are automatic; there is no `where` block or `register_diagnostic` call.
- `dependencies` accepts code-only `languages` (defaults to all three code languages, intersected
  with config `languages`; an empty effective set skips the rule). `profile`, `resolve_refs`,
  `register_diagnostic`, `=>`, and `fix_kind` are validation errors; dependency rules are
  diagnostics-only.
- Engine-scoped resolution diagnostics report unresolved repository-local imports, unmatched
  repository-like prefixes (`@/` or `~/`), escaping/invalid paths, unsupported query/hash
  specifiers, and ambiguous Rust modules once per statement node per run with severity `"error"`;
  they are not suppressed by `allow` or rule `level = "off"`.
- Supported forms include static TypeScript/JavaScript imports/re-exports (including type-only
  edges) and direct Rust `crate::`/`self::`/`super::` `use` paths. Dynamic import/require, CommonJS
  exports, Rust `#[path]`, re-export facades, bare edition paths, manifests, and Rust aliases are
  documented gaps in [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies).

## Diagnostics and fixes

A rule diagnostic contains:

- the rule ID and effective severity,
- the message from `register_diagnostic`, the layout `require` item, or a dependency `forbid`
  clause,
- a target: a source span for code, data, markup, and dependency rules, or a repository path for file
  rules and concrete layout requirements.

Engine diagnostics have no owning rule ID: parse diagnostics, dependency and `$ref` resolution
diagnostics (at import, export, or `$ref` spans), and `[[schemas]]` mapping violations. Their
severity, message, and target follow the engine rules documented on the relevant pages; see
[CLI](https://github.com/karlrobeck/bantay/wiki/Reference-CLI#output) for rendering and ordering.

`register_diagnostic` signatures:

```text
register_diagnostic(span = <node>, message = <string>, severity = <string>?, fix_kind = <string>?)
register_diagnostic(path = <path>, message = <string>, severity = <string>?)
```

- `message` is required in both forms.
- `severity` is optional in both forms and defaults to the rule's effective level.
- `fix_kind` is allowed only on span diagnostics in code-family `pattern` rules.
- `span` and `path` are mutually exclusive. Code, data, and markup `pattern` rules use `span`;
  `files` rules use `path`. Layout rules never call `register_diagnostic`; their diagnostics come
  from `require` items. Dependency rules never call `register_diagnostic`; their diagnostics and
  engine resolution diagnostics are automatic.

### Fix safety

- `"safe"`: the rewrite preserves program behavior (for example, replacing a deprecated spelling
  with an equivalent call).
- `"unsafe"`: the rewrite may change behavior; it is the default when `fix_kind` is omitted.

Fixes replace the source span of the matched node with the rendered replacement snippet. They are
applied only to code-family `pattern` rules; data, markup, file, layout, and dependency rules never
modify files in v0.1.0. Formatting of the surrounding file and comments inside the replaced span are
not preserved. Rewrites are single-file; cross-file edits, file creation, and file renames are
future work.

## Testing rules

Rule tests live in `*.test.bantay` files and run with `bantay test`; they are not `.bantay` rule
files and are skipped by rule discovery. A test file contains one contextual
`test <rule_id> { ... }` declaration and fixtures/assertions for `pattern` (code, data, markup),
`files`, `layout`, and `dependencies` rules. The normative test model, grammar, fixture modes,
parameterized rows, assertions, and CLI contract are in
[Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing); examples are in
[Testing examples](https://github.com/karlrobeck/bantay/wiki/Examples-Testing).

## Validation

v0.1.0 rejects invalid rule files before evaluation: unknown metadata keys or language/profile IDs,
wrong metadata/value types, missing or multiple rule bodies, `languages`/`profile`/`resolve_refs` on
file/layout rules, profile/language incompatibilities, pattern and `files` rules without a
diagnostic (and layout rules without `require`), `register_diagnostic`/`schema(...)` in the wrong
positions, rewrite replacements outside snippet/metavariable-bound-to-snippet-or-text/`.`,
`sequential` outside the top level, wrong diagnostic arguments or types, `fix_kind`/`=>` in
file/layout/dependency rules, captures in `layout` requirements and dependency `from`/`to` patterns,
dependency bodies without `forbid` or with invalid clauses, invalid path patterns/selectors, invalid
schema files or references, invalid regex capture counts, reserved `$bantay_*` names, reserved
keyword use as a rule ID, capture, or user-defined metavariable (predefined `$program` is exempt),
and unknown UAST node kinds or fields. When the effective language set is non-empty, validation
also rejects mixed pattern families, `profile`/`resolve_refs` on code/markup rules, selectors/schema
predicates in the wrong family, family-invalid diagnostic targets (`path` in pattern rules), fixes
in data/markup rules, `$program`/`$document` outside their families, bare snippets unless the rule
is code-family with exactly one effective code language, language-tagged snippets outside the
effective set, and bare backtick snippet replacements in multi-language rules. Dependency rules also
reject non-code `languages`, `profile`, `resolve_refs`, `where`/conditions, `register_diagnostic`,
`=>`, and `fix_kind`. Disabled (`level = "off"`) rules are still validated; rules with an empty
effective language set are skipped after structural and metadata validation. The complete list is in
[Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax#validation-errors); test-file
validation is in
[Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing#validation-errors).
