# Keywords

This page lists the reserved words of the bantay rule language in v0.1.0, the contextual
identifiers that are **not** reserved, and words reserved for future syntax. Token forms are defined
in [Tokens](https://github.com/karlrobeck/bantay/wiki/Reference-Tokens); the grammar is in
[Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax).

Keywords are case-sensitive. Active keywords and words reserved for future use are reserved for
user-defined identifiers: rule IDs, path capture names, and user-defined metavariable names cannot
be active or future-reserved keywords. **UAST field names and built-in named-argument keys are
contextual identifiers**, not user-defined identifiers: both keyword spellings (`pattern`, and so
on) and ordinary contextual identifiers (`entries`, `raw`, `language`, `test`, `file`, and so on)
are accepted in those positions. The words `file`, `entries`, `raw`, `language`, and `test` were removed
from the reserved-for-future list: they are contextual identifiers, not reserved keywords, and may
also be used elsewhere as ordinary identifiers, though using them as user identifiers is
discouraged. Dependency clause words (`forbid`, `allow`, `from`, `to`) and test-file identifiers
(`valid`, `invalid`, `parameterized`, `parameters`, `row`, `fixture`, `support`, `source`, `output`,
`diagnostic`, `diagnostics`) are also contextual identifiers, not active keywords. `test` stays
contextual-only in `*.test.bantay`; `fix` remains reserved.

## Active keywords (29)

| Keyword | Category | Form | Meaning |
| --- | --- | --- | --- |
| `rule` | Declaration | `rule <id> { ... }` | Starts the single rule declaration in a `.bantay` file |
| `pattern` | Rule body | `pattern <pattern>` | Declares a pattern rule body (code, data, or markup family); also contextual as a UAST field name |
| `files` | Rule body | `files p"..." where { ... }` | Declares a per-file repository convention rule |
| `layout` | Rule body | `layout { ... }` | Declares repository-level existence requirements |
| `dependencies` | Rule body | `dependencies { forbid ... allow ... }` | Declares resolved code import/export boundary rules |
| `require` | Layout item | `require p"..." (message = "...")?` | Requires at least one repository entry matching the path pattern |
| `where` | Condition block | `<pattern> where { ... }`, `files p"..." where { ... }` | Introduces conditions that must hold for a match or file rule |
| `as` | Binding | `<pattern> as $name` | Binds the matched value to a metavariable |
| `and` | Combinator | `and { p1, p2, ... }` / `and { c1, c2, ... }` | Matches when every pattern/condition holds |
| `or` | Combinator | `or { p1, p2, ... }` / `or { c1, c2, ... }` | Matches when any pattern/condition holds |
| `not` | Pattern modifier | `not <pattern>` | Matches when the inner pattern does not match |
| `maybe` | Pattern modifier | `maybe <pattern>` | Optionally matches the inner pattern; always succeeds |
| `any` | List pattern | `any { <pattern> }` | Matches zero or more list elements matching the pattern |
| `some` | List pattern | `some { <pattern> }` | Matches a list with at least one element matching the pattern |
| `every` | List pattern | `every { <pattern> }` | Matches a list where every element matches the pattern |
| `contains` | Traversal | `contains <pattern>` | Matches a node with a descendant matching the pattern |
| `within` | Traversal | `within <pattern>` | Matches a node with an ancestor matching the pattern |
| `after` | Ordering | `after <pattern>` | Matches a node occurring after a node matching the pattern |
| `before` | Ordering | `before <pattern>` | Matches a node occurring before a node matching the pattern |
| `if` | Conditional | `if (condition) <pattern> else <pattern>`, `if (condition) { ... }` | Conditional pattern selection or conditional conditions |
| `else` | Conditional | Follows the `if` branch | Introduces the alternative branch |
| `bubble` | Scope | `bubble { ... }`, `bubble($x, ...) { ... }` | Starts a fresh metavariable scope, optionally inheriting listed metavariables |
| `sequential` | Top-level pattern | `sequential { p1, p2, ... }` | Applies patterns to the file in order; valid only as the top-level pattern |
| `range` | Pattern | `range(start_line = ..., end_line = ..., start_column = ..., end_column = ...)` | Matches nodes intersecting a 1-based line/column range |
| `limit` | Postfix modifier | `<pattern> limit <int>` | Caps matches of the preceding pattern to the first N matches per file |
| `program` | Root pattern | `program(...)` | Matches the file's root UAST node; same node as `$program`; also the name of the code root UAST kind |
| `true` | Literal | `true` | Boolean true value |
| `false` | Literal | `false` | Boolean false value |
| `null` | Literal | `null` | Null value; matches the null literal in patterns |

## Contextual identifiers (not reserved)

These names have special meaning only in their documented context. They are ordinary identifiers
elsewhere in the grammar.

| Identifier | Context | Meaning |
| --- | --- | --- |
| `title` | Rule metadata | Human-readable rule title |
| `description` | Rule metadata | Rule explanation; fallback message for layout `require` and dependency `forbid` clauses without `message` (when non-empty) |
| `level` | Rule metadata | Rule default level (`"error"`, `"warn"`, `"info"`, `"hint"`, `"off"`) |
| `languages` | Rule metadata | Target languages of a `pattern` or `dependencies` rule |
| `tags` | Rule metadata | Labels for organizing rules |
| `span` | `register_diagnostic` argument | UAST node targeted by a code, data, or markup pattern-rule diagnostic |
| `path` | `register_diagnostic` argument; test fixtures/assertions | Repository path targeted by a file/layout diagnostic; test fixture path or diagnostic path qualifier |
| `message` | `register_diagnostic` argument; `require` item; dependency `forbid` clause; test assertions | Diagnostic text for the finding, requirement, dependency clause, or expected test diagnostic |
| `severity` | `register_diagnostic` argument; test assertions | Per-diagnostic override or expected severity: `"hint"`, `"info"`, `"warn"`, `"error"` |
| `fix_kind` | `register_diagnostic` argument; test assertions | Fix safety: `"safe"` or `"unsafe"` (code-family pattern rules only) |
| `start_line`, `end_line` | `range` arguments; test assertions | 1-based line bounds (`range` inclusive; test assertions start-inclusive/end-exclusive) |
| `start_column`, `end_column` | `range` arguments; test assertions | 1-based column bounds (`range` inclusive; test assertions start-inclusive/end-exclusive) |
| `entries` | Layout rules; test fixtures | Repository entries required by a layout rule; exact virtual repository entries in layout tests |
| `language` | Test entries | Fixture language for an inline single-file test case |
| `test` | Test files; UAST fields | Contextual top-level test declaration keyword in `*.test.bantay`; also an existing UAST field name |
| `forbid`, `allow` | Dependency clauses | Forbidden edge clauses and exemptions in a `dependencies` rule body |
| `from`, `to` | Dependency clauses; test fixture entries (`from` only) | Importer/target path patterns in dependency clauses; external storage path in `file`/`support file ... from ...` test entries |
| `support`, `source`, `output` | Test fixtures and assertions | Support-file entry, inline fixture content, and expected fixed output assertion |
| `valid`, `invalid`, `parameterized`, `parameters`, `row`, `fixture` | Test files | Case kinds, row-wise parameterized case declaration, inline parameter block/row, and explicit `fixture.json` parameter source |
| `diagnostic`, `diagnostics` | Test assertions | Explicit ordered diagnostic assertion entries or count-only diagnostic assertion |
| `register_diagnostic` | Built-in condition | Reports a diagnostic from a `where` block; invalid in pattern positions |
| `schema` | Built-in pattern | JSON Schema predicate `schema(file = p"...", dialect = ...)` in data-family rules; invalid as a bare condition |
| `file` | `schema` argument; test fixtures; per-file `output` | Repository-relative JSON Schema file path (path pattern); target/support `file` fixture entries and per-file output map entries in test files |
| `dialect` | `schema` argument | JSON Schema dialect: `"2020-12"`, `"draft-07"`, or `"draft-04"` |
| `profile` | Rule metadata | Profile ID: `openapi`, `json_schema`, `compose`, or `kubernetes` (data-family rules only) |
| `resolve_refs` | Rule metadata | Boolean; resolves `$ref` mappings in the selector data view (data-family rules only; default `false`) |
| `rust`, `typescript`, `javascript` | Code language IDs | Code language identifiers in `languages`, language-tagged snippets, and path conventions |
| `json`, `yaml`, `toml`, `xml`, `html` | Document language IDs | Data and markup language identifiers in `languages` metadata and `bantay.toml` |
| `openapi`, `json_schema`, `compose`, `kubernetes` | Profile IDs | Values accepted by `profile` metadata |

Enum values are strings, not keywords: `"error"`, `"warn"`, `"info"`, `"hint"`, `"off"`, `"safe"`,
`"unsafe"`, `"2020-12"`, `"draft-07"`, `"draft-04"`.

Predefined metavariables are not keywords or user-defined identifiers: `$program` (code root node),
`$document` (document root node), and `$filename` (current repository-relative path). `$bantay_*`
metavariable names are reserved. UAST node kinds and field names are documented in
[UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST). Some field names are ordinary
contextual identifiers removed from the reserved list (`entries`, `raw`, `language`, `test`), and
some accept keyword spellings (`pattern`); both are valid because field names are contextual.
`program` is both an active keyword and a UAST node kind; `document` is a UAST node kind, not a
keyword.

## Reserved for future use

The following words are reserved in v0.1.0 and cannot be used as identifiers. Reserving them now
lets future versions add syntax without breaking existing rule files.

| Keyword | Reserved for |
| --- | --- |
| `engine` | Engine/version declarations |
| `exists` | Path existence predicate |
| `tree` | Repository tree queries |
| `includes` | File inclusion conditions |
| `macro` | Named pattern macros |
| `predicate` | Predicate definitions |
| `function` | Custom helper functions |
| `foreign` | Foreign-language functions |
| `import` | Rule/pattern imports |
| `export` | Rule/pattern exports |
| `let` | Local value bindings |
| `match` | Value pattern matching |
| `with` | Grouped arguments/clauses |
| `rewrite` | Named rewrites |
| `accumulate` | Accumulating metavariables |
| `multifile` | Cross-file patterns |
| `orelse` | Fallback conditions |
| `fix` | Fix declarations |
| `suggest` | Suggestion-only diagnostics |
| `create` | File creation fixes |
| `rename` | File rename fixes |
| `delete` | File deletion fixes |
| `undefined` | Unbound-value checks |
| `css` | CSS selector literals for HTML |
| `xsd` | XSD/XML schema validation |
| `yamlpath` | YAMLPath selectors |
| `jsonc` | JSON with comments language ID |
| `swagger` | Swagger 2.0 profile |

## Identifier rules

- Keywords are matched case-sensitively: `Rule`, `WHERE`, and `Pattern` are identifiers, not
  keywords.
- Active and future-reserved keywords cannot be used as rule IDs, path capture names, or
  user-defined metavariable names. The predefined `$program`, `$document`, and `$filename`
  metavariables are exempt; `$program` is valid even though `program` is an active keyword. Keywords
  are accepted as UAST field names and built-in named-argument keys, where they are contextual
  identifiers. Contextual-only identifiers (`file`, `entries`, `raw`, `language`, `test`, `forbid`,
  `allow`, `from`, `to`, `support`, `source`, `output`, and other test-file identifiers) are not
  reserved keywords and remain usable as ordinary identifiers, though using them as user identifiers
  is discouraged. `dependencies` is an active keyword and is reserved like other active keywords.
- `fix` remains reserved for future fix declarations. Test files use `output` for expected fixed
  output; test-file entries are contextual identifiers and are not added to the reserved list.
- Rule IDs use snake_case and should match the file name without the `.bantay` extension.
- UAST node kinds, field names, capture names, language IDs, and profile IDs are generally
  identifiers rather than keywords, with two exceptions: `program` is both an active keyword and the
  code-root UAST kind/root pattern, and field names and named-argument keys accept keyword spellings
  because those positions are contextual. Capture names and user-defined metavariable names follow
  the reserved-keyword restriction above (see
  [UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST) and
  [File conventions](https://github.com/karlrobeck/bantay/wiki/Language-File-Conventions)).
- New keywords require a specification update here and in
  [Tokens](https://github.com/karlrobeck/bantay/wiki/Reference-Tokens) before implementation.
