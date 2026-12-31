# Supported languages

bantay v0.1.0 supports eight language IDs across three families. Code rules parse source languages and
lower them to the shared [UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST);
document rules operate on the document UAST and selectors described in
[Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats).

## Languages and extensions

| Language ID | Family | File extensions | Mapping |
| --- | --- | --- | --- |
| `rust` | code | `.rs` | This page |
| `typescript` | code | `.ts`, `.mts`, `.cts`, `.tsx` | This page |
| `javascript` | code | `.js`, `.mjs`, `.cjs`, `.jsx` | This page |
| `json` | data | `.json` | [Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats) |
| `yaml` | data | `.yaml`, `.yml` | [Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats) |
| `toml` | data | `.toml` | [Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats) |
| `xml` | markup | `.xml`, `.svg`, `.xhtml`, `.xsd`, `.xsl`, `.xslt` | [Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats) |
| `html` | markup | `.html`, `.htm` | [Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats) |

> **Family rule.** A pattern rule's non-empty effective languages come from exactly one family:
> code, data, or markup. Mixing families in a rule's effective languages is a validation error.
> Snippets are code-family only; data and markup rules use selectors (`jp"..."`, `xp"..."`) and
> document UAST node patterns.

Code language selection:

- Language IDs are used in rule `languages` metadata (`languages = [rust, typescript, javascript]`),
  in language-tagged snippets (`typescript"..."`), and in `bantay.toml`.
- There are no separate `tsx` or `jsx` language identifiers; JSX appears as `jsx_*` extension nodes in
  `typescript` and `javascript`.
- File extension detection is case-sensitive: `.tsx` is TypeScript with JSX, `.ts` is TypeScript
  without JSX.
- The configured `languages` list (default: all eight languages) determines which files are parsed
  for pattern rules and which importer files dependency rules analyze. A rule's `languages` metadata
  intersects with the configured list. `files` and `layout` rules are not affected by `languages`.
- In `*.test.bantay` fixtures, each target file's language is inferred from its logical path
  extension using the table above (case-sensitive); inline `source` cases may use explicit
  `language`. See [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing).
- Code rules and document rules are anchored differently: a code rule's top-level pattern is tested at
  every UAST node of the file, while a document rule's top-level pattern is matched against each
  document subject (see [Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax)).

## Syntax to UAST matrix (Rust, TypeScript, JavaScript)

Each row maps the source syntax used to introduce a construct to the UAST kind and fields defined in
[UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST). JavaScript uses the TypeScript
syntax minus type-only syntax; cells calling out differences are explicit.

### Declarations

