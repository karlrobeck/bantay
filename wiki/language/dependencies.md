# Dependencies

`dependencies` is the fourth rule body in v0.1.0. It checks **direct resolved import/export edges**
between repository files: for example, code under `src/shared/**` must not depend on code under
`src/features/**`. Dependency rules are diagnostics-only and target the code language family
(`rust`, `typescript`, `javascript`).

The rule-body grammar and exhaustive validation errors are in
[Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax); configuration keys are in
[Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase). This
page defines the dependency rule model, resolution algorithms, aliases, diagnostics, and limits.

## Rule body

```ebnf
rule_binding      ::= "pattern" pattern
                    | "files" PATH_PATTERN "where" "{" conditions "}"
                    | "layout" "{" layout_items "}"
                    | "dependencies" "{" dependency_items "}" ;

dependency_items  ::= dependency_item ("," dependency_item)* ","? ;
dependency_item   ::= "forbid" "from" PATH_PATTERN "to" PATH_PATTERN ("message" "=" STRING)?
                    | "allow" "from" PATH_PATTERN "to" PATH_PATTERN ;
```

`dependencies` is the 29th active keyword; `forbid`, `allow`, `from`, and `to` are contextual
identifiers. `dependencies` is reserved from rule IDs, path captures, and user metavariables like
other active keywords.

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

### Clause semantics

- `from p"..."` matches the importing file's final repository-relative path.
- `to p"..."` matches the resolved target file's final repository-relative path, including `foo.rs`,
  `foo/mod.rs`, `.d.ts`, and explicit non-code targets.
- Both use the existing path-pattern language with whole-path matching. Captures, repeated-capture
  backreferences, and invalid path patterns are validation errors; dependency clauses have no
  `where` block and no message interpolation.
- A `dependencies` body must contain at least one `forbid` clause and may contain any number of
  `allow` clauses. `message` is allowed on `forbid` only; an `allow`-only or empty body is invalid.
- For each resolved edge, all `allow` clauses are evaluated first. If any `allow` clause matches,
  the edge is suppressed regardless of declaration order. Otherwise the **first** matching `forbid`
  clause in declaration order supplies the diagnostic.
- Clauses that match nothing do not produce warnings in v0.1.0 (documented limitation).
- Diagnostic message resolution: the matching `forbid` clause `message`; else the rule `description`
  if non-empty; else the synthesized default
  `"Forbidden dependency from <importing-path> to <resolved-target-path>."`. `title` is never used as
  a message fallback. User messages are not interpolated in v0.1.0.
- Severity is the rule's effective level (metadata level with config `[rules.<id>].level` override).
- Diagnostics target the full `import_statement`/`export_statement`/Rust `use` node span. One
  diagnostic is emitted per violating resolved target edge per rule; a grouped Rust `use` with two
  forbidden targets produces two diagnostics at the same span in deterministic target order.

### Metadata

| Metadata | Applies to `dependencies` | Rules |
| --- | --- | --- |
| `title`, `description`, `level`, `tags` | yes | Standard metadata; `level` defaults to `"warn"` |
| `languages` | yes | Code languages only (`rust`, `typescript`, `javascript`); see below |
| `profile`, `resolve_refs` | no | Validation errors unconditionally on `dependencies` |
| `register_diagnostic`, `where`, `=>`, `fix_kind` | no | Dependency diagnostics are automatic; no conditions or fixes |

- If `languages` is declared, it may contain only code language IDs; any data or markup language is
  a validation error. `languages = []` is allowed.
- When `languages` is omitted, the declared-or-default set is all three code languages. The effective
  language set is that set intersected with config `languages`. If the effective set is empty, the
  rule is skipped (not an error), matching pattern-rule semantics.
- Dependency rules are diagnostics-only in v0.1.0. `profile`, `resolve_refs`, `register_diagnostic`,
  `where` conditions, `=>`, and `fix_kind` are validation errors.

