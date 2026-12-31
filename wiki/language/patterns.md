# Patterns

Patterns are the core of bantay's `pattern` rules. A pattern describes the structure to match, can
bind captured values to metavariables, can be constrained by `where` conditions, and (for code
rules) can rewrite the matched code. Patterns appear in the `pattern` body of code and document
rules, as the right-hand side of `<:` conditions, as node-pattern field values, and in the `where`
conditions of file rules.

The grammar is defined in [Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax). Rule
fixtures and assertions are defined in
[Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing).

## Code snippets

A **snippet** is source code in a code language (`rust`, `typescript`, `javascript`) that bantay
parses and compares structurally. Formatting and trivia do not matter, and equivalent syntax in the
supported language matches. Snippets are valid only in code-family rules; data and markup rules use
selectors and node patterns instead.

- **Backtick snippets** use `` `...` `` and may span lines. Rules with an empty effective language
  set are skipped. Otherwise they are parsed in the rule's language and allowed only when the
  effective language set contains exactly one code language.
  Inside a snippet, `\``, `\$`, and `\\` escape a backtick, a dollar sign, and a backslash; all other
  backslashes are passed through verbatim.
- **Language-tagged snippets** use a code language identifier immediately followed by a
  double-quoted string, for example `typescript"console.log($message)"`. They may appear in rules
  that target several code languages, and match only files of their tagged language. Escapes are
  `\"`, `\$`, and `\\`; all other backslashes are passed through verbatim. They are single-line.

```bantay
rule no_eval {
  level = "warn",
  description = "Do not call eval.",
  languages = [typescript],
  pattern `eval($code)` as $call where {
    register_diagnostic(span = $call, message = "Avoid eval(); it executes arbitrary code.")
  }
}
```

The same rule written with a language-tagged snippet:

```bantay
rule no_eval_tagged {
  level = "warn",
  description = "Do not call eval.",
  languages = [typescript, javascript],
  pattern or {
    typescript"eval($code)" as $call,
    javascript"eval($code)" as $call
  } where {
    register_diagnostic(span = $call, message = "Avoid eval(); it executes arbitrary code.")
  }
}
```

Snippets are lowered to the same [UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST)
as hand-written node patterns, so snippet and node patterns can be mixed in one rule.

## Metavariables

Metavariables capture parts of the matched structure.

| Form | Meaning |
| --- | --- |
| `$name` | Named capture; identifiers match `[A-Za-z_][A-Za-z0-9_]*` |
| `${name}` | Braced named capture, used for clarity next to adjacent text |
| `$_` | Anonymous capture; matches any value without binding it |
| `$...` | Spread capture; matches zero or more nodes where a list is accepted |
| `$program` | Predefined: the file's root `program` UAST node (code rules only) |
| `$document` | Predefined: the file's root `document` UAST node (data and markup rules only) |
| `$filename` | Predefined: the file's repository-relative POSIX path (a path value) |

- Metavariables are scoped to the whole rule. Once bound, a metavariable keeps its value; reusing
  a metavariable in a pattern requires the same structure (or text for string/path captures).
- `bubble { ... }` starts a fresh metavariable scope. `bubble($x, $y) { ... }` lets the listed
  metavariables keep their outer values inside the bubble.
- Metavariable names beginning with `$bantay_` are reserved.
- Path pattern captures (for example `{feature}` in `p"src/features/{feature}/..."`) bind
  metavariables of the same name (`$feature`) for use in `where` conditions.

A metavariable used more than once matches only identical structure:

```bantay
rule self_comparison {
  level = "warn",
  description = "A value compared with itself is always equal.",
  languages = [typescript, javascript],
  pattern binary_expression(left = $x, operator = $op, right = $x) as $expr where {
    $op <: or { "==", "===", "!=", "!==" },
    register_diagnostic(span = $expr, message = "This comparison compares a value with itself.")
  }
}
```

## UAST node patterns

