# Supported languages

bantay v0.1.0 supports Rust, TypeScript, and JavaScript. Each source file is parsed in its language
and lowered to the shared [UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST) before
code rules run. File and layout rules are language-agnostic and match paths instead.

## Language identifiers and file extensions

| Language ID | File extensions | Notes |
| --- | --- | --- |
| `rust` | `.rs` | Includes macros, attributes, `impl` blocks, and traits |
| `typescript` | `.ts`, `.mts`, `.cts`, `.tsx` | `.tsx` uses JSX extension kinds |
| `javascript` | `.js`, `.mjs`, `.cjs`, `.jsx` | `.jsx` uses JSX extension kinds |

- Language IDs are used in rule `languages` metadata (`languages = [rust, typescript, javascript]`),
  in language-tagged snippets (`typescript"..."`), and in `bantay.toml` configuration.
- There are no separate `tsx` or `jsx` language identifiers; JSX syntax appears as `jsx_*` extension
  nodes in the `typescript` and `javascript` languages.
- File extension detection is case-sensitive: `.tsx` is TypeScript with JSX, `.ts` is TypeScript
  without JSX.
- The configured `languages` list (default: all three) determines which files are parsed for code
  rules. A rule's `languages` metadata intersects with the configured list; file/layout rules are
  not affected.

## Lowering pipeline

1. **Parse** the file in its language (or parse a snippet using the rule's language or language
   tag).
2. **Normalize** the language-specific tree into core UAST nodes using the mappings below.
3. **Preserve** language-only constructs as namespaced extension kinds or `unknown` nodes.
4. **Record** `native_kind`, the file's `language`, and source spans on every node; collect comments
   in `program.comments`.

Equivalent snippets produce the same core node kinds as source code, so a node pattern matches both
a hand-written rule's snippet and real files in every listed language.

## Rust mapping

| Rust construct | UAST |
| --- | --- |
| `fn` item (free function) | `function_definition(style = "function")` |
| `fn` in `impl` or `trait` block | `function_definition(style = "method")` |
| Closure `\|args\| expr` | `lambda_expression` |
| `struct` item | `struct_definition` with `field_definition` fields |
| `enum` item | `enum_definition` with `enum_member` members |
| `trait` item | `interface_definition` |
| `impl Type { ... }`, `impl Trait for Type { ... }` | `rust_impl_block` (`type`, optional `trait`, `body`) |
| `type Alias = ...` | `type_alias` |
| `mod foo { ... }` | `module_definition` (`body` is `null` for external modules) |
| `use` declaration | `import_statement` (`source` is the path text; items are `import_specifier` nodes) |
| `let`, `const`, `static` | `variable_declaration` with `kind` `"let"`, `"const"`, or `"static"`; `mutable` is true for `mut` bindings |
| `if`, `if let`, `else if` | `if_expression` up to the condition; `if let` pattern bindings are not modeled in the condition (coverage gap) |
| `match` | `match_expression` with `match_arm` nodes (`pattern`, `guard`, `body`, `fallthrough: false`) |
| `loop`, `while`, `for` | `loop_statement` with `kind` `"loop"`, `"while"`, or `"for"` |
| `return`, `break`, `continue` | `return_statement`, `break_statement`, `continue_statement` |
| `?` operator | `try_expression` |
| Function/method calls | `call_expression`; method calls use a `member_expression` callee |
| Field access, indexing | `member_expression`, `index_expression` |
| `a as T` | `cast_expression` |
| Macro invocation `name!(...)`, `name![...]`, `name!{...}` | `macro_invocation` with raw `arguments` text and `delimiter` |
| Struct literal `Type { field: value }` | `object_literal` with `type_name` and `property` nodes |
| Binary/unary/assignment operators | `binary_expression`, `unary_expression`, `assignment` |
| Literals | `literal` (`kind` string/number/boolean/char) |
| Outer/inner attributes `#[...]`, `#![...]` | `attribute` with `syntax = "attribute"` |
| Tuple type, `impl Trait`, `dyn Trait`, references | `tuple_type` for tuples; other forms are `type_reference` approximations |
| Patterns (`_`, literals, tuples, structs, slices, `..`, or-patterns `A \| B`) | Pattern node kinds (`wildcard_pattern`, `literal_pattern`, `tuple_pattern`, `struct_pattern`, `array_pattern`, `rest_pattern`, `or_pattern`) |
| Comments (`//`, `///`, `//!`, `/* */`, `/** */`) | `comment` in `program.comments` (`doc` for doc comments) |

## TypeScript and JavaScript mapping