## Supported import/export forms and gaps

The resolver operates on existing `import_statement`/`export_statement` UAST nodes; it adds no new
UAST kinds or fields. All static edges are resolved regardless of `type_only`: side-effect imports,
type-only imports, and re-exports with a non-null `source` are edges.

| Language | Supported static edges | Documented gaps (no edge in v0.1.0) |
| --- | --- | --- |
| TypeScript / JavaScript | `import ... from "..."`, side-effect `import "..."`, `import type ... from "..."`, static imports with import attributes (attributes ignored), `export ... from "..."`, `export * from "..."`, `export * as ns from "..."`, `export type ... from "..."` when `source` is non-null | Dynamic `import()`, CommonJS `require()`, `module.exports`/`exports.x`, TypeScript `import x = require("...")` / `export =` (not represented as import/export statement nodes), ambient `declare module`, triple-slash `/// <reference path>` |
| Rust | Static `use` leaves from `crate::`, `self::`, and `super::`, including grouped/nested braces, `self`, `*`, `as` aliases, and `pub use` as an import statement | Leading `::` and non-root first segments are `external`; bare edition-2015/2018 crate-local paths, `extern crate`, `#[path]`, re-export facade following, macro-generated imports, Cargo workspace/custom target manifests, and `pub use` visibility metadata |

`export_statement` has no `type_only` field, so `export type ... from` cannot be distinguished from a
value re-export in v0.1.0. Diagnostics for dependency rules can still be filtered in future work by
adding `export_statement.type_only`; no such field exists today. Static imports with import attributes
(for example `import data from "./data.json" with { type: "json" }`) lower to `import_statement` with
their `source`; attributes are not represented and the import remains a dependency edge.

## Resolution model

### Common rules

- **Full repository index.** The resolver uses the repository file index of **all** repository files
  (except `.git/`). Files excluded by config `include`/`exclude` or Git-ignore remain resolvable
  targets; `to` clauses may match resolved excluded or ignored target paths. This avoids false
  unresolved diagnostics for imports of generated or ignored files.
  - The index walk records symlink entries without leaving the repository root and canonicalizes
    each symlink target:
    - A symlink whose canonical target is `.git/` or inside `.git/` is never traversed or indexed and
      is recorded as excluded.
    - Symlinks whose target escapes the repository root or is broken are not traversed or indexed and
      are recorded as excluded.
    - A directory symlink whose canonical target is already on the active traversal stack is skipped
      and recorded to prevent cycles.
    - Non-cyclic in-root directory symlinks are traversed and indexed under both the symlink's
      repository-relative path and its canonical repository-relative path (deduplicated per indexed
      path). Non-escaping file symlinks are likewise indexed under both alias and canonical paths when
      distinct (deduplicated per path).
    - Resolving an import that lexically reaches or traverses an excluded `.git`, escaping, or broken
      symlink produces the escape/invalid-path resolution diagnostic without probing outside the root.
- **Importer selection.** Importers are selected repository files in the rule's effective languages,
  using normal selection rules (`include`/`exclude`, `.git/`, Git-ignore). Resolution does not run
  when a dependency rule's effective language set is empty.
- **Static nodes only.** Resolution runs on static `import_statement`/`export_statement` nodes.
  Statements without a source (`export { a }`) are ignored. No transitive closure, cycle detection,
  layer ordering, reachability, or package metadata analysis runs.
- **Repository containment and invalid specifiers.** Paths are POSIX `/`, case-sensitive, and
  lexically normalized. Invalid path syntax is checked **before** external/protocol classification:
  specifiers with a leading `/` (absolute), a drive-letter prefix, UNC (`\\`) or leading/embedded
  backslash, or a NUL byte produce the escape/invalid-path resolution diagnostic. `..` escapes and
  symlink escapes never leave the repository root and produce the same diagnostic category. The
  resolver matches against the repository index and never probes outside the root.