| Construct / keywords | Rust | TypeScript | JavaScript | UAST | Notes |
| --- | --- | --- | --- | --- | --- |
| `fn` / `function` declaration | `fn name(params) -> T { ... }` | `function name(params): T { ... }` | Same, no types | `function_definition` | `style = "function"`, `name`, `parameters`, `body`, `return_type`, `type_parameters`, `attributes`, `visibility`, `async`, `generator` |
| Function expression | — (closures only) | `const f = function (...) { ... }` | Same | `function_definition` | `style = "expression"` |
| Methods, `get`/`set`, `constructor` | `fn name(&self, ...)` in impl/trait | `name(...) { ... }` in class/object; `get x()`, `set x(v)`, `constructor(...)` | Same | `function_definition` | `style = "method"`; getter/setter/constructor names are recorded in `name` |
| Closure / arrow function | `\|x\| expr`, `move \|x\| { ... }`, `async \|x\| ...` | `(x) => expr`, `async x => { ... }` | Same | `lambda_expression` | `parameters`, `body`, `async`, `return_type`; Rust `move` is not represented |
| Parameter / receiver | `x: T`, `mut x: T`, `&self`, `self: Box<Self>`, C-variadic `...` in variadic `extern` declarations, or in non-naked definitions only for `extern "C"`/`extern "C-unwind"` | `x: T`, `x?: T`, `x = v`, `...rest` | `x`, `x = v`, `...rest` | `parameter` | `pattern`, `type`, `default`, `variadic`, `mutable`, `receiver`; extern-block variadic declarations allow the ABI strings `aapcs`, `C`, `cdecl`, `efiapi`, `system`, `sysv64`, `win64`, and their `-unwind` variants; Rust C-variadic parameters are modeled by `parameter.variadic` |
| `class` | — | `class Name extends Base implements I { ... }` | Same | `class_definition` | `name`, `extends`, `implements`, `type_parameters`, `body`, `attributes`, `visibility` |
| `interface` / `trait` | `trait Name: Super { ... }` | `interface Name extends A, B { ... }` | — | `interface_definition` | Rust supertraits and TS `extends` both populate the `extends` list |
| `struct` | `struct Name<T> { field: T }` | — (object type literal → `object_type`) | — | `struct_definition` | `fields` is a list of `field_definition` |
| `enum` | `enum Name { A, B(T) }` | `enum Name { A, B = 1 }` | — | `enum_definition` | `members` is a list of `enum_member`; Rust variant payloads are a coverage gap |
| Enum member | `A`, `B(T)`, `B { x: T }` | `A`, `B = 1` | — | `enum_member` | `name`, `value`, `attributes` |
| `type` alias | `type Name = T;` | `type Name = T;` | — | `type_alias` | `name`, `type_parameters`, `type`, `attributes`, `visibility` |
| `mod` / `namespace` | `mod name { ... }` | `namespace Name { ... }` | — | `module_definition` | `name`, `body` (`null` for external Rust modules), `visibility` |
| `let` / `const` / `var` / `static` | `let x: T = v;`, `let mut x`, `const X`, `static Y` | `let x: T = v;`, `const X = v;`, `var y = v;`, `using x = v;`, `await using x = v;` | Same as TS without types | `variable_declaration` | `pattern`, `type`, `value`, `kind` (`let`/`const`/`var`/`static`), `mutable`, `attributes`, `visibility`; TS/JS `using`/`await using` declarations are a coverage gap (`unknown`) |
| Struct/class field | `field: T` | `field: T = v`, `private readonly field: T` | `field = v` | `field_definition` | `name`, `type`, `value`, `attributes`, `visibility`; TS `readonly`/`static`/`abstract` are dropped |
| `use` / `import` | `use path::{a, b as c, *};` | `import x from "m"`, `import { a as b } from "m"`, `import * as ns from "m"`, `import type { T } from "m"` | Same, no `import type` | `import_statement` | `source` string, `specifiers` list of `import_specifier`, `type_only`; static imports are dependency edges; `require()` and dynamic `import()` stay `call_expression` gaps |
| Import specifier | `a`, `b as c`, `*`, `self` | default/named/namespace binding | Same | `import_specifier` | `name`, `alias` (`null` when unaliased); Rust grouped `use` lowering is defined in [UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST) |
| `export` / visibility | `pub`, `pub(crate)`, `pub(super)` on items | `export ...`, `export default ...`, `export { a } from "m"` | Same | `export_statement` or `visibility` field | TS/JS exports use `export_statement` (`declaration`, `specifiers`, `source`, `default`), with `source` non-null for re-exports; `export type` has no `type_only` field; Rust visibility populates `visibility` (`"pub"`, `"pub(crate)"`, `"pub(super)"`); `pub use` visibility is a gap |
| `#[...]` / `@decorator` | Outer `#[...]` and inner `#![...]` attributes | `@Component(...)` decorators | Same | `attribute` | `name`, `arguments` (raw text), `syntax` (`"attribute"` or `"decorator"`) |
| `impl` block | `impl<T> Trait for Type { ... }` | — | — | `rust_impl_block` (extension) | `type`, `trait` (`null` for inherent impls), `body`, `attributes`; Rust-only kind |

### Types

