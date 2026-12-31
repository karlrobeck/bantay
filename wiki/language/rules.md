# Rules

A `.bantay` file declares one rule: an identifier, metadata, and exactly one body. This page
describes the three rule bodies, the code and document rule families, and the diagnostics and fixes
they produce. The normative grammar is in
[Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax).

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
| `description` | Optional explanation; also used as the default message for layout requirements |
| `level` | Optional `"error"`, `"warn"`, `"info"`, `"hint"`, or `"off"`; defaults to `"warn"` |
| `languages` | `pattern` rules only; defaults to the configured languages (all eight supported languages); effective languages must belong to one family |
| `profile` | Data-family `pattern` rules only; profile ID (`openapi`, `json_schema`, `compose`, `kubernetes`) |
| `resolve_refs` | Data-family `pattern` rules only; boolean, default `false` |
| `tags` | Optional list of strings |
| Body | Exactly one of `pattern`, `files`, or `layout` |

`level` in `bantay.toml` overrides the rule's level; see
[Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase).
`languages`, `profile`, and `resolve_refs` are invalid on `files` and `layout` rules.

## Pattern rules

A `pattern` rule targets one language family: **code** (`rust`, `typescript`, `javascript`),
**data** (`json`, `yaml`, `toml`), or **markup** (`xml`, `html`). It matches the
[UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST) of each target file, reports
findings through `register_diagnostic`, and (for code rules only) can attach rewrites. Mixing
language families in one rule is a validation error.

### Code rules

A code rule matches the Code UAST of each target file. It reports findings through
`register_diagnostic` and can attach rewrites.

- **Languages and snippets.** If `languages` lists one language (or config resolves to one
  language), bare backtick snippets are parsed in that language. When a rule targets several code
  languages, use language-tagged snippets (`typescript"..."`) and/or language-neutral UAST node
  patterns. Bare backtick snippets in a multi-language rule are a validation error. A
  language-tagged snippet matches only files of its tagged language. Snippets are invalid in data
  and markup rules.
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

When a rule targets several languages, pair each language with its own tagged snippets and rewrite,
or use UAST node patterns when no rewrite is needed:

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

UAST node patterns match all listed languages directly. Rewrites in a multi-language rule must be
language-tagged; a rewrite whose tag does not match the current file language does not apply, so
prefer per-language arms for rules with fixes.

### Document rules (data and markup)

Document rules match the Document UAST using selector literals (`jp"..."` for data, `xp"..."` for
markup) and document node patterns. Their top-level pattern is matched against the **document
subject**: each YAML document root value (or the single root value for JSON/TOML) for data rules,
and the `document` node for markup rules. They are diagnostics only in v0.1.0.

- **Selectors.** `jp"..."` traverses the data view (RFC 9535 JSONPath plus bantay key extensions
  `~`, `@property`/`@key`, `@path`); `xp"..."` uses an XPath 1.0 subset over the XML/HTML tree with
  document-root namespace resolution. At top level the selector subject is the document subject;
  inside `$x <: jp"..."` it is `$x`. Each selected result is a backing raw UAST node with a span and
  binds in turn with `as $x`; zero matches means no match. Node patterns on a bound value inspect
  raw fields. See [Patterns](https://github.com/karlrobeck/bantay/wiki/Language-Patterns) and
  [Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats).
- **Diagnostic target.** `register_diagnostic(span = ...)` requires a metavariable bound to a
  document UAST node (selector result, `mapping`, `element`, `scalar`, `~` key node, ...). Data and
  markup rules must not use `path` diagnostics; `files` rules use `path`.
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

## Diagnostics and fixes

A diagnostic contains:

- the rule ID and effective severity,
- the message from `register_diagnostic` or the layout `require` item,
- a target: a source span for code, data, and markup rules, or a repository path for file rules and
  concrete layout requirements.

`register_diagnostic` signatures:

```text
register_diagnostic(span = <node>, message = <string>, severity = <string>?, fix_kind = <string>?)
register_diagnostic(path = <path>, message = <string>, severity = <string>?)
```

- `message` is required in both forms.
- `severity` is optional in both forms and defaults to the rule's effective level.
- `fix_kind` is allowed only on span diagnostics in code-family rules.
- `span` and `path` are mutually exclusive. Code, data, and markup pattern rules use `span`; `files`
  rules use `path`. Layout rules never call `register_diagnostic`; their diagnostics come from
  `require` items.

### Fix safety

- `"safe"`: the rewrite preserves program behavior (for example, replacing a deprecated spelling
  with an equivalent call).
- `"unsafe"`: the rewrite may change behavior; it is the default when `fix_kind` is omitted.

Fixes replace the source span of the matched node with the rendered replacement snippet. They are
applied only to code-family rules; data, markup, file, and layout rules never modify files in
v0.1.0. Formatting of the surrounding file and comments inside the replaced span are not preserved.
Rewrites are single-file; cross-file edits, file creation, and file renames are future work.

## Validation

v0.1.0 rejects invalid rule files before evaluation: unknown metadata keys or language/profile IDs,
missing or multiple rule bodies, `languages`/`profile`/`resolve_refs` on file/layout rules,
`profile`/`resolve_refs` on code/markup rules, mixed language families, pattern and `files` rules
without a diagnostic (and layout rules without `require`), `register_diagnostic`/`schema(...)` in
the wrong positions, bare snippets in multi-language or document rules, language-tagged snippets
outside the effective language set, rewrite replacements outside snippet/metavariable/`.`,
`sequential` outside the top level, selectors/schema predicates in the wrong family, profile/language
incompatibilities, wrong diagnostic arguments, fixes in non-code rules, captures in `layout`
requirements, invalid path patterns/selectors, invalid schema files or references, undeclared XPath
namespace prefixes, invalid regex capture counts, reserved `$bantay_*` names, keyword use as a user
identifier, and unknown UAST node kinds or fields. The complete list is in
[Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax#validation-errors).