- **Specifier classification.** Relative specifiers start with `./` or `../` (or are `.`/`..`).
  Non-relative specifiers match configured aliases; unmatched non-relative specifiers starting with
  `@/` or `~/` produce the unmatched alias-prefix resolution diagnostic because they look
  repository-local. Leading `/` was already classified as an invalid absolute path above. URL
  schemes (`http:`, `https:`, `node:`, `data:`, and other protocols) and other bare package
  specifiers are `external` and skipped by repository path clauses.
- **Query and hash suffixes.** `./foo?raw` and `./foo#fragment` are unsupported in v0.1.0 and
  produce the unsupported-specifier resolution diagnostic.

### TypeScript and JavaScript

1. **Classify and expand:** invalid path syntax (leading `/`, drive prefix, UNC/backslash, NUL)
   reports the escape/invalid-path resolution diagnostic before external classification. Query or
   hash suffixes (`?`, `#`) report the unsupported-specifier resolution diagnostic before path
   expansion. Relative paths (`.`, `..`, `./...`, `../...`) resolve from the importing file's
   directory; alias specifiers replace the longest matching raw prefix with its target in one pass
   (no recursive alias matching); then lexically normalize POSIX segments and reject `..` escapes.
   `.`, `..`, and a trailing `/` are directory-only requests (index candidates only).
2. **Resolve against the full repository file index in this order:**

| Case | Candidate order |
| --- | --- |
| Explicit runtime JS extension in a TypeScript importing file | `.js` -> `.ts`, `.tsx`, `.d.ts`, `.js`, `.jsx`; `.jsx` -> `.tsx`, `.ts`, `.d.ts`, `.jsx`, `.js`; `.mjs` -> `.mts`, `.d.mts`, `.mjs`; `.cjs` -> `.cts`, `.d.cts`, `.cjs` |
| Other exact file | The normalized path itself, for any extension (including `.json`, `.css`, `.svg`) |
| Explicit extension with no match | If TypeScript tried the substitution list above, it already failed; otherwise no extension probing or directory index applies and the import is unresolved |
| Extensionless specifier in a TypeScript importing file | `<path>.<ext>` in order `.ts`, `.tsx`, `.d.ts`, `.js`, `.jsx`, then `<path>/index.<ext>` in the same order |
| Extensionless specifier in a JavaScript importing file | `<path>.<ext>` in order `.js`, `.jsx`, `.mjs`, `.cjs`, then `<path>/index.<ext>` in the same order |
| Directory-only specifier (`.`, `..`, or trailing `/`) | `<path>/index.<ext>` only, using the importing file's extension order above |

TypeScript importers never probe extensionless `.mts`/`.cts` or `.d.mts`/`.d.cts`; explicit
`.mjs`/`.cjs` substitution covers those formats. JavaScript importers never probe TypeScript or
declaration extensions; explicit `.js`/`.jsx`/`.mjs`/`.cjs` files resolve by exact path.
3. **Unresolved:** if no candidate exists, report a resolution diagnostic naming the specifier and
   attempted candidates. Unresolved repository-local targets never bypass boundary clauses.
4. **Not read:** `tsconfig.json` paths/baseUrl, `package.json` exports/main/module/`#imports`,
   `node_modules` resolution, bundler aliases, and browser fields are not consulted. Only relative
   paths and explicit `[[imports.aliases]]` mappings resolve to repository files.

Example: `src/shared/http/client.ts` importing `../../features/billing/api` resolves to
`src/features/billing/api.ts`; importing `@/features/billing/api` with `prefix = "@/"` and
`target = "src"` resolves to the same target. `import "."` or `import ".."` from
`src/features/billing/client.ts` probes `src/features/billing/index.<ext>` or
`src/features/index.<ext>` respectively, never a sibling `.ts` file.

### Rust

Rust resolution is file-convention based. Rust aliases are not supported in v0.1.0.

#### UAST lowering contract