| TypeScript / JavaScript construct | UAST |
| --- | --- |
| Function declaration | `function_definition(style = "function")` |
| Function expression | `function_definition(style = "expression")` |
| Method / getter / setter / constructor | `function_definition(style = "method")` |
| Arrow function | `lambda_expression` |
| Class declaration/expression | `class_definition` |
| Interface declaration | `interface_definition` |
| Type alias | `type_alias` |
| Enum declaration (TypeScript) | `enum_definition` with `enum_member` members |
| Namespace declaration (TypeScript) | `module_definition` |
| `import` declaration | `import_statement` (`type_only` for `import type`; `import_specifier` for named/default/namespace bindings) |
| `export` declaration, default export, re-export | `export_statement` (`declaration`, `specifiers`, `source`, `default`) |
| `let`, `const`, `var` | `variable_declaration` with matching `kind`; `mutable` is true for `let`/`var` |
| `if`, `else if`, ternary `?:` | `if_expression` |
| `switch` | `match_expression`; non-terminal cases set `match_arm.fallthrough = true` |
| `for`, `for...in`, `for...of`, `while`, `do...while` | `loop_statement` with `kind` `"for"`, `"for_in"`, `"for_of"`, `"while"`, `"do_while"` |
| `try`/`catch`/`finally` | `try_statement` with `catch_clause` and/or `finalizer` block |
| `throw` | `throw_statement` |
| `return`, `break`, `continue` | `return_statement`, `break_statement`, `continue_statement` |
| Function/method calls | `call_expression`; method calls use a `member_expression` callee |
| Optional chaining `a?.b` | `member_expression` with `optional = true` |
| `new C(args)` | `new_expression` |
| `await`, `yield` | `await_expression`, `yield_expression` |
| `a as T` | `type_assertion` |
| `++`, `--` | `update_expression` |
| Binary/unary/assignment operators | `binary_expression`, `unary_expression`, `assignment` |
| Template literal | `template_string` with literal and expression `parts` |
| Regular expression literal | `literal(kind = "regex")` |
| Array/object literals | `array_literal`, `object_literal` with `property` nodes (`shorthand`, `computed`) |
| Destructuring in bindings/parameters | `object_pattern`, `array_pattern`, `rest_pattern`, `identifier_pattern` |
| Type annotations: primitives, `any`, `unknown`, `void`, `never`, named types | `type_reference` (with `type_arguments` for generics) |
| Union/intersection types | `union_type`, `intersection_type` |
| Function types, object type literals, literal types, tuple types | `function_type`, `object_type`, `literal_type`, `tuple_type` |
| Type parameters and constraints | `type_parameter` (`bounds`, `default`) |
| Decorators | `attribute` with `syntax = "decorator"` |
| JSX elements, fragments, attributes, expressions | `jsx_element`, `jsx_attribute`, `jsx_expression` |
| Comments (`//`, `/* */`, `/** */`) | `comment` in `program.comments` (`doc` for JSDoc-style comments) |

## Normalization notes

- **Functions.** Rust closures and TypeScript/JavaScript arrow functions both lower to
  `lambda_expression`; free functions, function expressions, and methods become
  `function_definition` with the `style` field.
- **Visibility and exports.** Rust `pub`/`pub(crate)`/`pub(super)` becomes `visibility` on the
  declaration. TypeScript/JavaScript `export` wraps the declaration in `export_statement`.
- **Conditionals and matching.** `if` statements/expressions and ternaries all lower to
  `if_expression`; Rust `match` and TS/JS `switch` both lower to `match_expression`. Switch
  fallthrough is explicit on `match_arm.fallthrough`; Rust arms always have `fallthrough = false`.
- **Loops.** All loop forms use `loop_statement` with a `kind` discriminator and nullable slots
  (`init`, `test`, `update`, `pattern`, `iterable`) as appropriate for the form.
- **Types.** Keyword and primitive type names lower to `type_reference(name = "...")`, so a rule
  such as `type_reference(name = "any")` matches TypeScript `any` without a language-specific node
  kind.
- **Patterns.** Bindings, destructuring, and match arms use the pattern node catalogue. `_` in Rust
  is a `wildcard_pattern`; in TypeScript/JavaScript `_` is an ordinary identifier pattern.
- **Opaque constructs.** Macro invocations keep arguments as raw text (`macro_invocation.arguments`);
  rules inspect them with regexes on that field. Constructs without a core mapping become
  `unknown` with `native_kind`, `text`, and lowered `children`.

## Coverage gaps in v0.1.0

These constructs are not fully represented; rules that depend on them should use `unknown` nodes or
avoid relying on their structure.

**Rust**

- Macro expansion is not performed; macro arguments are opaque text.
- Lifetimes, `where` clauses, const generics, and higher-ranked bounds are not represented.
- `unsafe`, `const`, and `extern` function qualifiers, `unsafe` blocks, and `async` blocks are not
  modeled as separate fields or nodes.
- `impl Trait` and `dyn Trait` type positions are approximated as `type_reference`.
- `if let` / `while let` pattern bindings are not represented in the condition.
- Re-export visibility (`pub use`) and crate-level inner attributes may lower to `unknown` or lose
  their placement.
- `ref` bindings in patterns are not modeled; `mutable` is preserved on identifier patterns.

**TypeScript / JavaScript**

- Type-level features beyond the catalogue (conditional types, mapped types, indexed access types,
  `satisfies`, type predicates, non-null assertions, `abstract` members, overload signatures) lower
  to `unknown` or the nearest core node.
- Optional parameters and optional properties are not represented as a dedicated field (a `?`
  marker on a parameter is not preserved in `parameter`).
- CommonJS `require()` calls remain `call_expression` (not `import_statement`), and
  `module.exports` / `exports.x` assignments remain `assignment` (not `export_statement`).
- JSX is represented only with the `jsx_*` extension kinds; JSX spread attributes and fragments may
  lower to `unknown`.
- Decorator evaluation order and metadata are not modeled beyond `attribute`.
- `with` statements, labeled statements beyond loop labels, and `debugger` statements are not
  modeled.

## Cross-language rule tips

- Prefer UAST node patterns when one rule should match several languages; for example
  `function_definition(name = identifier(name = r"^_.*"))` works for Rust, TypeScript, and JavaScript.
- Use language-tagged snippets (`rust"..."`, `typescript"..."`, `javascript"..."`) to express
  language idioms. Bare backtick snippets are valid only when the rule's effective language set has
  exactly one language.
- Rules that match extension kinds (`rust_impl_block`, `jsx_element`) should list the matching
  language in `languages` metadata.
- Validate cross-language assumptions against the normalization notes and coverage gaps above;
  bodies and type syntax often differ even when the top-level node kinds match.
