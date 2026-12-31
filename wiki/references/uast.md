# UAST

The **bantay UAST** (unified abstract syntax tree) is the language-neutral representation that
source code and structured documents are lowered to before rules run. It has two node families:

- **Code UAST** for Rust, TypeScript, and JavaScript.
- **Document UAST** for data formats (JSON, YAML, TOML) and markup formats (XML, HTML).

Both families share one node envelope, span model, and fallback mechanism. Rules match one model
regardless of source language, while preserving language-specific detail through `native_kind`,
extension node kinds, and the `unknown` fallback.

This page defines **UAST version 0.2**, shipped with bantay v0.1.0. UAST 0.2 adds the Document UAST
on top of the UAST 0.1 code catalogue. The model draws on cross-language AST designs such as
[JetBrains UAST](https://plugins.jetbrains.com/docs/intellij/uast.html), Semgrep's generic AST, and
tree-sitter-style field names; the catalogue below is bantay's own contract.

## Design goals

1. **One core vocabulary per family.** Code constructs (functions, calls, variables, conditionals,
   imports, types, patterns, attributes) share one set of node kinds across code languages; data
   constructs share `mapping`/`entry`/`sequence`/`scalar` across JSON, YAML, and TOML; markup
   constructs share `element`/`attribute`/`text` across XML and HTML.
2. **Lossless locations.** Every node has a source span precise enough for diagnostics (and for code
   fixes). Document rules are diagnostics-only in v0.1.0.
3. **Honest differences.** Where languages differ, core nodes keep a shared shape and record the
   difference in a documented field (for example `kind`, `style`, `fallthrough`, `implied`,
   `native_kind`); constructs with no shared equivalent use namespaced extension kinds or `unknown`.
4. **Stable, additive schema.** Kinds and fields are a contract; changes follow the versioning
   policy below.
5. **Snippet compatibility.** A code snippet in a `.bantay` rule is parsed in its language and
   lowered with the same rules as source files, so snippets and node patterns match each other.
   Data and markup rules use UAST node patterns and selectors instead of snippets.
6. **Raw and resolved views.** Data documents preserve raw syntax (anchors, aliases, merge keys,
   duplicate keys, `$ref` mappings) in the UAST, while selectors traverse a resolved **data view**
   (anchors/merge keys expanded; TOML normalized; `$ref` resolved only when `resolve_refs = true`).
   Selector results are UAST nodes with spans: raw-backed UAST nodes where present, or synthesized
   TOML normalization nodes that have no direct raw counterpart (see Document UAST).

## Node model

Every node is a JSON-compatible object:

```json
{
  "kind": "call_expression",
  "fields": {
    "callee": { "kind": "identifier", "fields": { "name": "greet" } },
    "arguments": [],
    "type_arguments": []
  },
  "span": {
    "start": { "byte": 0, "line": 1, "column": 1 },
    "end": { "byte": 8, "line": 1, "column": 9 }
  },
  "language": "typescript",
  "native_kind": "call_expression"
}
```

- `kind` (string, required): the node kind from this catalogue or a namespaced extension kind.
- `fields` (object, required): named children. A field value is a node, a list of nodes, a string,
  a number, a boolean, `null`, or a list of primitives. Unnamed punctuation and trivia are not
  exposed.
- `span` (object, required): source location. `start` and `end` each contain `byte` (0-based byte
  offset, end exclusive), `line` (1-based), and `column` (1-based count of Unicode scalar values
  from the start of the line). Test `diagnostic(...)` assertions use the same 1-based start-inclusive,
  end-exclusive line/column coordinates.
- `language` (string, required): one of the supported language IDs (`rust`, `typescript`,
  `javascript`, `json`, `yaml`, `toml`, `xml`, `html`); inherited by every node from the file.
- `native_kind` (string, optional): the source parser's node kind. On the node envelope it is
  implementation-defined metadata and is **not** a matchable field on core nodes; rules should not
  depend on it. The `unknown` node kind additionally exposes `native_kind` and `text` as ordinary
  matchable fields; the matchable `native_kind` field carries the same source parser node kind as
  the envelope metadata. Their values are implementation-defined and unstable.

**Code root node.** Every code file lowers to a single `program` node:

- `program`: `path: string` (repository-relative POSIX path), `language: string` (language ID),
  `body: list<node>`, `comments: list<comment>`.

**Document root node.** Every data or markup file lowers to a single `document` node:

- `document`: `path: string` (repository-relative POSIX path), `language: string` (language ID),
  `body: list<node>`, `comments: list<comment>`. For JSON and TOML, `body` holds one root value node;
  for YAML it holds one root value node per document in source order; for XML and HTML it holds the
  top-level prolog/doctype/comment/element nodes.

**Comments.** For code, comments are collected in `program.comments`, not in `body`, so structural
patterns are not disturbed:

- `comment`: `kind: "line" | "block" | "doc"`, `text: string` (raw source text including
  delimiters).

For data documents, comments are collected in `document.comments` using the same `comment` shape
(`kind` is `line` or `block`; `doc` is not produced). For markup, comments are ordinary nodes in the
tree (`comment` with `kind` and `text`) so XPath can select them; they are also referenced from
`document.comments` in document order.

**Unknown construct.** Any source construct not covered by the catalogue lowers to:

- `unknown`: `native_kind: string` (same value as the envelope `native_kind`), `text: string` (raw
  source text), `children: list<node>`. These three are fields of the `unknown` node (unlike the
  optional envelope `native_kind` metadata), so node patterns can match them:

```json
{
  "kind": "unknown",
  "fields": {
    "native_kind": "macro_definition",
    "text": "macro_rules! m { ... }",
    "children": []
  },
  "span": { "start": { "byte": 0, "line": 1, "column": 1 }, "end": { "byte": 22, "line": 1, "column": 23 } },
  "language": "rust",
  "native_kind": "macro_definition"
}
```

Rules may match `unknown` by its `native_kind` or `text` fields (including with regex), but their
values and the node shape can change between parser updates.

**Field notation.** In this page, `name: type` describes a field. `node` means any node kind,
`list<kind>` a list of that kind, `string`/`number`/`boolean`/`null` primitives, and `X | null` an
optional field that is `null` when absent. Fields that are not listed do not exist; node patterns
may omit fields they do not care about.

## Code UAST catalogue

The code catalogue below covers the `code` language family (`rust`, `typescript`, `javascript`).
Its per-language syntax mapping is documented in the
[syntax to UAST matrix](https://github.com/karlrobeck/bantay/wiki/Reference-Languages#syntax-to-uast-matrix-rust-typescript-javascript).

### Structure

- `program`: see code root node above.
- `block`: `body: list<node>`.
- `comment`: see comments above.
- `unknown`: see unknown construct above.

### Declarations

- `function_definition`: `name: identifier | null`, `parameters: list<parameter>`,
  `body: block | node | null`, `return_type: node | null`, `type_parameters: list<type_parameter>`,
  `attributes: list<attribute>`, `visibility: string | null`, `async: boolean`,
  `generator: boolean`, `style: "function" | "expression" | "method"`.
- `lambda_expression`: `parameters: list<parameter>`, `body: block | node`,
  `async: boolean`, `return_type: node | null`.
- `parameter`: `pattern: node` (a pattern node), `type: node | null`, `default: node | null`,
  `variadic: boolean`, `mutable: boolean`, `receiver: boolean`.
- `class_definition`: `name: identifier | null`, `type_parameters: list<type_parameter>`,
  `extends: node | null`, `implements: list<node>`, `body: list<node>`,
  `attributes: list<attribute>`, `visibility: string | null`.
- `interface_definition`: `name: identifier | null`, `type_parameters: list<type_parameter>`,
  `extends: list<node>`, `body: list<node>`, `attributes: list<attribute>`,
  `visibility: string | null`.
- `struct_definition`: `name: identifier | null`, `type_parameters: list<type_parameter>`,
  `fields: list<field_definition>`, `attributes: list<attribute>`, `visibility: string | null`.
- `enum_definition`: `name: identifier | null`, `type_parameters: list<type_parameter>`,
  `members: list<enum_member>`, `attributes: list<attribute>`, `visibility: string | null`.
- `enum_member`: `name: identifier`, `value: node | null`, `attributes: list<attribute>`.
- `type_alias`: `name: identifier | null`, `type_parameters: list<type_parameter>`,
  `type: node | null`, `attributes: list<attribute>`, `visibility: string | null`.
- `variable_declaration`: `pattern: node` (a pattern node), `type: node | null`,
  `value: node | null`, `kind: "let" | "const" | "var" | "static"`, `mutable: boolean`,
  `attributes: list<attribute>`, `visibility: string | null`.
- `field_definition`: `name: identifier`, `type: node | null`, `value: node | null`,
  `attributes: list<attribute>`, `visibility: string | null`.
- `import_statement`: `source: string`, `specifiers: list<import_specifier>`,
  `type_only: boolean`. `source` is the module specifier for TypeScript/JavaScript or Rust path/tree
  text for `use`.
- `import_specifier`: `name: string`, `alias: string | null`.
- `export_statement`: `declaration: node | null`, `specifiers: list<string>`,
  `source: string | null`, `default: boolean`.
- `module_definition`: `name: identifier`, `body: block | null`, `visibility: string | null`.
- `attribute`: `name: string`, `arguments: string | null`, `syntax: "attribute" | "decorator"`.
  `arguments` is raw text inside the attribute/decorator delimiters.

### Import and export lowering

Dependency resolution is a layer over these existing nodes and adds no new UAST kinds or fields in
v0.1.0. See
[Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies#supported-importexport-forms-and-gaps)
for the complete dependency edge form matrix and gaps.

- TypeScript/JavaScript: static `import` declarations (including side-effect imports, `import type`,
  and static imports with import attributes) lower to `import_statement` with `source` and
  `type_only`; import attributes are not represented and the import remains a dependency edge.
  Static `export ... from`, `export * from`, `export * as ns from`, and `export type ... from` lower
  to `export_statement` with non-null `source`. `export_statement` has no `type_only` field, so
  `export type` cannot be distinguished from a value re-export. Dynamic `import()` and CommonJS
  `require()` remain `call_expression` gaps; `module.exports` and `exports.x` remain `assignment`
  gaps; TypeScript `import x = require("...")` / `export =`, ambient `declare module`, and
  triple-slash `/// <reference path>` are not represented as import/export statement edges.
- Rust: `use` trees lower to one `import_statement`. `source` is the raw path/tree text after `use`
  and before `;` (for example `crate::features::{billing::api, model}`). `specifiers` contains one
  leaf `import_specifier` per imported leaf: `name` is the full leaf path from the crate/current
  scope including the shared prefix, and `alias` is the `as` alias or `null`. For example,
  `use crate::features::{self, billing::api as api_mod, *};` yields leaves `crate::features`,
  `crate::features::billing::api` (alias `api_mod`), and `crate::features::*`. `use crate::x as y;`
  yields leaf `name = "crate::x"`, alias `y`. `pub use` is still an `import_statement`; its
  visibility is not represented (documented gap).

**Contextual field names.** Rust `if_expression.test` and `loop_statement.test` remain valid UAST
field names because field positions accept contextual identifiers; `test` is not an active keyword
and is only a contextual top-level declaration in `*.test.bantay` files.

### Types

- `type_reference`: `name: string` (the type name or path as written, without type arguments),
  `type_arguments: list<node>`.
- `union_type`: `members: list<node>`.
- `intersection_type`: `members: list<node>`.
- `function_type`: `parameters: list<node>`, `return_type: node`.
- `object_type`: `members: list<field_definition>`.
- `literal_type`: `value: string` (raw literal text).
- `tuple_type`: `elements: list<node>`.
- `type_parameter`: `name: identifier`, `bounds: list<node>`, `default: node | null`.

### Statements and expressions

- `expression_statement`: `expression: node`.
- `return_statement`: `value: node | null`.
- `if_expression`: `test: node`, `consequent: node`, `alternate: node | null`. Covers `if`
  statements/expressions, `else if` chains, and TypeScript ternary expressions.
- `match_expression`: `subject: node`, `arms: list<match_arm>`.
- `match_arm`: `pattern: node` (a pattern node; TypeScript literal `case` expressions lower to
  `literal_pattern` and `default` lowers to `wildcard_pattern`), `guard: node | null`,
  `body: node`, `fallthrough: boolean`.
- `loop_statement`: `kind: "for" | "for_in" | "for_of" | "while" | "do_while" | "loop"`,
  `init: node | null`, `test: node | null`, `update: node | null`, `pattern: node | null`,
  `iterable: node | null`, `body: block`.
- `break_statement`: `label: identifier | null`.
- `continue_statement`: `label: identifier | null`.
- `try_statement`: `body: block`, `handler: catch_clause | null`, `finalizer: block | null`.
- `catch_clause`: `parameter: node | null` (a pattern node), `body: block`.
- `throw_statement`: `value: node`.
- `try_expression`: `expression: node`.
- `assignment`: `left: node`, `operator: string`, `right: node`.
- `identifier`: `name: string`.
- `literal`: `kind: "string" | "number" | "boolean" | "null" | "char" | "regex"`,
  `value: string` (raw source text, including quotes for strings/chars and delimiters for regexes).
- `template_string`: `parts: list<node>`; string fragments are `literal` nodes and substitutions
  are expression nodes.
- `array_literal`: `elements: list<node>`.
- `object_literal`: `properties: list<property>`, `type_name: string | null` (Rust struct literal
  path).
- `property`: `key: node`, `value: node`, `shorthand: boolean`, `computed: boolean`.
- `call_expression`: `callee: node`, `arguments: list<node>`, `type_arguments: list<node>`.
- `member_expression`: `object: node`, `property: node`, `optional: boolean`.
- `index_expression`: `object: node`, `index: node`.
- `binary_expression`: `operator: string`, `left: node`, `right: node`.
- `unary_expression`: `operator: string`, `operand: node`, `prefix: boolean`.
- `update_expression`: `operator: "++" | "--"`, `operand: node`, `prefix: boolean`.
- `await_expression`: `expression: node`.
- `yield_expression`: `expression: node | null`.
- `new_expression`: `constructor: node`, `arguments: list<node>`, `type_arguments: list<node>`.
- `type_assertion`: `expression: node`, `type: node`.
- `cast_expression`: `expression: node`, `type: node`.
- `macro_invocation`: `name: string` (macro path), `arguments: string` (raw token text inside the
  delimiters), `delimiter: "()" | "[]" | "{}"`.

### Patterns

Pattern nodes represent bindings, destructuring, parameters, `let` bindings, and match/switch
arms.

- `identifier_pattern`: `name: string`, `mutable: boolean`.
- `wildcard_pattern`: no fields.
- `literal_pattern`: `literal: node`.
- `tuple_pattern`: `elements: list<node>`.
- `array_pattern`: `elements: list<node>`.
- `object_pattern`: `properties: list<property>`, `rest: node | null`.
- `struct_pattern`: `type_name: string`, `fields: list<property>`, `rest: node | null`.
- `rest_pattern`: `pattern: node | null`.
- `or_pattern`: `alternatives: list<node>`.

### Language extension kinds

Extension kinds cover constructs that exist in only one language family. Their names are namespaced
and rules that match them are implicitly language-specific (pair them with `languages` metadata).

- **Rust**
  - `rust_impl_block`: `type: node`, `trait: node | null`, `body: list<node>`,
    `attributes: list<attribute>`.
- **JavaScript / TypeScript (JSX)**
  - `jsx_element`: `tag: string`, `attributes: list<jsx_attribute>`, `children: list<node>`.
  - `jsx_attribute`: `name: string`, `value: node | null`.
  - `jsx_expression`: `expression: node | null`.

## Code normalization rules

The lowering from code languages to UAST applies these shared rules. The complete per-language
matrix and coverage gaps are in
[Supported languages](https://github.com/karlrobeck/bantay/wiki/Reference-Languages).

| Construct | UAST normalization |
| --- | --- |
| Function declarations, function expressions, methods | `function_definition` with `style` `"function"`, `"expression"`, or `"method"` |
| Arrow functions (TS/JS) and closures (Rust) | `lambda_expression` |
| Methods in Rust `impl`/`trait` blocks | `function_definition(style = "method")` inside `rust_impl_block` / `interface_definition` |
| `let` / `const` / `var` / `static` bindings | `variable_declaration` with `kind`, `mutable`, and a pattern/expression/value |
| TypeScript classes | `class_definition` |
| TypeScript interfaces and Rust traits | `interface_definition` |
| Rust structs | `struct_definition` |
| Rust and TypeScript/JavaScript enums | `enum_definition` |
| Type aliases | `type_alias` |
| Imports (`import`, Rust `use`) | `import_statement` |
| Exports (`export`) | `export_statement` |
| Rust visibility (`pub`, `pub(crate)`) | `visibility` field on declarations |
| Rust `impl` blocks | `rust_impl_block` |
| `if` statements/expressions and ternaries | `if_expression` |
| Rust `match` and TS/JS `switch` | `match_expression`; TS fallthrough recorded on `match_arm.fallthrough` |
| Loops (`for`, `for...in`, `for...of`, `while`, `do...while`, Rust `loop`) | `loop_statement` with `kind` |
| Rust `?` operator | `try_expression` |
| TypeScript `try`/`catch`/`finally` | `try_statement` |
| TypeScript `throw` | `throw_statement` |
| Rust `as` cast | `cast_expression` |
| TypeScript `as` assertion | `type_assertion` |
| Rust attributes and TS decorators | `attribute` with `syntax` `"attribute"` or `"decorator"` |
| Rust macros | `macro_invocation`; arguments stay raw text |
| Type annotations | `type` fields holding type nodes; keyword/primitive types are `type_reference` |
| Destructuring and match patterns | pattern node kinds (`identifier_pattern`, `object_pattern`, `array_pattern`, `struct_pattern`, `tuple_pattern`, `rest_pattern`, `or_pattern`, `literal_pattern`, `wildcard_pattern`) |
| Comments | Collected in `program.comments`, not in `body` |
| Unsupported construct | `unknown` with `native_kind`, `text`, and lowered `children` |

Documented language differences stay visible. For example, an `if` in Rust is an expression and a
`return` in Rust is optional for the tail expression, while TypeScript uses statements; the
`if_expression` shape is shared and bodies may still differ in their statement nodes.

## Cross-language example

Rust:

```rust
fn greet(name: &str) -> String {
    format!("hi {name}")
}
```

TypeScript:

```typescript
function greet(name: string): string {
  return `hi ${name}`;
}
```

Both files lower to `function_definition` nodes with the same `name`, `parameters`, and
`return_type` fields. Abbreviated UAST for the Rust file (spans, `native_kind`, and inherited
per-node envelope `language` omitted; root `fields.language` is shown):

```json
{
  "kind": "program",
  "fields": {
    "path": "src/greet.rs",
    "language": "rust",
    "comments": [],
    "body": [
      {
        "kind": "function_definition",
        "fields": {
          "name": { "kind": "identifier", "fields": { "name": "greet" } },
          "parameters": [
            {
              "kind": "parameter",
              "fields": {
                "pattern": { "kind": "identifier_pattern", "fields": { "name": "name", "mutable": false } },
                "type": { "kind": "type_reference", "fields": { "name": "&str", "type_arguments": [] } },
                "default": null,
                "variadic": false,
                "mutable": false,
                "receiver": false
              }
            }
          ],
          "return_type": { "kind": "type_reference", "fields": { "name": "String", "type_arguments": [] } },
          "type_parameters": [],
          "attributes": [],
          "visibility": null,
          "async": false,
          "generator": false,
          "style": "function",
          "body": {
            "kind": "block",
            "fields": {
              "body": [
                {
                  "kind": "expression_statement",
                  "fields": {
                    "expression": {
                      "kind": "macro_invocation",
                      "fields": { "name": "format", "arguments": "\"hi {name}\"", "delimiter": "()" }
                    }
                  }
                }
              ]
            }
          }
        }
      }
    ]
  }
}
```

Abbreviated UAST for the TypeScript file:

```json
{
  "kind": "program",
  "fields": {
    "path": "src/greet.ts",
    "language": "typescript",
    "comments": [],
    "body": [
      {
        "kind": "function_definition",
        "fields": {
          "name": { "kind": "identifier", "fields": { "name": "greet" } },
          "parameters": [
            {
              "kind": "parameter",
              "fields": {
                "pattern": { "kind": "identifier_pattern", "fields": { "name": "name", "mutable": false } },
                "type": { "kind": "type_reference", "fields": { "name": "string", "type_arguments": [] } },
                "default": null,
                "variadic": false,
                "mutable": false,
                "receiver": false
              }
            }
          ],
          "return_type": { "kind": "type_reference", "fields": { "name": "string", "type_arguments": [] } },
          "type_parameters": [],
          "attributes": [],
          "visibility": null,
          "async": false,
          "generator": false,
          "style": "function",
          "body": {
            "kind": "block",
            "fields": {
              "body": [
                {
                  "kind": "return_statement",
                  "fields": {
                    "value": {
                      "kind": "template_string",
                      "fields": {
                        "parts": [
                          { "kind": "literal", "fields": { "kind": "string", "value": "hi " } },
                          { "kind": "identifier", "fields": { "name": "name" } }
                        ]
                      }
                    }
                  }
                }
              ]
            }
          }
        }
      }
    ]
  }
}
```

The `function_definition` fields line up, so a rule such as
`function_definition(name = identifier(name = "greet"))` matches both files. Body details differ:
Rust's tail expression lowers to `expression_statement` with a `macro_invocation`, and TypeScript's
return lowers to `return_statement` with a `template_string`.

## Document UAST catalogue

UAST 0.2 adds two document node families beneath the shared `document` root: **data** (JSON, YAML,
TOML) and **markup** (XML, HTML). Every node uses the same envelope (`kind`, `fields`, `span`,
`language`, optional `native_kind`) and every node has a source span.

### Data nodes

Data nodes represent values; formatting, comments, and syntactic styles are preserved through spans,
`raw` text, and `native_kind`.

- `mapping`: `entries: list<entry>`. Preserves source order and duplicate keys in the raw tree.
- `entry`: `key: node`, `value: node`. Keys are normally `scalar` nodes; YAML complex keys lower
  to `unknown` key nodes. Node patterns that require scalar keys use
  `entry(key = scalar(value = ...))`.
- `sequence`: `items: list<node>`.
- `scalar`: `kind: "string" | "integer" | "float" | "boolean" | "null" | "date" | "time" | "datetime"`,
  `value: string` (decoded value text), `raw: string` (exact source spelling). String `value` is
  unquoted/unescaped; number `value` is the literal text; booleans are `"true"`/`"false"`; `null`
  has `value: "null"`. Dates/times are produced by TOML and YAML timestamp scalars.
- `alias`: `name: string` (YAML alias node such as `*defaults`).
- YAML value nodes (`mapping`, `sequence`, `scalar`) carry optional fields
  `anchor: string | null` and `tag: string | null`.

**Raw tree versus data view.** The UAST is the raw tree: YAML anchors, aliases, and merge keys
(`<<`) stay as written, duplicate keys remain as separate `entry` nodes, TOML tables and dotted keys
keep their written structure, and `$ref` mappings stay as ordinary entries. Selectors (`jp"..."`)
traverse a **data view** built from the raw tree:

- Data-view nodes that correspond to source constructs are backed by raw UAST nodes at their source
  locations. Selector results are UAST nodes with spans: raw-backed selector results are the
  backing raw UAST nodes (with their raw spans and raw fields), and node patterns and conditions
  applied to them inspect raw fields; resolved aliases, merge keys, and `$ref`s bind the target's
  raw backing node, or a synthesized TOML node when the target is synthesized.
- YAML anchors and aliases are expanded, and merge keys (`<<`, or `!!merge`, whose value may be a
  mapping node or a sequence of mapping nodes) merge the referenced mapping entries into the
  receiving mapping. Explicit keys in the receiving mapping override merged keys regardless of
  position; for a sequence of merged mappings, earlier mappings override later ones. A quoted
  `'<<'` is an ordinary string key, not a merge key.
- TOML tables, inline tables, and dotted keys flatten into nested `mapping` nodes; arrays of tables
  become `sequence` nodes of `mapping`; inline tables are `mapping` nodes. Normalization can
  synthesize nodes with no direct raw counterpart: intermediate mappings from dotted keys (for
  example `a` from `a.b = 1`) and the `sequence` wrapper for arrays of tables (`[[items]]`). A
  synthesized node carries a span covering the contributing raw entries/headers, binds as a
  synthesized data-view UAST node when selected, and is matched by node patterns against its
  synthesized fields; each array-of-tables item mapping is backed by its raw table mapping.
  Selecting a raw-backed parent mapping observes the written keys.
- Duplicate keys are preserved as separate entries in the raw tree. JSON and YAML duplicate keys
  report parse diagnostics but the document is still evaluated; member lookup in the data view uses
  last-wins semantics. TOML forbids duplicate keys, so a TOML duplicate is a syntax error and the
  document is skipped.
- `$ref` mappings are resolved only when a rule sets `resolve_refs = true` (see
  [Profiles](https://github.com/karlrobeck/bantay/wiki/Language-Profiles)).
- YAML multi-document files keep one root value node per document in `document.body`; selectors and
  top-level document patterns are evaluated once per document root value.
- Syntax errors produce parse diagnostics at the offending node/span. A malformed JSON, YAML, TOML,
  or XML document is not evaluated by pattern rules; file and layout rules still apply. HTML5 is
  parsed with error recovery: parse errors are reported, but the recovered tree is still evaluated.

Example JSON document:

```json
{"name": "bantay", "tags": ["lint"], "replicas": 2, "enabled": true}
```

Abbreviated UAST (`span`, `native_kind`, and inherited envelope `language` omitted; root
`fields.language` is shown):

```json
{
  "kind": "document",
  "fields": {
    "path": "config/app.json",
    "language": "json",
    "comments": [],
    "body": [
      {
        "kind": "mapping",
        "fields": {
          "entries": [
            {
              "kind": "entry",
              "fields": {
                "key": { "kind": "scalar", "fields": { "kind": "string", "value": "name", "raw": "\"name\"" } },
                "value": { "kind": "scalar", "fields": { "kind": "string", "value": "bantay", "raw": "\"bantay\"" } }
              }
            },
            {
              "kind": "entry",
              "fields": {
                "key": { "kind": "scalar", "fields": { "kind": "string", "value": "tags", "raw": "\"tags\"" } },
                "value": {
                  "kind": "sequence",
                  "fields": {
                    "items": [
                      { "kind": "scalar", "fields": { "kind": "string", "value": "lint", "raw": "\"lint\"" } }
                    ]
                  }
                }
              }
            },
            {
              "kind": "entry",
              "fields": {
                "key": { "kind": "scalar", "fields": { "kind": "string", "value": "replicas", "raw": "\"replicas\"" } },
                "value": { "kind": "scalar", "fields": { "kind": "integer", "value": "2", "raw": "2" } }
              }
            },
            {
              "kind": "entry",
              "fields": {
                "key": { "kind": "scalar", "fields": { "kind": "string", "value": "enabled", "raw": "\"enabled\"" } },
                "value": { "kind": "scalar", "fields": { "kind": "boolean", "value": "true", "raw": "true" } }
              }
            }
          ]
        }
      }
    ]
  }
}
```

Example YAML document with anchors and merge keys:

```yaml
defaults: &defaults
  image: nginx:1.27
service:
  <<: *defaults
```

In the raw UAST, the root mapping has two entries (`defaults` and `service`): `defaults` is a
`mapping` with `anchor = "defaults"`, and `service` has one entry, `<<`, with an
`alias(name = "defaults")` value. In the data view, `$.service.image` is the scalar `nginx:1.27`, and
its selector result is the backing raw scalar node under `defaults`. A node pattern can still inspect
the raw alias:
`mapping(entries = some { entry(key = scalar(value = "<<"), value = alias(name = "defaults")) })`.

TOML tables and dotted keys use the same data nodes in the data view. For example, in

```toml
[package]
name = "bantay"

[dependencies]
serde = { version = "1", features = ["derive"] }
```

`jp"$.package.name"` selects the `"bantay"` scalar and `jp"$.dependencies.serde.features[*]"`
selects the feature strings; in the raw UAST the `package` and `dependencies` tables are `mapping`
nodes with `native_kind` recording the table form.

### Markup nodes

Markup nodes are shared by XML and HTML. Parser semantics differ (XML is strict and
namespace-aware; HTML uses the HTML5 tree construction algorithm with implied elements, void
elements, raw-text elements, and SVG/MathML foreign-content rules), but both lower to the same node
kinds.

- `element`: `name: string` (qualified name: source spelling in XML; parser-normalized lowercase
  qualified name in the HTML namespace), `local_name: string`, `namespace: string | null` (resolved
  namespace URI), `attributes: list<attribute>`, `children: list<node>`, `implied: boolean`,
  `void: boolean`.
  - `implied` is `true` when the HTML parser inserted the element because its start tag was omitted
    (`html`, `head`, `body`, `tbody`, and other optional start tags); elements whose end tag was
    omitted are explicit elements with `implied = false`. Always `false` for XML.
  - `void` is `true` for HTML void elements in the HTML namespace (`area`, `base`, `br`, `col`,
    `embed`, `hr`, `img`, `input`, `link`, `meta`, `source`, `track`, `wbr`); never true for XML
    elements. Foreign-content elements (SVG/MathML) follow HTML5 foreign-content rules.
- `attribute`: `name: string` (source spelling in XML; parser-normalized name in the HTML namespace,
  with canonical case adjustments in foreign content), `local_name: string`,
  `namespace: string | null`, `value: node | null`. `value` is a `text` node or `null` for a
  valueless HTML attribute. Namespace declarations (`xmlns`, `xmlns:prefix`) are ordinary attributes.
  In XML they bind prefixes and namespace resolution is reflected in `element.namespace` /
  `attribute.namespace`; in HTML they never bind namespaces, which come only from HTML5 tree
  construction.
- `text`: `text: string` (decoded text), `raw: string` (source spelling including entities and
  CDATA markers), `kind: "text" | "cdata" | "raw_text"`. `raw_text` is used for HTML `script`/
  `style` content.
- `comment`: `kind: "line" | "block" | "doc"` (markup comments use `kind: "block"`),
  `text: string` including delimiters.
- `processing_instruction`: `target: string`, `data: string | null`.
- `doctype`: `text: string` (raw doctype text).

Example XML:

```xml
<service name="billing">
  <endpoint url="https://example.test/billing"/>
</service>
```

Abbreviated UAST for the root element (`span`, `native_kind`, and inherited envelope `language`
omitted):

```json
{
  "kind": "element",
  "fields": {
    "name": "service",
    "local_name": "service",
    "namespace": null,
    "implied": false,
    "void": false,
    "attributes": [
      {
        "kind": "attribute",
        "fields": { "name": "name", "local_name": "name", "namespace": null, "value": { "kind": "text", "fields": { "kind": "text", "text": "billing", "raw": "billing" } } }
      }
    ],
    "children": [
      {
        "kind": "element",
        "fields": { "name": "endpoint", "local_name": "endpoint", "namespace": null, "implied": false, "void": false, "attributes": [], "children": [] }
      }
    ]
  }
}
```

Example HTML:

```html
<img src="logo.png">
```

The HTML5 parser produces a `document` whose body contains implied `html`, `head`, and `body`
elements (`implied = true`), with the `img` element inside `body` (`void = true`, no children). In
XML, `<img src="logo.png">` without a closing tag is a well-formedness error. This difference is why
HTML and XML have separate parsers even though they share markup nodes and XPath selectors.

### Document normalization rules

| Construct | Document UAST normalization |
| --- | --- |
| JSON object / array / scalar | `mapping` / `sequence` / `scalar` |
| YAML block or flow mapping / sequence | `mapping` / `sequence` (flow/block style recorded in `native_kind`) |
| YAML scalar (plain, quoted, block, tagged) | `scalar` with resolved `kind`; `raw` preserves spelling |
| YAML anchor / alias / merge key | `anchor` field / `alias` node / `<<` entry in raw tree; expanded in data view |
| TOML table / array of tables / inline table / array | `mapping` / `sequence` / `mapping` / `sequence` |
| TOML dotted keys (`a.b = 1`) | Nested `mapping` in the data view; raw tree keeps written keys; intermediate mappings are synthesized data-view nodes |
| TOML date/time values | `scalar(kind = "date" \| "time" \| "datetime")` |
| Duplicate keys | All entries preserved in raw tree; parse diagnostic reported |
| Comments in data files | `comment` nodes in `document.comments` |
| XML element / attribute / text / CDATA / comment / PI / doctype | `element` / `attribute` / `text` / `text(kind = "cdata")` / `comment` / `processing_instruction` / `doctype` |
| XML namespace declarations and prefixes | Resolved into `namespace` and `local_name`; raw qualified names kept in `name` |
| HTML omitted start tags (implied elements) | `element` with `implied = true` |
| HTML omitted end tags | Explicit element with `implied = false` |
| HTML void elements (HTML namespace) | `element` with `void = true`, empty `children` |
| HTML raw-text elements (`script`, `style`) | `text(kind = "raw_text")` child |
| HTML tag/attribute name normalization | HTML-namespace names lowercased in `name`/`local_name`; foreign-content names keep HTML5 canonical case adjustments |
| HTML CDATA sections | Recognized only in SVG/MathML foreign content (`text(kind = "cdata")`); in HTML content treated as a bogus comment/parse error |
| HTML parser recovery errors | Parse diagnostics at offending spans; recovered tree is still evaluated by rules |
| XML well-formedness errors | Parse diagnostics at offending spans; malformed XML is not evaluated by rules |
| Unsupported or unknown construct | `unknown` with `native_kind`, `text`, lowered `children` |

## Using UAST in rules

- Node patterns reference kinds and fields from this page, for example
  `call_expression(callee = member_expression(property = identifier(name = "unwrap")))` for code or
  `mapping(entries = some { entry(key = scalar(value = "summary")) })` for data.
- A node pattern may omit fields it does not constrain; omitted fields match anything.
- Snippets are lowered with the same rules, so they match the UAST nodes produced by source files.
  Snippets exist only for code rules; data and markup rules use selectors and node patterns.
- `unknown` nodes expose `native_kind`, `text`, and `children` as matchable fields for escape-hatch
  rules. Regexes on `text` are the supported way to inspect opaque constructs such as macro
  arguments. The optional envelope `native_kind` on other nodes is informational metadata only.
- Rules that depend on extension kinds are language-specific and should list the matching language
  in `languages` metadata.
- Document rules match their top-level pattern against the document subject, not every node:
  each YAML document root value (or the single root value for JSON/TOML) for data, and the
  `document` node for markup. `$document` is the file's root `document` node.
- Selector literals (`jp"..."`, `xp"..."`) traverse the data view (for data) or the markup tree and
  return UAST nodes with spans: backing raw UAST nodes where present, or synthesized TOML
  normalization nodes (intermediate dotted-key mappings and array-of-tables sequence wrappers).
  Conditions and node patterns on a raw-backed selector value inspect raw fields; on synthesized
  nodes they inspect synthesized fields. `$ref` resolution for `jp"..."` depends on
  `resolve_refs = true`, and schema validation is user-wired through
  `schema(file = p"...", dialect = ...)` (see
  [Profiles](https://github.com/karlrobeck/bantay/wiki/Language-Profiles)).

## Versioning

- UAST version 0.2 is part of the bantay v0.1.0 language contract. UAST 0.2 adds the Document UAST
  (data and markup families) on top of the UAST 0.1 code catalogue; the code node kinds and fields
  are unchanged.
- Node kinds and fields are stable within v0.1.0. Additive fields or kinds are non-breaking and may
  be introduced in a patch release before 1.0; breaking changes to a core node kind or field bump
  the minor version per the project versioning policy.
- `native_kind` values and `unknown` shapes are implementation-defined and may change in patch
  releases without notice.
- Extension kinds are versioned with the core catalogue. Renaming or removing one follows the same
  policy as core kinds.