For Rust `use`, `import_statement.source` is the raw path/tree text after `use` and before `;` (for
example `crate::features::{billing::api, model}`). `import_statement.specifiers` contains one leaf
`import_specifier` per imported leaf: `name` is the full leaf path from the crate/current scope
including the shared prefix, and `alias` is the `as` alias or `null`.

| Source | Leaf `specifier.name` values |
| --- | --- |
| `use crate::features::billing::api;` | `crate::features::billing::api` |
| `use crate::features::{self, billing::api as api_mod, *};` | `crate::features`, `crate::features::billing::api` (alias `api_mod`), `crate::features::*` |
| `use crate::x as y;` | `crate::x` (alias `y`) |
| `pub use crate::internal::api;` | `crate::internal::api` (still an `import_statement`; visibility is not represented) |

`pub use` statements are edges from their containing file, but re-export facades are not followed;
paths that rely only on `pub use` re-exports may be unresolved or miss the defining target.

#### Crate roots and current module

Crate roots are determined by standard Cargo file-layout conventions; Cargo manifests and workspace
members are not read.

- **Directory-form targets take precedence over package `src/` roots:** `src/bin/<name>/main.rs`,
  `tests/<name>/main.rs`, `examples/<name>/main.rs`, and `benches/<name>/main.rs` are crate roots. A
  file inside `<target-dir>/` (for example `src/bin/tool/helper.rs` or `tests/tool/helper.rs`) is
  attributed to that enclosing `main.rs` root, with `<target-dir>` as the module root directory.
- **Single-file targets:** `src/main.rs` and `src/bin/*.rs` are their own crate roots with root
  directories `src` and `src/bin` respectively. Top-level `tests/<name>.rs`, `examples/<name>.rs`,
  and `benches/<name>.rs` are their own crate roots with the file's parent directory as the root
  directory.
- **Package `src/` fallback:** for other files under a package `src/` directory, the nearest ancestor
  directory `P` containing `src/lib.rs` or `src/main.rs` supplies the crate root: `src/lib.rs` if
  present, else `src/main.rs`; the root directory is `P/src`.
- If no root applies, `crate::`, `self::`, and `super::` leaves are unresolved and report a
  resolution diagnostic.
- The file's module path derives from its path relative to the crate root file's directory: crate
  root file -> empty; `<root>/<segments>.rs` -> segments; `<root>/<segments>/mod.rs` -> segments.
  Enclosing inline `module_definition` ancestors (non-null `body`) append their names as module
  segments.
- **Module directory:** let `module-dir(F)` be the directory in which external child modules of file
  `F` are looked up. It is `<rootdir>` for any crate root file (including `lib.rs`, `main.rs`,
  `src/bin/*.rs`, directory-form target `main.rs` files, and top-level test/example/bench targets),
  and `<root>/<segments>` for a module file `<root>/<segments>.rs` or `<root>/<segments>/mod.rs`.
- **Inline module index:** inline modules have no separate file. The resolver builds an index from
  `module_definition` nodes with non-null `body` in all `.rs` files in the repository file index,
  keyed by `(crate root, logical module path)` (a per-crate map from file module path plus inline
  names to the enclosing repository-relative file path). Resolution looks up only entries belonging
  to the importing file's crate root; inline modules never resolve across crate roots. Support files
  in test virtual repositories participate in their crate's index.
- External child modules of an inline module map under `module-dir(F)` plus the inline names: a child
  `child` declared in inline names `I1::...::In` maps to
  `module-dir(F)/I1/.../In/child.rs` or `module-dir(F)/I1/.../In/child/mod.rs`.

#### Path algorithm

- `crate::` starts at the crate root (empty module path); `self::` starts at the current module path;
  `super::` pops one logical module segment (popping past the crate root is unresolved). Leading `::`
  and first segments other than `crate`/`self`/`super` are `external`. Bare edition-dependent local
  paths are not resolved (documented gap).
