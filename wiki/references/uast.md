# UAST

The **bantay UAST** (unified abstract syntax tree) is the language-neutral representation that
Rust, TypeScript, and JavaScript source code is lowered to before code rules run. Rules match one
node model regardless of source language, while preserving language-specific detail through
`native_kind`, extension node kinds, and the `unknown` fallback.

This page defines **UAST version 0.1**, shipped with bantay v0.1.0. The model draws on cross-language
AST designs such as [JetBrains UAST](https://plugins.jetbrains.com/docs/intellij/uast.html),
Semgrep's generic AST, and tree-sitter-style field names; the catalogue below is bantay's own
contract.

## Design goals

1. **One core vocabulary.** Common constructs (functions, calls, variables, conditionals, imports,
   types, patterns, attributes) use the same node kinds and field names in every language.
2. **Lossless locations.** Every node has a source span precise enough for diagnostics and fixes.
3. **Honest differences.** Where languages differ, core nodes keep a shared shape and record the
   difference in a documented field (for example `kind`, `style`, `fallthrough`, `native_kind`);
   constructs with no shared equivalent use namespaced extension kinds or `unknown`.
4. **Stable, additive schema.** Kinds and fields are a contract; changes follow the versioning
   policy below.
5. **Snippet compatibility.** A code snippet in a `.bantay` rule is parsed in its language and
   lowered with the same rules as source files, so snippets and node patterns match each other.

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
  from the start of the line).
- `language` (string, required): `rust`, `typescript`, or `javascript`; inherited by every node
  from the file.
- `native_kind` (string, optional): the source parser's node kind. It is implementation-defined,
  informational, and not a matchable field on core nodes. Rules must not depend on its value.

**Root node.** Every file lowers to a single `program` node:

- `program`: `path: string` (repository-relative POSIX path), `language: string` (language ID),
  `body: list<node>`, `comments: list<comment>`.

**Comments.** Comments are collected in `program.comments`, not in `body`, so structural patterns
are not disturbed:

- `comment`: `kind: "line" | "block" | "doc"`, `text: string` (raw source text including
  delimiters).

**Unknown construct.** Any source construct not covered by the catalogue lowers to:

- `unknown`: `native_kind: string`, `text: string` (raw source text), `children: list<node>`.

Rules may match `unknown` by `native_kind` or `text` (including with regex), but its shape can
change between parser updates.

**Field notation.** In this page, `name: type` describes a field. `node` means any node kind,
`list<kind>` a list of that kind, `string`/`number`/`boolean`/`null` primitives, and `X | null` an
optional field that is `null` when absent. Fields that are not listed do not exist; node patterns
may omit fields they do not care about.

## Core node catalogue

### Structure

- `program`: see root node above.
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
  `type_only: boolean`. `source` is the module specifier or Rust path text.
- `import_specifier`: `name: string`, `alias: string | null`.
- `export_statement`: `declaration: node | null`, `specifiers: list<string>`,
  `source: string | null`, `default: boolean`.
- `module_definition`: `name: identifier`, `body: block | null`, `visibility: string | null`.
- `attribute`: `name: string`, `arguments: string | null`, `syntax: "attribute" | "decorator"`.
  `arguments` is raw text inside the attribute/decorator delimiters.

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
- `match_arm`: `pattern: node` (a pattern node), `guard: node | null`, `body: node`,
  `fallthrough: boolean`.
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

## Normalization rules

The lowering from source languages to UAST applies these shared rules. Per-language construct
mappings and coverage gaps are in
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
`return_type` fields. Abbreviated UAST for the Rust file (spans and `native_kind` omitted):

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
                          { "kind": "literal", "fields": { "kind": "string", "value": "\"hi \"" } },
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

## Using UAST in rules

- Node patterns reference kinds and fields from this page, for example
  `call_expression(callee = member_expression(property = identifier(name = "unwrap")))`.
- A node pattern may omit fields it does not constrain; omitted fields match anything.
- Snippets are lowered with the same rules, so they match the UAST nodes produced by source files.
- `unknown` nodes expose `native_kind`, `text`, and `children` for escape-hatch rules. Regexes on
  `text` are the supported way to inspect opaque constructs such as macro arguments.
- Rules that depend on extension kinds are language-specific and should list the matching language
  in `languages` metadata.

## Versioning

- UAST version 0.1 is part of the bantay v0.1.0 language contract.
- Node kinds and fields are stable within v0.1.0. Additive fields or kinds may be introduced in a
  minor release before 1.0; breaking changes to a core node kind or field bump the minor version
  per the project versioning policy.
- `native_kind` values and `unknown` shapes are implementation-defined and may change in patch
  releases without notice.
- Extension kinds are versioned with the core catalogue. Renaming or removing one follows the same
  policy as core kinds.