| Construct / keywords | Rust | TypeScript | JavaScript | UAST | Notes |
| --- | --- | --- | --- | --- | --- |
| Primitive / keyword type | `i32`, `bool`, `&str` | `string`, `number`, `boolean`, `any`, `unknown`, `void`, `never`, `object`, `bigint`, `symbol`, `null`, `undefined`, `this` (type position) | — | `type_reference` | `name` is the type text as written; keyword types use the same kind; type-level `this` is an approximation |
| Named / generic type | `Vec<T>`, `std::option::Option<T>` | `Array<T>`, `Record<K, V>`, `Foo.Bar<T>` | — | `type_reference` | `name` holds the name/path, `type_arguments` the generic arguments |
| Reference / array / slice type | `&T`, `&mut T`, `[T; N]`, `&[T]` | `T[]`, `readonly T[]` | — | `type_reference` | Approximated with raw type text; reference/array structure is a coverage gap |
| Union type | — (enums are separate) | `A \| B` | — | `union_type` | `members` list |
| Intersection type | — (use trait bounds) | `A & B` | — | `intersection_type` | `members` list |
| Function type / fn pointer | `fn(T) -> U` | `(a: T) => U` | — | `function_type` | `parameters`, `return_type` |
| Object type literal | — | `{ a: string; b: number }` | — | `object_type` | `members` is a list of `field_definition` |
| Literal type | — | `"a"`, `1`, `true` in type position | — | `literal_type` | `value` raw literal text |
| Tuple type | `(A, B)` | `[A, B]` | — | `tuple_type` | `elements` list |
| Type parameter | `<T: Bound = Default>` | `<T extends Bound = Default>` | — | `type_parameter` | `name`, `bounds`, `default` |
| `as` assertion / cast | `expr as T` | `expr as T`; `expr as const` | — | `cast_expression` (Rust), `type_assertion` (TS) | `expression`, `type`; `as const` is a gap |
| Type-only operators (Rust) | `impl Trait`, `dyn Trait` | — | — | `type_reference` (approximation) | Raw type text is approximated; structure is a coverage gap |
| Type-only operators (TypeScript) | — | `keyof T`, `typeof x` (type position), `infer T`, `T[K]`, conditional/mapped types | — | `unknown` (coverage gap) | See [Coverage gaps](#coverage-gaps) |

### Statements and expressions

| Construct / keywords | Rust | TypeScript | JavaScript | UAST | Notes |
| --- | --- | --- | --- | --- | --- |
| File / program root | Source file | Source file / module | Source file / module | `program` | `path`, `language`, `body`, `comments` |
| Block | `{ ... }` | `{ ... }` | Same | `block` | `body` list |
| Expression statement | `expr;` or tail expression | `expr;` | Same | `expression_statement` | `expression` |
| `return` | `return expr;` (tail expression is an expression statement) | `return expr;` | Same | `return_statement` | `value` (`null` for bare `return`) |
| `if` / `else` / ternary | `if cond { ... } else if ... else { ... }` | `if (cond) { ... } else { ... }`, `c ? a : b` | Same | `if_expression` | `test`, `consequent`, `alternate`; ternary branches are expressions |
| `match` / `switch` | `match subject { pat if guard => body, ... }` | `switch (subject) { case X: ...; default: ... }` | Same | `match_expression` | `subject`, `arms` list of `match_arm` |
| Match / switch arm | `pattern if guard => body` | `case expr: body` / `default: body` | Same | `match_arm` | `pattern`, `guard`, `body`, `fallthrough`; TS literal `case` lowers to `literal_pattern`, `default` to `wildcard_pattern`; non-literal case expressions are a gap |
| Loops | `loop { }`, `while cond { }`, `for p in iter { }` | `for (init; test; update)`, `for (x of it)`, `for (k in obj)`, `while`, `do ... while`, `for await (... of ...)` | Same | `loop_statement` | `kind` = `loop`/`while`/`for`/`for_of`/`for_in`/`do_while`; `init`, `test`, `update`, `pattern`, `iterable`, `body`; TS/JS `for await...of` has no async marker and is a coverage gap |
| `break` / `continue` | `break 'label`, `continue 'label` | `break label;`, `continue label;` | Same | `break_statement`, `continue_statement` | `label` is an `identifier` or `null` |
| `try` / `catch` / `finally` | — (`?` is `try_expression`) | `try { } catch (e) { } finally { }` | Same | `try_statement`, `catch_clause` | `body`, `handler` (`parameter`, `body`), `finalizer` |
| `throw` | — (`panic!` stays a macro invocation) | `throw expr;` | Same | `throw_statement` | `value` |
| `?` operator | `expr?` | — | — | `try_expression` | `expression` |
| Assignment | `x = y`, `x += y` | `x = y`, `x += y`, `x ??= y` | Same | `assignment` | `left`, `operator`, `right` |
| Identifier | `name`, `self` | `name`, `this`, `super` | Same | `identifier` | `name` string; Rust path-root `super::` is not an identifier (see keyword matrix) |
| Literal | `"s"`, `'c'`, `1`, `1.5`, `true`, `b"..."` | `"s"`, `1`, `1.5`, `true`, `null`, `/re/` | Same | `literal` | `kind` = `string`/`number`/`boolean`/`null`/`char`/`regex`; `value` raw source text |
| Template string | — (`format!` is a macro invocation) | `` `text ${expr}` `` | Same | `template_string` | `parts` list of literal fragments and expressions |
| Array literal | `[a, b]`; `vec![...]` stays a macro | `[a, b]` | Same | `array_literal` | `elements` list |
| Object / struct literal | `Type { field: value }` | `{ key: value, key, [computed]: v, ...spread }` | Same | `object_literal` | `properties` list of `property`, optional `type_name` (Rust) |
| Property | `field: value` | `key: value`, shorthand `key`, computed `[expr]` | Same | `property` | `key`, `value`, `shorthand`, `computed`; spread properties are a gap |
| Call | `f(args)`, `x.f(args)` | `f(args)`, `x.f(args)`, `f<T>(args)`, `f?.(args)` | Same | `call_expression` | `callee`, `arguments`, `type_arguments`; method calls use a `member_expression` callee; TS/JS optional call `f?.(args)` has no optional field and is a coverage gap (`unknown`) |
| Member access | `x.f` | `x.f`, `x?.f` | Same | `member_expression` | `object`, `property`, `optional` |
| Index | `x[i]` | `x[i]` | Same | `index_expression` | `object`, `index`; optional `x?.[i]` is a gap |
| Binary operators | `a + b`, `a == b`, `a && b` | `a + b`, `a == b`, `a && b`, `a in b`, `a instanceof B` | Same | `binary_expression` | `operator`, `left`, `right`; Rust `as` casts lower to `cast_expression` |
| Unary operators | `!x`, `-x`, `*p`, `&x`, `&mut x` | `!x`, `-x`, `typeof x`, `delete o.x`, `void x` | Same | `unary_expression` | `operator`, `operand`, `prefix` |
| Update operators | — | `x++`, `++x`, `x--`, `--x` | Same | `update_expression` | `operator` (`++`/`--`), `operand`, `prefix` |
| `new` | — | `new C(args)` | Same | `new_expression` | `constructor`, `arguments`, `type_arguments` |
| `await` / `yield` | `expr.await` | `await expr`, `yield expr`, `yield* expr` | Same | `await_expression`, `yield_expression` | `expression`; TS/JS `yield*` delegation has no field and is a coverage gap (`unknown`) |
| Macro invocation | `name!(...)`, `name![...]`, `name!{...}` | — | — | `macro_invocation` | `name`, `arguments` (raw text), `delimiter` (`()`/`[]`/`{}`) |
| JSX | — | `<Tag attr={v}>...</Tag>`, `<>...</>` | `.jsx` files | `jsx_element`, `jsx_attribute`, `jsx_expression` (extensions) | `tag`, `attributes`, `children`; fragments/spreads may lower to `unknown` |
| Comment | `//`, `///`, `//!`, `/* */`, `/** */` | `//`, `/* */`, `/** */` | Same | `comment` | `kind` = `line`/`block`/`doc`, `text`; collected in `program.comments` |
| Unsupported syntax | Anything not listed | Anything not listed | Anything not listed | `unknown` | `native_kind`, `text`, lowered `children`; shape is implementation-defined |

### Patterns

| Construct / keywords | Rust | TypeScript / JavaScript | UAST | Notes |
| --- | --- | --- | --- | --- |
| Binding identifier | `x`, `mut x`, `ref x` | `x` | `identifier_pattern` | `name`, `mutable`; Rust `ref` is a gap |
| Wildcard | `_` | `_` is an ordinary identifier | `wildcard_pattern` | No fields |
| Literal pattern | `1`, `"a"`, `true` | Literal `case` expressions in `match_arm` | `literal_pattern` | `literal`; TS `default:` arms use `wildcard_pattern` |
| Tuple pattern | `(a, b)` | — | `tuple_pattern` | `elements` |
| Array / slice pattern | `[a, b, ..rest]` | `[a, b, ...rest]` | `array_pattern` | `elements` |
| Object pattern | — (struct pattern) | `{ a, b: c, ...rest }` | `object_pattern` | `properties`, `rest` |
| Struct pattern | `Type { field, .. }` | — | `struct_pattern` | `type_name`, `fields`, `rest` |
| Rest pattern | `..`, `..rest` | `...rest` | `rest_pattern` | `pattern` (`null` for bare `..`) |
| Or pattern | `A \| B` | — | `or_pattern` | `alternatives` |
| Type annotation | `x: T`, `let x: T` | `x: T`, `let x: T` | `parameter.type`, `variable_declaration.type` | Not a pattern node; stored on the owning declaration/parameter |

## Keyword and operator coverage matrix

This matrix classifies every Rust and TypeScript/JavaScript keyword or operator that affects the
lowering. `Modeled` means the syntax lands in a documented UAST field or node. `Dropped` means the
construct is recognized but has no UAST representation (the surrounding node keeps `native_kind`).
`Gap` means the construct lowers to `unknown` or is only approximated. Coverage gaps are intentional
v0.1.0 limits; see [Coverage gaps](#coverage-gaps).

### Rust

| Keyword / syntax | Form | UAST result | Status |
| --- | --- | --- | --- |
| `as` | `expr as T` | `cast_expression` | Modeled |
| `async` | `async fn`, `async \|x\|` | `function_definition.async` / `lambda_expression.async` | Modeled |
| `await` | `expr.await` | `await_expression` | Modeled |
| `break` / `continue` | `break 'label`, `continue 'label` | `break_statement` / `continue_statement` | Modeled |
| `const` | `const X: T = v;`, `const fn`, const generic | `variable_declaration(kind = "const")`; `const fn`/const generics dropped | Modeled / Dropped |
| `crate` | `crate::path`, `pub(crate)` | `visibility = "pub(crate)"`; path text in `type_reference.name` / `import_statement.source` | Modeled / Approximated |
| `dyn` | `dyn Trait` | `type_reference` approximation | Gap |
| `else` | `else { }`, `else if` | `if_expression.alternate` | Modeled |
| `enum` | `enum E { ... }` | `enum_definition`, `enum_member` | Modeled |
| `extern` | `extern "C" fn`, `extern crate` | Dropped | Gap |
| `false` / `true` | boolean literals | `literal(kind = "boolean")` | Modeled |
| `fn` | `fn name(...)` | `function_definition` | Modeled |
| `for` | `for p in iter`, `impl Trait for Type` | `loop_statement(kind = "for")`, `rust_impl_block.trait` | Modeled (HRTB `for<'a>` dropped) |
| `if` | `if cond { }`, `if let pat = v { }` | `if_expression`; `if let` pattern binding is a gap | Modeled / Gap |
| `impl` | `impl Type { }`, `impl Trait for Type`, `impl Trait` type | `rust_impl_block`; `impl Trait` type approximated | Modeled / Gap |
| `in` | `for p in iter` | `loop_statement.iterable` | Modeled |
| `let` | `let x = v;`, `let-else` | `variable_declaration(kind = "let")`; `let-else` `else` block is a gap | Modeled / Gap |
| `loop` | `loop { }` | `loop_statement(kind = "loop")` | Modeled |
| `match` | `match subject { ... }` | `match_expression`, `match_arm` | Modeled |
| `mod` | `mod name { }` | `module_definition` | Modeled |
| `move` | `move \|x\| ...` | Dropped | Dropped |
| `mut` | `mut x`, `&mut T`, `mut self` | `mutable` on `variable_declaration`/`identifier_pattern`/`parameter`; `&mut` type parity approximated | Modeled / Gap |
| `pub` | `pub`, `pub(crate)`, `pub(super)`, `pub use` | `visibility` on declarations; `pub use` re-export visibility dropped | Modeled / Gap |
| `ref` | `ref x` pattern binding | Dropped | Gap |
| `return` | `return expr;` | `return_statement` | Modeled |
| `self` / `Self` | `self`, `&self`, `Self` | `parameter.receiver`, `identifier(name = "self")`, `type_reference(name = "Self")` | Modeled / Approximated |
| `static` | `static X: T = v;`, `'static` | `variable_declaration(kind = "static")`; lifetime `'static` dropped | Modeled / Dropped |
| `struct` | `struct S { ... }` | `struct_definition`, `field_definition` | Modeled |
| `super` | `super::path` | Dropped in expressions; path text in types/imports | Gap |
| `trait` | `trait T: Super { ... }` | `interface_definition` | Modeled |
| `type` | `type A = T;`, associated types | `type_alias`; associated types approximated | Modeled / Gap |
| `unsafe` | `unsafe fn`, `unsafe { }`, `unsafe trait`/`impl` | Dropped | Gap |
| `union` (weak) | `union U { ... }` | `unknown` | Gap |
| `raw` (weak) | `&raw const x`, `&raw mut x` | `unary_expression(operator = "&raw const" \| "&raw mut")` | Modeled |
| `safe` (weak) | `unsafe extern "C" { safe fn ...; }`, `unsafe extern "C" { safe static X: T; }` (`safe static` requires an immutable static) | Dropped | Gap |
| `use` | `use path::{a, b as c, *};` | `import_statement`, `import_specifier` | Modeled |
| `where` | `where T: Bound` | Dropped | Gap |
| `while` | `while cond { }`, `while let` | `loop_statement(kind = "while")`; `while let` pattern binding is a gap | Modeled / Gap |
| `macro_rules!` | macro definition | `unknown` (only `macro_invocation` is modeled) | Gap |
| `?` | `expr?` | `try_expression` | Modeled |
| `!` | macro invocation `name!` | `macro_invocation` | Modeled |
| `#[...]` / `#![...]` | attributes | `attribute` | Modeled |
| `=>` | match arm separator | inside `match_expression` / `match_arm` (no separate node); `macro_rules!` arms are unmodeled (`unknown`) | Modeled |
| `..` / `..=` | ranges, rest patterns | `rest_pattern` in patterns; range expressions are a gap | Modeled / Gap |
| `&` / `&mut` / `*` | borrow / deref | `unary_expression(operator = "&" \| "&mut" \| "*")` | Modeled |
| `\|` | closure parameter list, or-patterns | `lambda_expression.parameters`, `or_pattern` | Modeled |

### TypeScript and JavaScript

| Keyword / syntax | TypeScript | JavaScript | UAST result | Status |
| --- | --- | --- | --- | --- |
| `abstract` | `abstract class`, `abstract method` | — | Dropped | Gap |
| `any` | `any` type | — | `type_reference(name = "any")` | Modeled |
| `as` | `expr as T`, `expr as const` | — | `type_assertion`; `as const` dropped | Modeled / Gap |
| `asserts` / `is` | type predicates | — | `unknown` | Gap |
| `async` / `await` | `async function`, `async () =>`, `await expr` | Same | `.async` fields, `await_expression` | Modeled |
| `boolean`/`number`/`string`/`object`/`unknown`/`never`/`void`/`bigint`/`symbol` | keyword types | — | `type_reference` | Modeled |
| `null`/`undefined`/`this` (type position) | keyword/this types | — | `type_reference` | Modeled (`this` type is an approximation) |
| `break` / `continue` | `break label;`, `continue label;` | Same | `break_statement` / `continue_statement` | Modeled |
| `case` / `default` | `switch` cases, default | Same | `match_expression`, `match_arm` | Modeled (non-literal case expression is a gap) |
| `catch` / `finally` / `try` / `throw` | `try`/`catch`/`finally`, `throw` | Same | `try_statement`, `catch_clause`, `throw_statement` | Modeled |
| `class` | `class C extends B implements I { }` | Same | `class_definition` | Modeled |
| `const` / `let` / `var` | bindings | Same | `variable_declaration(kind = ...)` | Modeled |
| `constructor` | class constructor | Same | `function_definition(style = "method", name = "constructor")` | Modeled |
| `debugger` | `debugger;` | Same | Dropped | Gap |
| `declare` | ambient declarations | — | Dropped | Gap |
| `delete` | `delete o.x` | Same | `unary_expression(operator = "delete")` | Modeled |
| `do` / `while` / `for` / `of` / `in` | loops | Same | `loop_statement(kind = "do_while" \| "while" \| "for" \| "for_of" \| "for_in")` | Modeled |
| `enum` | `enum E { A, B = 1 }` | — | `enum_definition`, `enum_member` | Modeled (`const enum` flag dropped) |
| `export` | `export ...`, `export default`, `export { } from` | Same | `export_statement` | Modeled (`export type` has no `type_only` field) |
| `extends` / `implements` | class/interface heritage | Same | `class_definition.extends`/`.implements`, `interface_definition.extends` | Modeled |
| `false` / `true` / `null` | literals | Same | `literal(kind = "boolean" \| "null")` | Modeled |
| `function` | `function f() {}` | Same | `function_definition` | Modeled |
| `get` / `set` | accessors | Same | `function_definition(style = "method")` with `name` | Modeled |
| `if` / `else` / `?:` | conditionals and ternary | Same | `if_expression` | Modeled |
| `import` | `import ... from`, `import type`, dynamic `import()` | Same (no `import type`) | `import_statement`; dynamic `import()` stays `call_expression` | Modeled / Gap |
| `in` / `instanceof` | binary operators | Same | `binary_expression(operator = "in" \| "instanceof")` | Modeled |
| `interface` | `interface I { }` | — | `interface_definition` | Modeled |
| `keyof` / `typeof` (type position) / `infer` | type operators | — | `unknown` | Gap |
| `namespace` | `namespace N { }` | — | `module_definition` | Modeled |
| `new` | `new C(args)` | Same | `new_expression` | Modeled |
| `override` / `readonly` / `static` | member/type modifiers | `static` fields | Dropped | Gap |
| `private` / `protected` / `public` | member visibility | — | `visibility` on `field_definition`/`function_definition` | Modeled (`#private` fields are a gap) |
| `return` | `return expr;` | Same | `return_statement` | Modeled |
| `satisfies` | `expr satisfies T` | — | `unknown` | Gap |
| `super` / `this` | `super()`, `this.x` | Same | `identifier(name = "super" \| "this")` | Modeled (approximated as identifiers) |
| `type` | `type A = T;` | — | `type_alias` | Modeled |
| `typeof` (expression) | `typeof x` | Same | `unary_expression(operator = "typeof")` | Modeled |
| `undefined` | global identifier | Same | `identifier(name = "undefined")` | Modeled (not a keyword) |
| `unique` | `unique symbol` | — | `unknown` | Gap |
| `var` | `var x` | Same | `variable_declaration(kind = "var")` | Modeled |
| `with` | `with (o) { }` | Same | `unknown` | Gap |
| `yield` | `yield expr`, `yield* expr` | Same | `yield_expression` | Modeled (`yield*` delegation is a gap) |
| `?.` | optional chaining (`a?.b`, `a?.[i]`, `f?.()`) | Same | `member_expression(optional = true)` | Modeled for member access; optional index access and optional calls are gaps |
| `??` / `??=` | nullish coalescing | Same | `binary_expression` / `assignment` operator text | Modeled |
| `!` (postfix) | non-null assertion `x!` | — | `unknown` | Gap |
| `...` | spread in calls/arrays/objects, rest patterns | Same | `rest_pattern` in patterns; spread expressions are a gap | Modeled / Gap |
| `=>` | arrow function | Same | `lambda_expression` | Modeled |
| `@decorator` | decorators | Legacy decorators | `attribute(syntax = "decorator")` | Modeled |
| `++` / `--` | update expressions | Same | `update_expression` | Modeled |
| JSX tags | `.tsx` | `.jsx` | `jsx_element` / `jsx_attribute` / `jsx_expression` | Modeled (fragments/spreads may be `unknown`) |

## Normalization notes

- **Functions.** Rust closures and TypeScript/JavaScript arrow functions lower to
  `lambda_expression`; free functions, function expressions, and methods become
  `function_definition` with the `style` field.
- **Visibility and exports.** Rust `pub`/`pub(crate)`/`pub(super)` becomes `visibility` on the
  declaration. TypeScript/JavaScript `export` wraps the declaration in `export_statement`.
  TypeScript member `private`/`protected`/`public` becomes `visibility` on the member.
- **Imports and re-exports.** TypeScript/JavaScript static imports lower to `import_statement`
  (`source`, `specifiers`, `type_only`); static re-exports lower to `export_statement` with nullable
  `source`, and `export type` has no `type_only` field. Rust `use` trees lower to one
  `import_statement`: `source` is the raw path/tree text after `use` and before `;`, and
  `specifiers` contains one leaf `import_specifier` per imported leaf with `name` set to the full
  leaf path from the crate/current scope and `alias` set to the `as` alias or `null` (for example
  `use crate::features::{self, billing::api as api_mod, *};` yields `crate::features`,
  `crate::features::billing::api`, and `crate::features::*`). `pub use` is still an
  `import_statement` without visibility metadata. Static imports with import attributes remain
  `import_statement` edges; attributes are not represented. No new UAST kinds or fields are added for
  dependency rules; see [UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST) and
  [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies).
- **Conditionals and matching.** `if` statements/expressions and ternaries all lower to
  `if_expression`; Rust `match` and TS/JS `switch` both lower to `match_expression`. Switch
  fallthrough is explicit on `match_arm.fallthrough`; Rust arms always have `fallthrough = false`.
- **Loops.** All loop forms use `loop_statement` with a `kind` discriminator and nullable slots
  (`init`, `test`, `update`, `pattern`, `iterable`) as appropriate for the form.
- **Types.** Keyword and primitive type names lower to `type_reference(name = "...")`, so a rule such
  as `type_reference(name = "any")` matches TypeScript `any` without a language-specific node kind.
  Compound type syntax that is not modeled (references, arrays, type operators) is approximated as a
  `type_reference` with raw type text or lowers to `unknown`.
- **Patterns.** Bindings, destructuring, and match arms use the pattern node catalogue. `_` in Rust is
  a `wildcard_pattern`; in TypeScript/JavaScript `_` is an ordinary identifier pattern.
- **Opaque constructs.** Macro invocations keep arguments as raw text (`macro_invocation.arguments`);
  rules inspect them with regexes on that field. Constructs without a core mapping become `unknown`
  with `native_kind`, `text`, and lowered `children`.

## Coverage gaps

These gaps are reflected as `Dropped` or `Gap` in the matrices above and are not changed in v0.1.0.
Rules that depend on them should use `unknown` nodes or avoid relying on their structure.

**Rust**

- Macro expansion is not performed; macro arguments are opaque text. `macro_rules!` definitions are
  `unknown`.
- Lifetimes (`'a`, `'static`), `where` clauses, const generics, and higher-ranked bounds are not
  represented.
- `unsafe`, `const`, and `extern` function qualifiers, `unsafe` blocks, `async` blocks, and `move`
  closures are not modeled as separate fields or nodes.
- `dyn Trait` and `impl Trait` type positions are approximated as `type_reference`.
- `if let` / `while let` / `let-else` pattern bindings are not represented in full.
- Re-export visibility (`pub use`) and crate-level inner attributes may lose placement.
- Dependency-rule Rust resolution is file-convention only: bare edition-2015/2018 local paths,
  `extern crate`, `#[path]`, re-export facade following, workspace/custom Cargo targets, and
  macro-generated imports are gaps; see [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies).
- `ref` bindings and `&mut` type parity are not modeled; `mutable` is preserved on identifier
  patterns, variables, and parameters.
- Weak keywords: `union` items lower to `unknown`; `raw` borrows (`&raw const`/`&raw mut`) lower to
  `unary_expression` with operator text `"&raw const"`/`"&raw mut"`; `safe` qualifiers in extern
  blocks are dropped; `'static` lifetime positions are dropped.
- Enum variant payload fields and associated types are approximated as `unknown` or omitted.

**TypeScript / JavaScript**

- Type-level operators and advanced types (`keyof`, `typeof` in type position, `infer`, conditional
  types, mapped types, indexed access types, `satisfies`, type predicates, non-null assertions
  `x!`, `as const`, `unique symbol`, `abstract` members, overload signatures) lower to `unknown` or
  the nearest core node.
- Member modifiers `readonly`, `static`, `abstract`, `declare`, `override`, and `accessor` are
  dropped; member visibility is recorded on `visibility`.
- Optional parameters and optional properties are not represented as a dedicated field (a `?`
  marker on a parameter is not preserved in `parameter`).
- Optional calls (`f?.(args)`) and optional index access (`x?.[i]`) have no call/index optional
  field; `yield*` delegation has no delegation field; `for await...of` has no async loop marker;
  `using` and `await using` declarations are not represented in `variable_declaration.kind`. These
  forms lower to `unknown` or the nearest node and are not modeled.
- CommonJS `require()` calls remain `call_expression` (not `import_statement`), dynamic `import()`
  stays `call_expression`, and `module.exports` / `exports.x` assignments remain `assignment` (not
  `export_statement`). TypeScript `import x = require("...")` / `export =`, ambient `declare module`,
  and triple-slash `/// <reference path>` are not dependency edges; `export type` has no `type_only`
  field. See [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies) for
  the dependency-rule form matrix and resolver gaps.
- JSX is represented only with the `jsx_*` extension kinds; JSX fragments and spread attributes may
  lower to `unknown`.
- Decorator evaluation order and metadata are not modeled beyond `attribute`.
- `with` statements, `debugger` statements, and spread expressions in calls/arrays/objects are not
  modeled.

## Cross-language rule tips

- Prefer UAST node patterns when one rule should match several languages; for example
  `function_definition(name = identifier(name = r"^_.*"))` works for Rust, TypeScript, and JavaScript.
- Use language-tagged snippets (`rust"..."`, `typescript"..."`, `javascript"..."`) to express
  language idioms; a language-tagged snippet matches only files of its language. Bare backtick
  snippets require exactly one effective code language (rules with an empty effective set are
  skipped), and snippets are not used in data/markup rules.
- Rules that match extension kinds (`rust_impl_block`, `jsx_element`) should list the matching
  language in `languages` metadata.
- Validate cross-language assumptions against the matrices above; bodies and type syntax often differ
  even when the top-level node kinds match.