- A logical module path `a::b` maps to file candidates `<rootdir>/a/b.rs` and
  `<rootdir>/a/b/mod.rs`; the crate root file itself represents the empty module path. Inline module
  index entries for the importer's crate root map logical module paths to their enclosing file;
  entries from other crate roots are ignored.
- To resolve a leaf: consider file-backed module candidates and inline module index entries for the
  importer's crate root. Find the longest logical module prefix that matches either source (for glob
  leaves, strip the trailing `::*` first; a `self` leaf resolves its full prefix).
  - If the longest match identifies multiple different repository-relative files (both `foo.rs` and
    `foo/mod.rs` exist, or a file module and an inline module declaration in the same crate collide
    at the same module path, or multiple inline declarations in the same crate match), report an
    ambiguous-module resolution diagnostic and resolve no edge.
  - Otherwise the target is the single matching file (the module file or the inline module's
    enclosing file); any remaining leaf segments are items in that module.
  - If no non-empty module prefix matches and the leaf has exactly one segment, resolve it to the
    crate root file (an item in the root). An empty logical path resolves to the crate root file.
    Otherwise report an unresolved-import resolution diagnostic. This is a file-convention
    approximation; item-vs-module ambiguity is documented.
- Rust attempted-candidate order for `<candidates>`: for each logical module prefix from longest to
  shortest (down to one segment), list file candidates `<rootdir>/<prefix>.rs` then
  `<rootdir>/<prefix>/mod.rs`, deduplicating after first occurrence. Inline index entries are not file
  candidates. When no crate root applies or no candidate paths are attempted, `<candidates>` renders
  as `none`.
- Resolve grouped/glob/alias leaves independently: a glob leaf `path::*` resolves the module prefix
  before `::*`; a `self` leaf resolves its full prefix; `as` aliases do not change the target. Two
  violating leaves in one statement produce two rule diagnostics at the same span in deterministic
  target order.
- `#[path]`, workspace/custom Cargo targets, `extern crate`, macro-generated imports, re-export
  facades, bare edition paths, and `pub use` visibility metadata are documented gaps.

Rust path matching uses final repository file paths. A rule covering both module layouts needs
clauses that match both the directory form and the `.rs` file form, for example
`to p"src/features/**"` and `to p"src/features.rs"`.

## Import aliases (`[[imports.aliases]]`)

Aliases are configured explicitly in `bantay.toml`; bantay does not read `tsconfig.json`,
`package.json`, or `Cargo.toml`.

```toml
version = "0.1"

[[imports.aliases]]
prefix = "@/"
target = "src"

[[imports.aliases]]
prefix = "~shared/"
target = "src/shared"
```

- `imports` is an optional top-level table; the only supported key is `aliases`, an array of tables.
  Each entry requires non-empty string `prefix` and string `target`; unknown keys, wrong types, and
  missing keys are configuration errors. Use `[[imports.aliases]]` (array of tables), not
  `[imports.aliases]`, for multiple entries.
- `prefix` is a non-empty case-sensitive literal specifier prefix with no backslash, NUL, leading
  `/`, or leading `./`/`../`. Matching is raw literal prefix matching (no implicit segment boundary);
  longest matching prefix wins; exact duplicate prefixes are configuration errors; overlapping
  prefixes are allowed and resolved by longest match.
- `target` is a canonical repository-relative path prefix with no leading `/` or `./`, no trailing
  `/`, no empty/`.`/`..` segments, no backslash, NUL, or path-pattern metacharacters. It may name a
  file or directory and need not exist at config validation time; missing targets become resolution
  diagnostics when used.
- Substitution is one pass: join `target` and the remaining specifier with a single `/` when the
  remainder is non-empty (stripping any leading `/` from the remainder, so prefix `@`, target `src`,
  and specifier `@/features` produce `src/features`), or `target` alone when the remainder is empty.
  Alias-expanded paths use the same extension/index algorithm as relative paths; the result must
  stay inside the repository root.