Node patterns match UAST nodes by kind and named fields:

```text
kind(field = pattern, other_field = pattern)
```

- Omitting a field matches any value for it; `kind()` matches any node of that kind.
- Node kinds and fields are defined in
  [UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST). Code rules use the code
  catalogue; data and markup rules use the Document UAST (`mapping`, `entry`, `sequence`, `scalar`,
  `alias`, `element`, `attribute`, `text`, `comment`, ...).
- Field values can be any pattern: literals, metavariables, nested node patterns, snippets, regexes,
  path patterns, selectors, schema predicates, or combinators.
- `program(...)` matches the code root node; `$program` is the same node as a metavariable.
  `document(...)` matches the document root node; `$document` is the same node as a metavariable.
- Document rules match their top-level pattern against the document subject (each document root
  value for data, the `document` node for markup), not against every node. Use `contains`,
  `within`, selectors, or node fields to reach nested nodes.
- Per-file `pattern` rules expose raw `import_statement.source` text (`export_statement.source` for
  TypeScript/JavaScript re-exports); they do not resolve imports to repository files. Use the
  `dependencies` rule body for resolved import/export boundaries and alias-aware checks; see
  [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies).

```bantay
rule no_unwrap {
  level = "warn",
  description = "Avoid unwrap(); handle the error explicitly.",
  languages = [rust],
  pattern call_expression(
    callee = member_expression(property = identifier(name = "unwrap"))
  ) as $call where {
    register_diagnostic(span = $call, message = "Handle the error instead of calling unwrap().")
  }
}
```

Node patterns work identically across every language that produces the matching UAST kind:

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

Document UAST node patterns express structural checks over data and markup nodes:

```bantay
rule data_object_requires_name {
  level = "warn",
  description = "Data objects must declare a name field.",
  languages = [json],
  pattern mapping(entries = $entries) as $object where {
    ! $entries <: some { entry(key = scalar(value = "name")) },
    register_diagnostic(span = $object, message = "Add a name field.")
  }
}
```

```bantay
rule html_button_requires_type {
  level = "warn",
  description = "Buttons need an explicit type.",
  languages = [html],
  pattern xp"//button" as $button where {
    ! $button <: element(attributes = some { attribute(name = "type") }),
    register_diagnostic(span = $button, message = "Add a type attribute to every button.")
  }
}
```

## Selectors (`jp"..."`, `xp"..."`)

Document-family rules select nodes with selector literals. Both are primary patterns: they can be
the top-level pattern, a node field value, or the right-hand side of `<:`.

| Selector | Family | Dialect |
| --- | --- | --- |
| `jp"..."` | data (`json`, `yaml`, `toml`) | RFC 9535 JSONPath plus the JSONPath Plus subset `~`, `@property` (bantay alias `@key`), and `@path` |
| `xp"..."` | markup (`xml`, `html`) | XPath 1.0 subset with XML document-root namespace resolution |

- **Subject.** At top level the selector subject is the document subject: each YAML document root
  value (or the single root value for JSON/TOML) for data, and the `document` node for markup.
  Inside `$x <: jp"..."` or `$x <: xp"..."` the subject is `$x`; JSONPath `$` and the XPath context
  node refer to that subject.
- **Matches.** A selector matches each selected UAST node in document order; `as $x` binds each
  selected node in turn. A selector that selects nothing does not match. To report a missing member,
  bind the parent and negate a relative selector: `! $parent <: jp"$.summary"`.
- **Spans.** Selector results are UAST nodes with spans, so
  `register_diagnostic(span = $node, ...)` works: backed raw UAST nodes where present, or
  synthesized TOML normalization nodes (intermediate dotted-key mappings and array-of-tables
  sequence wrappers) with spans covering the contributing raw source. JSONPath `~` returns key nodes
  (scalar key nodes, or `unknown` for complex YAML keys) whose span covers the key; XPath attribute
  results are `attribute` nodes with spans. Node patterns and conditions on a raw-backed
  selector-bound value inspect its raw fields (aliases, `<<`, duplicate entries, and `$ref`
  mappings remain visible; a resolved alias/merge/`$ref` value binds the target's raw backing node,
  or a synthesized TOML node when the target is synthesized); on a synthesized node they inspect
  synthesized data-view fields.