- Aliases apply only to TypeScript/JavaScript. Rust aliases are not supported in v0.1.0.

See [Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase#import-aliases)
for the configuration table and validation details.

## Resolution diagnostics and ordering

Resolution diagnostics are **engine-scoped**, not rule diagnostics.

- They are emitted once per unresolved repository-local import/export statement node per run for
  files covered by a `dependencies` rule definition, regardless of that rule's effective level
  (including `level = "off"` or config overrides; an empty effective language set skips the rule and
  produces no resolution diagnostics). Duplicate reporting across multiple dependency rules is
  suppressed. `allow` clauses never suppress resolution diagnostics.
- Severity is always `"error"`; the target is the full `import_statement`/`export_statement`/Rust
  `use` node span, path-qualified by importer file. Stable message expansions:
  - `<importer>` is the repository-relative POSIX path of the importing file.
  - `<specifier>` is the raw `import_statement.source`/`export_statement.source` specifier for
    TypeScript/JavaScript, the raw specifier for invalid-path/unmatched-prefix/unsupported-specifier
    diagnostics, and the leaf `specifier.name` for a single unresolved Rust leaf.
  - `<candidates>` is the comma-space-separated list of repository-relative POSIX file paths in
    attempted order, with duplicates removed after their first occurrence; when no candidate paths
    are attempted (for example no Rust crate root), it renders as `none`.
  - `<module>` is the logical Rust module path relative to the crate root joined with `::` (for
    example `features::billing::api`, or `inline` for an inline module).
  - `<a>` and `<b>` are the two colliding repository-relative POSIX file paths in ascending
    lexicographic order; `<quoted-paths>` is the comma-space-separated list of double-quoted
    repository-relative paths for three or more collisions in ascending lexicographic order.
  - `<quoted-leaves>` is the comma-space-separated list of double-quoted Rust leaf
    `specifier.name` values in source order (for example `"crate::a::X", "crate::b::Y"` for two
    leaves).
- Stable messages:
  - Unresolved repository-local import:
    `Unresolved repository-local import "<specifier>" in <importer> (tried <candidates>).`
  - Grouped Rust `use` with multiple unresolved leaves (one engine diagnostic for the statement):
    `Unresolved repository-local imports in <importer>: <quoted-leaves> (tried <candidates>).`
    where `<candidates>` is the deduplicated union of attempted candidates across those leaves in
    leaf source order then attempted order.
  - Unmatched repository-like prefix (only unmatched `@/` or `~/` non-relative specifiers):
    `Unmatched repository alias prefix in import "<specifier>" in <importer>; add [[imports.aliases]] to bantay.toml.`
  - Escape or invalid path (including leading `/`, drive prefixes, UNC/backslash paths, NUL, `..`
    escapes, and symlink escapes):
    `Import "<specifier>" in <importer> does not resolve inside the repository root.`
  - Unsupported import specifier (query/hash suffix):
    `Unsupported import specifier "<specifier>" in <importer>: query/hash suffixes are not supported.`
  - Ambiguous Rust module layout with exactly two colliding files (`<a>` and `<b>` sorted ascending):
    `Ambiguous Rust module "<module>" in <importer>: both <a> and <b> exist.`
  - Ambiguous Rust module layout with three or more colliding files:
    `Ambiguous Rust module "<module>" in <importer>: multiple candidates exist: <quoted-paths>.`
- A grouped Rust `use` statement with one unresolved leaf uses the single-import unresolved message;
  with multiple unresolved leaves it uses the grouped-import message above. A resolved forbidden leaf
  can still produce a rule diagnostic independently.
- Resolution diagnostics are included in the ordered diagnostic list observed by tests (see
  [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing)).

### Deterministic ordering

- Files are processed in ascending repository-relative POSIX path order.
- Within a file, diagnostics sort by source start byte, then source end byte, then kind (`parse` <
  `resolution` < `rule`), then rulebase discovery order, then resolved target repository path
  ascending (dependency rule diagnostics only), then leaf source order (dependency rule diagnostics
  only), then emission order.
- Layout diagnostics order by `require` declaration order; unrelated layout and rule diagnostics keep
  their existing ordering rules.

## Validation

Rule and configuration validation errors (separate from evaluation-time resolution diagnostics):

- `dependencies` body with no `forbid` clauses (including empty or `allow`-only bodies);
- invalid clause keywords/syntax, missing `from`/`to`, `message` on `allow`, or non-string `message`;
- captures or invalid path patterns in `from`/`to`;
- `languages` metadata containing non-code languages, `profile`, or `resolve_refs` on `dependencies`;
- `where`/conditions, `register_diagnostic`, `=>`, or `fix_kind` in `dependencies`;
- invalid `imports` configuration: unknown top-level/`imports`/alias keys, missing/wrong-typed
  `prefix`/`target`, empty/invalid prefix, invalid/escaping/glob target, duplicate prefix, or
  non-table `imports`/`aliases`;
- `dependencies` used as a rule ID, path capture name, or user metavariable name.

## Testing dependency rules

Dependency rules are valid targets for `bantay test` (see
[Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing)):

- Use multi-file target `file` entries (inline or logical/storage external) and optional
  `support file` entries in the case's hermetic virtual repository. Per-file language is inferred
  from logical path extensions. `output` and `fix_kind` are invalid in dependency cases.
- Repository `[[imports.aliases]]` entries from `bantay.toml` are loaded in test mode; resolution
  runs against the case virtual repository index, so alias targets and resolved modules must be
  declared in the case.
- Every multi-file dependency `diagnostic(...)` assertion includes `path = p"..."` identifying the
  importing virtual file; span coordinates use UAST 1-based start-inclusive/end-exclusive
  coordinates. Engine resolution diagnostics are included in the observed diagnostic list and can be
  asserted with `diagnostic(...)` or `diagnostics = N`.

```bantay
// rules/shared_no_feature_imports.test.bantay
test shared_no_feature_imports {
  invalid "shared imports feature" {
    file p"src/shared/http/client.ts" = """import { api } from "../../features/billing/api";""",
    file p"src/features/billing/api.ts" = """export const api = {};""",
    diagnostic(
      message = "Shared code must not import feature code.",
      severity = "warn",
      path = p"src/shared/http/client.ts",
      start_line = 1,
      start_column = 1
    ),
  },
  valid "shared imports shared" {
    file p"src/shared/http/client.ts" = """import { request } from "./request";""",
    file p"src/shared/http/request.ts" = """export const request = {};""",
  },
}
```

### Resolution test matrix

Implementation tests should cover these cases (see
[Dependency examples](https://github.com/karlrobeck/bantay/wiki/Examples-Dependencies) for
executable examples):

- **TypeScript/JavaScript:** relative extensionless resolution in TypeScript and JavaScript importers
  (including `.d.ts` vs `.js` distinct orders); `.js` -> `.ts`; `.jsx` -> `.tsx`, `.ts`, `.d.ts`,
  `.jsx`, `.js`; `.d.ts` targets; `.mjs` -> `.mts`/`.d.mts`/`.mjs`; `.cjs` -> `.cts`/`.d.cts`/`.cjs`;
  index fallback and directory-only `.`/`..`; explicit non-code file; alias longest-prefix, one-pass,
  slash-join (`prefix = "@"`, target `src`, `@/features` -> `src/features`), non-escaping
  directory-symlink indexing under alias/canonical paths, self/ancestor cycle protection,
  symlink-to-`.git` exclusion, and escaping-symlink diagnostics; alias escape diagnostic; query/hash
  unsupported-specifier diagnostic;
  unresolved local; unmatched `@/` and `~/` prefix diagnostics; leading `/`, drive-prefix,
  UNC/backslash, and NUL invalid-path diagnostics; external bare package/protocol; `export ... from`,
  `export * from`, `export * as ns from`, and type-only edges; static import attributes remain edges;
  dynamic `import()`, CommonJS `require()`, and TypeScript import-equals gaps.
- **Rust:** `crate::` module files in both `foo.rs` and `foo/mod.rs` layouts; `self::` and `super::`;
  inline-module resolution (`crate::inline::f` resolves to the inline module's enclosing file);
  duplicate inline module names in different crate roots remain isolated (workspace packages,
  `lib.rs`+`main.rs`, multiple `tests/*.rs` roots); grouped `use` with multiple resolved/violating
  leaves and with multiple unresolved leaves; ambiguous `foo.rs` + `foo/mod.rs`, inline/file
  collisions, and three-or-more collision messages; directory-form Cargo targets
  (`src/bin/tool/main.rs`, `tests/tool/main.rs`, `examples/tool/main.rs`, `benches/tool/main.rs`) and
  single-file targets; missing crate root for `crate::`, `self::`, and `super::`; bare edition path
  gap; `pub use` edges and facade limitation; external crate classification; symlink escape handling.
- **Policy and diagnostics:** `allow` after `forbid` suppression; multiple matching `forbid` clauses;
  message fallback to description and synthesized default; `level = "off"` still emits engine
  resolution diagnostics; deduplication across multiple rules; deterministic ordering across
  files/statements/kind/rule/target/leaf; exact message assertions for all resolution message forms
  (single unresolved, grouped Rust unresolved, unmatched alias prefix, escape/invalid path,
  unsupported query/hash specifier, two-file ambiguity, and multi-file ambiguity).

## Limitations and prior-art differences

- **Direct edges only:** transitive reachability is not checked. A bypass chain such as
  `shared -> util -> features` passes unless a clause also forbids `shared`/`util -> features`.
- **No external package bans:** path clauses match resolved repository files only; bare packages and
  external crates are `external`. External bans are future work.
- **No type-only exemption:** all static edges count; `export type` cannot be distinguished from a
  value re-export because `export_statement` has no `type_only` field.
- **No manifests:** `tsconfig.json`, `package.json`, `Cargo.toml`, custom Rust module paths, and
  Cargo workspace settings are not read. Rust aliases are deferred.
- **Known Rust approximation:** inline modules are indexed, but item-vs-module longest-prefix
  resolution and unfollowed `pub use` facades can still miss or misattribute edges. Query/hash TS/JS
  imports, TypeScript import-equals, dynamic import/require, CommonJS exports, and re-export facade
  chains are gaps.
- **No dead-pattern warnings:** a typo in a `forbid`/`allow` pattern silently matches nothing in
  v0.1.0.
- **No cross-file edits:** dependency rules are diagnostics-only; fixes are future work.
- **Prior-art differences:** dependency-cruiser `allowed` rules are an allowlist that reports
  dependencies not covered by an allowed rule; bantay `allow` clauses are exemptions from `forbid`.
  import-linter forbidden contracts check descendants/indirect imports by default; bantay checks
  direct resolved edges only. ESLint `no-restricted-imports` matches specifier text without resolving
  repository targets.

## Related pages

- [Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax) — rule-body grammar and
  validation errors
- [Rules](https://github.com/karlrobeck/bantay/wiki/Language-Rules) — rule anatomy and diagnostics
- [File conventions](https://github.com/karlrobeck/bantay/wiki/Language-File-Conventions) — path
  pattern semantics
- [Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase) —
  `[[imports.aliases]]` configuration
- [UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST) and
  [Supported languages](https://github.com/karlrobeck/bantay/wiki/Reference-Languages) — import and
  export node lowering
- [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing) — dependency-rule
  test fixtures and assertions
- [Dependency examples](https://github.com/karlrobeck/bantay/wiki/Examples-Dependencies)
- [External references](https://github.com/karlrobeck/bantay/wiki/External-References) — resolution
  specifications and dependency-analysis prior art