- **Escapes.** Selector literals are single-line and recognize only `\"`; use single-quoted strings
  inside selector bodies (`jp"$.paths.*[?(@property == 'get')]"`).
- **JSONPath extensions.** Support is limited to the JSONPath Plus subset `~`, `@property`, and
  `@path`, plus the bantay alias `@key` for `@property` (`@key` is not a JSONPath Plus variable).
  `~` at the end of a query returns key nodes instead of values (scalar key nodes, or `unknown` for
  complex YAML keys). Inside filters, `@property` (or `@key`) is the current member name or array
  index, and `@path` is the normalized path of the current node. Standard RFC 9535 filters, slices,
  unions, and functions (`length`, `count`, `match`, `search`, `value`) are supported. Out of scope
  for v0.1.0: all other JSONPath Plus extensions, including `^`, `@parent`, `@parentProperty`,
  `@root`, type selectors, backtick escaping, and custom functions/sandboxes.
- **Data view.** Selectors traverse the resolved data view: YAML anchors/aliases/merge keys are
  expanded and TOML tables/dotted keys are normalized. With `resolve_refs = true`, `$ref` mappings
  are resolved in the data view (internal JSON Pointer and repo-relative files; see
  [Profiles](https://github.com/karlrobeck/bantay/wiki/Language-Profiles)).
- **XPath subset.** Supports child, descendant, descendant-or-self, parent, ancestor,
  ancestor-or-self, self, attribute, following-sibling, and preceding-sibling axes; node tests
  (`*`, element names, `@name`, `@*`, `text()`, `comment()`, `processing-instruction()`, `node()`);
  predicates; boolean/relational operators; and the functions listed in
  [Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats). In XML,
  namespace prefixes resolve from the document root's in-scope declarations as a bantay extension
  (undeclared prefixes are errors; use `local-name()` or `namespace-uri()` for locally declared
  prefixes). HTML has no namespace declarations even in SVG/MathML foreign content, so `xmlns*`
  attributes are ordinary attributes and namespace prefixes are errors; HTML uses the HTML5
  recovered tree (implied `html`/`head`/`body` elements included, namespaces and name case assigned
  by HTML5 tree construction, foreign content handled per HTML5).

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
rule lowercase_path_keys {
  level = "warn",
  description = "OpenAPI path keys use lowercase segments.",
  profile = openapi,
  languages = [json, yaml],
  pattern jp"$.paths.*~" as $key where {
    $key <: scalar(value = $name),
    $name <: not r"^/[a-z0-9/{}._-]*$",
    register_diagnostic(span = $key, message = "Use a lowercase path key.")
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

The full selector dialects, YAML multi-document behavior, and parser differences are in
[Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats).

## Schema validation

`schema(file = p"...", dialect = "...")` is a built-in pattern for data-family rules. It is valid
only in pattern positions (not as a bare condition). It matches a data node when the node's
data-view value validates against the repository-local JSON Schema file. `file` is required and
repository-relative; `dialect` is optional (`"2020-12"`, `"draft-07"`, or `"draft-04"`) and
defaults to the schema's `$schema` dialect, else `"2020-12"`. Schema `$ref`s resolve relative to the
schema file within the repository root; remote schema references are invalid. The predicate reports
nothing by itself: negate it in a condition and register a diagnostic.

```bantay
rule openapi_matches_schema {
  level = "error",
  description = "Validate OpenAPI documents against the vendored schema.",
  profile = openapi,
  languages = [json, yaml],
  resolve_refs = true,
  pattern jp"$" as $doc where {
    ! $doc <: schema(file = p"schemas/openapi-3.1.schema.json"),
    register_diagnostic(span = $doc, message = "Document does not match the OpenAPI 3.1 schema.")
  }
}
```

To validate whole files automatically and report one diagnostic per schema violation, configure
`[[schemas]]` entries in `bantay.toml`; see
[Profiles](https://github.com/karlrobeck/bantay/wiki/Language-Profiles) and
[Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase).

## Combinators and modifiers

| Pattern | Meaning |
| --- | --- |
| `and { p1, p2, ... }` | Matches when every pattern matches the same value |
| `or { p1, p2, ... }` | Matches when any pattern matches |
| `not p` | Matches when `p` does **not** match |
| `maybe p` | Tries `p`; always matches, binding metavariables if `p` matched |
| `any { p }` | List pattern: matches zero or more elements matching `p` |
| `some { p }` | List pattern: requires at least one element matching `p` |
| `every { p }` | List pattern: requires every element to match `p` |
| `contains p` | Matches a node with a descendant matching `p` |
| `within p` | Matches a node whose ancestor matches `p` |
| `after p` | Matches a node that occurs after a node matching `p` in source order |
| `before p` | Matches a node that occurs before a node matching `p` in source order |
| `if (condition) p1 else p2` | Matches `p1` when the condition holds, otherwise `p2` |
| `bubble { p }` | Evaluates `p` in a fresh metavariable scope |
| `bubble($x, ...) { p }` | Fresh scope with `$x, ...` inherited from the outer scope |
| `sequential { p1, p2, ... }` | Top-level only: applies patterns to the file in order |
| `range(start_line = ..., end_line = ..., start_column = ..., end_column = ...)` | Matches nodes intersecting a 1-based line/column range |
| `limit N` | Caps matches of the preceding pattern to the first `N` matches per file |
| `p as $x` | Binds the value matched by `p` to `$x` |
| `p where { conditions }` | Restricts `p` to matches satisfying the conditions |

Examples:

```text
or { `console.log($_)`, `console.warn($_)` }
```

```bantay
rule no_any_parameters {
  level = "warn",
  description = "Avoid parameters typed as any.",
  languages = [typescript],
  pattern function_definition(parameters = $params) as $fn where {
    $params <: some { parameter(type = type_reference(name = "any")) },
    register_diagnostic(span = $fn, message = "Avoid parameters typed as any.")
  }
}
```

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

`sequential` applies its steps in order and is only valid as the top-level pattern. Use `bubble`
inside `contains` when the same inner pattern should match repeatedly without retaining bindings
from earlier matches:

```text
contains bubble {
  `console.log($message)` as $call where {
    register_diagnostic(span = $call, message = "Remove debug logging."),
    $call => .
  }
}
```

## Conditions in `where`

A `where { ... }` block contains comma-separated conditions; all must hold for the enclosing pattern
to match. Conditions are evaluated in order.

| Condition | Meaning |
| --- | --- |
| `$x <: p` | Matches the value bound to `$x` against pattern `p` |
| `! condition` | Negates a condition |
| `and { c1, c2 }` | True when every condition holds |
| `or { c1, c2 }` | True when any condition holds |
| `if (c1) { c2 } else { c3 }` | Runs `c2` when `c1` holds, otherwise `c3` |
| `$x = value` | Assigns a value to a metavariable |
| `$x += value` | Appends to a list or concatenates a string bound to `$x` |
| `$x => replacement` | Rewrites the value(s) bound to `$x`; `replacement` must be a snippet, a metavariable bound to a snippet/text, or `.` (delete) |
| `register_diagnostic(...)` | Reports a diagnostic when evaluation reaches this condition |

String patterns compare the full text of the value. Regex patterns must match the full text.
Path patterns in conditions are described in
[File conventions](https://github.com/karlrobeck/bantay/wiki/Language-File-Conventions).

```bantay
rule no_loose_equality {
  level = "warn",
  description = "Prefer strict equality.",
  languages = [typescript, javascript],
  pattern binary_expression(operator = $op, left = $lhs, right = $rhs) as $expr where {
    $op <: or { "==", "!=" },
    ! $lhs <: literal(kind = "null"),
    ! $rhs <: literal(kind = "null"),
    register_diagnostic(span = $expr, message = "Use === or !== instead of == or !=.")
  }
}
```

`literal(kind = "null")` matches a null literal node; the `null` keyword is the null value used in
values and assignments, not a node pattern.

## Rewrites and fixes

- `pattern => replacement` rewrites each matched source span using `replacement`. The replacement
  must be a snippet (a backtick or language-tagged snippet), a metavariable bound to a snippet or
  text, or `.` (delete); no other pattern forms are valid replacement syntax.
- `pattern => .` deletes the matched span.
- Rewrites are usable anywhere a pattern or condition is valid inside code-family rules. In a
  `where` block the left side must be a metavariable: `$call => `logger.info($message)``.
- Fixes apply only to code-family `pattern` rules. `fix_kind = "safe"` marks a semantic-preserving
  fix; `fix_kind = "unsafe"` (the default) marks a fix that may change behavior. `fix_kind` is passed
  to `register_diagnostic`. Data, markup, file, layout, and dependency rules are diagnostics-only:
  `=>` and `fix_kind` are validation errors there.
- In a rule with more than one effective code language, a bare backtick snippet replacement is a
  validation error: use a language-tagged replacement scoped to the matching language arm, a
  metavariable bound to a snippet/text, or `.` (delete). A rewrite whose language tag does not match
  the current file does not apply.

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

Fixes replace source spans; they do not reformat the surrounding file and do not preserve comments
inside the replaced span. Cross-file edits, creating files, and renaming files are outside v0.1.0.

## Regex patterns

A regex literal is written `r"..."` and uses Rust regular-expression syntax. The regex body is
passed to the engine verbatim; `\"` is the only escape recognized by the lexer and denotes a literal
quote character. Regexes match against the **entire** text of the value; include `.*` (or anchor
appropriately) when matching part of a value.

Optional capture names after the literal bind captured groups to metavariables:

```bantay
rule hard_coded_url {
  level = "warn",
  description = "Route URL literals through the API client.",
  languages = [typescript],
  pattern literal(kind = "string", value = $value) as $node where {
    $value <: r"^\"https?://(.*)\"$"($url),
    register_diagnostic(span = $node, message = "Avoid hard-coded URLs; use the API client.")
  }
}
```

`$url` is bound to the text matched by the first capture group. Captures are positional.

## Path patterns in conditions

Path patterns match normalized repository paths and bind captures:

```text
$filename <: p"src/features/{feature}/{feature}.{type}.{ext}",
$type <: or { "component", "hook", "util", "test" }
```

A complete naming-convention rule that reports files which do **not** match the pattern is shown in
[File conventions](https://github.com/karlrobeck/bantay/wiki/Language-File-Conventions).

See [File conventions](https://github.com/karlrobeck/bantay/wiki/Language-File-Conventions) for the
path pattern language, capture rules, and file-rule semantics.

## Values and lists

- Strings are double-quoted literals with escapes (`\"`, `\\`, `\n`, `\r`, `\t`, `\0`, `\u{HEX}`).
- Numbers are integers (`10`) or decimals (`1.5`); a leading `-` makes a negative number.
- Booleans are `true` and `false`; the null value is `null`.
- Value lists are written `[...]` and contain values or metavariables. Pattern lists (in pattern
  positions) may contain any pattern, including regexes, snippets, selectors, node patterns, and
  combinators. List indexing uses `$list[0]`; negative indices count from the end. `$list += value`
  appends to a list.
- Lists are matched with the list quantifiers `any { ... }`, `some { ... }`, and `every { ... }`.
