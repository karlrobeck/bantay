# Syntax

This page is the normative grammar and evaluation model for `.bantay` rule files and
`*.test.bantay` test files in v0.1.0.
Lexical tokens are defined in [Tokens](https://github.com/karlrobeck/bantay/wiki/Reference-Tokens);
reserved words are listed in [Keywords](https://github.com/karlrobeck/bantay/wiki/Reference-Keywords).
Path pattern details live in
[File conventions](https://github.com/karlrobeck/bantay/wiki/Language-File-Conventions); selector
semantics live in
[Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats) and
profiles/schema wiring live in
[Profiles](https://github.com/karlrobeck/bantay/wiki/Language-Profiles).

## Files and comments

- A `.bantay` rule file is UTF-8 with LF line endings and contains **exactly one** `rule` declaration.
- A `*.test.bantay` test file is UTF-8 with LF line endings and contains **exactly one** contextual
  `test <rule_id> { ... }` declaration. Test files are parsed only by `bantay test` and are not rule
  files; see [Test files](#test-files) and
  [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing).
- Whitespace and newlines are insignificant; tokens are separated by whitespace or delimiters where
  required.
- Line comments start with `//` and run to the end of the line. Block comments are `/* ... */` and
  do not nest. `///` is an ordinary line comment in the DSL (it has no doc-comment meaning).
- Trailing commas are allowed in `[...]` lists, `{...}` item lists, argument lists, and after the
  rule body. A trailing comma is only accepted after at least one item; a lone `,` in an otherwise
  empty list or block is a syntax error.

## Rule structure

```ebnf
rule_file      ::= rule_decl EOF ;

rule_decl      ::= "rule" IDENT "{" (meta_entry ",")* rule_binding ","? "}" ;

meta_entry     ::= "title" "=" STRING
                 | "description" "=" STRING
                 | "level" "=" STRING
                 | "languages" "=" "[" (language_id ("," language_id)* ","?)? "]"
                 | "tags" "=" "[" (STRING ("," STRING)* ","?)? "]"
                 | "profile" "=" profile_id
                 | "resolve_refs" "=" BOOL ;

rule_binding   ::= "pattern" pattern
                 | "files" PATH_PATTERN "where" "{" conditions "}"
                 | "layout" "{" layout_items "}"
                 | "dependencies" "{" dependency_items "}" ;

layout_items   ::= layout_item ("," layout_item)* ","? ;
layout_item    ::= "require" PATH_PATTERN ("message" "=" STRING)? ;

dependency_items ::= dependency_item ("," dependency_item)* ","? ;
dependency_item  ::= "forbid" "from" PATH_PATTERN "to" PATH_PATTERN ("message" "=" STRING)?
                   | "allow" "from" PATH_PATTERN "to" PATH_PATTERN ;
```

- `rule` is followed by the rule ID (`IDENT`), conventionally snake_case and equal to the file name
  without `.bantay`.
- Each `meta_entry` must be followed by a comma. Entries may be omitted; metadata may appear in any
  order before the single rule body.
- A rule has **exactly one** body: `pattern`, `files`, `layout`, or `dependencies`.
- `dependencies` is a code-family dependency-boundary body. It requires at least one `forbid`
  clause, accepts optional `allow` exemptions, and rejects captures in `from`/`to`; see
  [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies#rule-body).
- `language_id` is one of the eight supported language IDs: `rust`, `typescript`, `javascript`,
  `json`, `yaml`, `toml`, `xml`, `html`.
- `profile_id` is one of `openapi`, `json_schema`, `compose`, or `kubernetes`. Language and profile
  identifiers are validated contextually; unknown identifiers are an error.

### Metadata

| Key | Type | Default | Applies to | Meaning |
| --- | --- | --- | --- | --- |
| `title` | string | rule ID | all rules | Human-readable rule name |
| `description` | string | empty | all rules | Longer explanation of what the rule enforces |
| `level` | string | `"warn"` | all rules | Default diagnostic level: `"error"`, `"warn"`, `"info"`, `"hint"`, or `"off"` |
| `languages` | list of language IDs | config `languages` (all eight), or all three code languages for `dependencies` | `pattern` and `dependencies` rules | Target languages; pattern effective languages must belong to one family; `dependencies` accepts only code language IDs |
| `tags` | list of strings | `[]` | all rules | Labels for organizing rules |
| `profile` | profile ID | none | data-family `pattern` rules only | Restricts the rule to documents detected as that profile |
| `resolve_refs` | boolean | `false` | data-family `pattern` rules only | Resolves `$ref` mappings in the selector data view |

`level = "off"` disables the rule; it is normally set in `bantay.toml` rather than in the rule file.
`languages`, `profile`, and `resolve_refs` are invalid on `files` and `layout` rules. File conventions
and layout rules are language-agnostic and select paths with path patterns. A `pattern` rule's
non-empty effective languages must belong to a single family; `profile` and `resolve_refs` are
invalid on code-family and markup-family rules. On `dependencies` rules, `profile` and `resolve_refs`
are invalid unconditionally, `languages` may contain only `rust`, `typescript`, and `javascript`, and
`where`/conditions, `register_diagnostic`, `=>`, and `fix_kind` are invalid. Dependency diagnostics are
automatic; see [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies).

## Pattern grammar

```ebnf
pattern        ::= rewrite ;
rewrite        ::= postfix ("=>" (snippet | METAVAR | "."))? ;
postfix        ::= primary ( "as" METAVAR
                          | "where" "{" conditions "}"
                          | "limit" INT )* ;

primary        ::= "not" primary
                 | "maybe" primary
                 | "contains" primary
                 | "within" primary
                 | "after" primary
                 | "before" primary
                 | ( "and" | "or" ) "{" (pattern ("," pattern)* ","?)? "}"
                 | ( "any" | "some" | "every" ) "{" pattern "}"
                 | "if" "(" condition ")" primary ("else" primary)?
                 | "bubble" ("(" METAVAR ("," METAVAR)* ")")? "{" pattern "}"
                 | "sequential" "{" (pattern ("," pattern)* ","?)? "}"
                 | "range" "(" named_args ")"
                 | "program" "(" (field ("," field)* ","?)? ")"
                 | node_pattern
                 | schema_pattern
                 | snippet
                 | PATH_PATTERN
                 | JSONPATH
                 | XPATH
                 | regex_pattern
                 | STRING
                 | NUMBER
                 | "-" NUMBER
                 | BOOL
                 | "null"
                 | METAVAR
                 | ANON_METAVAR
                 | SPREAD_METAVAR
                 | "."
                 | list_pattern
                 | "(" pattern ")" ;

node_pattern   ::= IDENT "(" (field ("," field)* ","?)? ")" ;
field          ::= field_name "=" pattern ;
field_name     ::= IDENT | KEYWORD ;

schema_pattern ::= "schema" "(" named_arg ("," named_arg)* ","? ")" ;
named_arg      ::= arg_name "=" value ;
arg_name       ::= IDENT | KEYWORD ;

snippet        ::= SNIPPET | LANGUAGE_SNIPPET ;
regex_pattern  ::= REGEX ("(" (METAVAR ("," METAVAR)*)? ")")? ;
list_pattern   ::= "[" (pattern ("," pattern)* ","?)? "]" ;
list_literal   ::= "[" (value ("," value)* ","?)? "]" ;

value          ::= STRING | NUMBER | "-" NUMBER | BOOL | "null" | METAVAR
                 | PATH_PATTERN | list_literal
                 | value "[" ("-")? INT "]" ;
named_args     ::= named_arg ("," named_arg)* ","? ;
```

- `IDENT "(" ... ")"` is a UAST node pattern unless it is a built-in form. The built-in forms are
  `program(...)`, `range(...)`, and `schema(...)`. Node kinds and fields are defined in
  [UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST). `program(...)` is the code root
  node pattern; `document(...)` is an ordinary node pattern for the document root.
- **Field names and named-argument keys are contextual identifiers.** `field_name`, `arg_name`, and
  named-argument keys accept any `IDENT` or `KEYWORD` token, where `KEYWORD` is any active or
  future-reserved keyword from [Keywords](https://github.com/karlrobeck/bantay/wiki/Reference-Keywords).
  UAST field names and built-in argument names are not user-defined identifiers; keyword spellings
  (`pattern`, and so on) and ordinary contextual identifiers (`entries`, `raw`, `language`, `test`,
  `file`, and so on) are accepted in these positions. Active and future-reserved keywords remain
  reserved for user-defined identifiers: rule IDs, path capture names, and user-defined metavariable
  names that match one are validation errors (the predefined `$program`, `$document`, and
  `$filename` metavariables are exempt). Contextual-only words (`file`, `entries`, `raw`, `language`,
  `test`, `forbid`, `allow`, `from`, `to`, `support`, `source`, `output`, and other test-file
  identifiers) are not reserved keywords, but avoid using them as rule IDs. `test` remains
  contextual-only in `*.test.bantay`; `fix` remains reserved for future fix declarations.
- `as` binds a named metavariable only. `$_` and `$...` are patterns (anonymous and spread
  metavariables); they cannot be bound with `as`, assigned, or listed as regex captures.
- `list_pattern` lists may contain any pattern (ordered list pattern); `list_literal` lists in value
  positions contain values only.
- `BOOL` is `true` or `false`; `NUMBER` is an integer or decimal literal; `INT` is its integer
  production. Negative numbers are written `"-" NUMBER` in both pattern and value positions.
- `JSONPATH` (`jp"..."`) is valid only in data-family rules (`json`, `yaml`, `toml`).
- `XPATH` (`xp"..."`) is valid only in markup-family rules (`xml`, `html`).
- `snippet` (backtick or language-tagged) is valid only in code-family rules
  (`rust`, `typescript`, `javascript`).
- `schema(file = p"...", dialect = "...")` is a built-in pattern valid only in data-family rules;
  `file` is required, `dialect` is optional (`"2020-12"`, `"draft-07"`, or `"draft-04"`).
- Rewrite replacements are limited to a snippet (backtick or language-tagged), a metavariable bound
  to a snippet/text, or `.` (delete). A bare backtick replacement is invalid when the rule's
  effective language set has more than one code language. Other replacement forms are invalid.
- `sequential` is allowed only as the top-level pattern.

## Conditions grammar

```ebnf
conditions     ::= condition ("," condition)* ","? ;

condition      ::= "!" condition
                 | "and" "{" conditions "}"
                 | "or" "{" conditions "}"
                 | "if" "(" condition ")" "{" conditions "}" ("else" "{" conditions "}")?
                 | postfix "<:" pattern
                 | METAVAR "=" value
                 | METAVAR "+=" value
                 | METAVAR "=>" (snippet | METAVAR | ".")
                 | diagnostic_call ;

diagnostic_call ::= "register_diagnostic" "(" (named_arg ("," named_arg)* ","?)? ")" ;
```

- `$x <: pattern` matches the value bound to `$x` (or a value expression) against a pattern. String
  patterns compare exact text; regex patterns match the full text; path patterns match normalized
  repository paths and bind `{capture}` names as metavariables; selector literals evaluate relative
  to `$x`.
- `! condition` negates a condition. `and { ... }` requires all conditions; `or { ... }` requires
  any condition. Conditions in a `where` block are separated by commas and must all hold for the
  enclosing pattern to match.
- `$x = value` assigns a value; `$x += value` appends to a list or concatenates a string.
- `$x <: not (p"..." where { ... })` guards a path pattern with conditions on its captures.
- `register_diagnostic(...)` is a built-in **condition** that reports a diagnostic when evaluation
  reaches it. It is not valid in pattern positions.
- `schema(...)` is a built-in **pattern**, used on the right of `<:` (for example
  `! $node <: schema(file = p"schemas/app.schema.json")`), not as a bare condition.

## Evaluation semantics

### Language families and effective languages

A `pattern` rule's family is determined by its effective languages; when the effective language set
is non-empty, all of its languages belong to exactly one family:

| Family | Languages | Allowed primitives |
| --- | --- | --- |
| code | `rust`, `typescript`, `javascript` | snippets, UAST node patterns, fixes (`=>`, `fix_kind`) |
| data | `json`, `yaml`, `toml` | `jp"..."` selectors, node patterns, `schema(...)`, `profile`, `resolve_refs` |
| markup | `xml`, `html` | `xp"..."` selectors, node patterns |

- If the rule declares `languages`, the effective languages are those declared languages intersected
  with config `languages`. Without `languages` metadata, config `languages` is used (default: all
  eight supported languages).
- If `profile` is present, the rule is a data-family rule. When the rule omits `languages`, the
  effective languages are the profile's compatible languages intersected with config `languages`.
  When the rule declares `languages`, every declared language must be compatible with the profile
  (otherwise a validation error), and the effective languages are the declared languages intersected
  with config `languages`.
- If the effective language set is empty, the rule is skipped. This is not an error. Structural and
  metadata validation still run, but family-specific and snippet-language checks are applied only
  when the effective set is non-empty.
- When the effective language set is non-empty, every effective language must belong to the same
  family. Mixing languages from different families is a validation error; rules that omit `languages`
  therefore require a configuration restricted to one family (or a `profile`).
- When the effective language set is non-empty, selectors, snippets, schema predicates, profiles,
  and fixes are validated against the rule family as described above. `level = "off"` rules still
  undergo validation.
- `dependencies` rules are code-family only. Declared `languages` may contain only `rust`,
  `typescript`, and `javascript`; `languages = []` is allowed. Without `languages`, the
  declared-or-default set is all three code languages. Effective languages are that set intersected
  with config `languages`; an empty effective set skips the rule. `profile` and `resolve_refs` are
  validation errors unconditionally on `dependencies`.

### Code rules (`pattern`, code family)

- **Snippets.** Rules with an empty effective language set are skipped. Otherwise a **bare backtick
  snippet** is valid only when the effective language set contains exactly one code language. Rules
  targeting several effective code languages must use language-tagged snippets (`typescript"..."`)
  and/or UAST node patterns. A language-tagged snippet matches only files of its tagged language;
  its language must be in the effective language set. Snippets are not valid in data or markup
  rules.
- **Matching.** The top-level pattern is tested against every UAST node of the file in top-down,
  source order. A match succeeds when the pattern matches and all `where` conditions hold. Use
  `program(...)` or `contains`/`within` when a pattern must match the whole file or a relationship
  between nodes.
- **Diagnostics.** `register_diagnostic(span = <node>, message = "...", severity = "...", fix_kind = "...")`
  requires `span` (a metavariable bound to a UAST node) and `message`. `severity` defaults to the
  rule's effective level. A code rule must contain at least one `register_diagnostic` call; matches
  without a diagnostic report nothing.
- **Fixes.** `=>` rewrites the matched source span with the replacement snippet (or a metavariable
  bound to a snippet/text). `=> .` deletes the matched span. `fix_kind` (`"safe"` or `"unsafe"`,
  default `"unsafe"`) describes the fix's safety. In a single-language rule (one effective code
  language), the replacement may be a bare backtick snippet. In a multi-language rule (more than one
  effective code language), a bare backtick snippet replacement is a validation error; use a
  language-tagged snippet, a metavariable bound to a snippet/text, or `.` (delete). A
  language-tagged replacement applies only when the file's language matches the tag; the recommended
  form is one language arm per target language (see
  [Rules](https://github.com/karlrobeck/bantay/wiki/Language-Rules)).
- **Scoping.** Metavariables are scoped to the whole rule. A metavariable retains its first binding;
  reusing it requires the same value. `bubble { ... }` creates a fresh scope, and
  `bubble($x, ...) { ... }` lets listed metavariables keep their outer bindings. Captures from path
  patterns are bound the same way. Names beginning with `$bantay_` are reserved.
- **Predefined metavariables.** `$program` is the file's root `program` node. `$filename` is the
  file's repository-relative POSIX path (a path value). `$document` is not available in code rules.
- **Modifiers.** `limit N` caps matches of the preceding pattern to the first `N` matches per file.
  `range(start_line = 1, end_line = 3, start_column = 1, end_column = 1)` matches nodes
  intersecting the given 1-based line/column range. `sequential { ... }` is allowed only as the
  top-level pattern and applies its steps in order.

### Document rules (`pattern`, data and markup families)

- **Documents.** Data files (JSON, YAML, TOML) and markup files (XML, HTML) lower to the Document
  UAST in [UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST). JSON, YAML, TOML, and
  XML syntax errors report parse diagnostics and skip pattern rules for the affected document.
  HTML is parsed with HTML5 tree construction: parse errors report diagnostics, but rules still
  evaluate the recovered tree.
- **Matching subject.** A document rule's top-level pattern is matched against each **document
  subject**, not against every node:
  - data family: each YAML document root value in `document.body`, or the single root value for
    JSON and TOML;
  - markup family: the file's `document` node.
  Use selectors or `contains`/`within`/node fields to reach nested nodes. `$document` is the file's
  root `document` node; `$filename` is the file path. `$program` is not available in document rules.
- **Selectors.** `jp"..."` and `xp"..."` are patterns. At top level the selector subject is the
  document subject; inside `$x <: jp"..."` or `$x <: xp"..."` the subject is `$x`. A selector
  matches each selected UAST node in document order; `as $x` binds each selected node in turn. A
  selector that selects nothing does not match (use `! $parent <: jp"..."` to report missing
  members). JSONPath `$` refers to the subject root; XPath evaluates with the subject as context
  node. Full dialect rules are in
  [Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats).
- **Data view and raw nodes.** Selectors traverse the data view: YAML anchors/aliases/merge keys
  are expanded and TOML tables/dotted keys are normalized into `mapping`/`sequence`/`scalar`.
  Selector results are UAST nodes with spans. When a data-view node is backed by a raw UAST node,
  the selector binds that raw node and node patterns and conditions on it inspect its raw fields
  (aliases, `<<`, duplicate entries, and `$ref` mappings remain visible; a resolved
  alias/merge/`$ref` value binds the target's raw backing node, or a synthesized TOML node when the
  target is synthesized). TOML normalization can synthesize nodes with
  no direct raw counterpart (intermediate dotted-key mappings and the array-of-tables sequence
  wrapper); those bind as synthesized data-view nodes whose spans cover the contributing source, and
  node patterns inspect their synthesized fields. `$document` and top-level node patterns operate on
  the raw tree. When `resolve_refs = true`, `$ref` mappings are resolved in the data view (internal
  JSON Pointer and repo-relative file references; external/remote refs and escapes outside the
  repository root are errors; cycles are reported and left unresolved).
- **Profiles.** `profile = <id>` restricts the rule to documents detected as that profile on a
  per-document basis (YAML multi-document files are tested per document). Profiles only detect and
  gate; they do not bundle schemas or rules. Detection rules and compatible languages are in
  [Profiles](https://github.com/karlrobeck/bantay/wiki/Language-Profiles).
- **Diagnostics.** Document rules report with `register_diagnostic(span = <node>, message = "...",
  severity = "...")`. `span` must be a metavariable bound to a document UAST node (including
  selector results, synthesized TOML normalization nodes, `document`, `element`, `attribute`,
  `scalar`, `~` key nodes, etc.). A document rule must contain at least one
  `register_diagnostic` call.
- **Schema predicate.** `schema(file = p"...", dialect = "...")` matches a data node when it
  validates against the repository-local JSON Schema file. `file` is required; `dialect` is
  `"2020-12"`, `"draft-07"`, or `"draft-04"` and defaults to the schema's `$schema` dialect, else
  `"2020-12"`. Schema `$ref`s resolve relative to the schema file within the repository root;
  remote schema references are invalid. The predicate reports nothing by itself: negate it in a
  condition and register a diagnostic. It is valid only in data-family rules and pattern positions.
- **No fixes.** Document rules are **diagnostics only** in v0.1.0: `=>` and `fix_kind` are invalid
  in data- and markup-family rules.

### File rules (`files`)

- `files <path-pattern> where { conditions }` evaluates each selected repository **file** whose
  repository-relative path matches the selector. Directories are not selected; use `layout` for
  directory requirements.
- Conditions are evaluated in order. The rule reports when all conditions hold, so violations are
  normally expressed with a negated condition (`! $filename <: ...` or
  `$filename <: not (p"..." where { ... })`) followed by `register_diagnostic(path = ..., message = ...)`.
- `register_diagnostic` in file rules requires `path` (a path value: `$filename` or a `p"..."` path
  literal) and `message`; `span` is invalid. `severity` defaults to the rule's effective level.
- File rules are **diagnostics only** in v0.1.0: `fix_kind` and `=>` are invalid here.
- `languages`, `profile`, and `resolve_refs` metadata are invalid on file rules.

### Layout rules (`layout`)

- `layout { require <path-pattern> (message = "...")?, ... }` runs once per repository.
- Each `require` succeeds when at least one repository entry (file or directory) matches the path
  pattern. An unmatched `require` reports a diagnostic with the rule's effective level and that
  item's `message` (or `description` when omitted). Layout rules have no `where` block and never call
  `register_diagnostic`.
- `require` accepts globs and alternations but **not** captures; captures in a `require` pattern are
  a validation error. Capturing patterns are for `files` selectors and conditions.
- Diagnostics for concrete required paths target that path. Requirements using wildcards are
  repository-level diagnostics.
- `languages`, `profile`, and `resolve_refs` metadata are invalid on layout rules.

### Dependency rules (`dependencies`)

- A `dependencies` rule runs over selected code files in its effective languages. It resolves static
  import/export edges and checks each edge against `forbid` and `allow` clauses.
- `from p"..."` matches the importing file's final repository-relative path; `to p"..."` matches the
  resolved target file's final repository-relative path. Both use globs and alternations only;
  captures are validation errors.
- All `allow` clauses are evaluated first: any matching `allow` suppresses the edge regardless of
  declaration order. Otherwise the first matching `forbid` clause in declaration order supplies the
  message (or the rule `description`, or a synthesized default).
- One diagnostic is emitted per violating resolved target edge per rule at the full
  `import_statement`/`export_statement`/Rust `use` node span. Diagnostic severity is the rule's
  effective level. `dependencies` rules are diagnostics-only: no `where`, `register_diagnostic`, `=>`,
  or `fix_kind`.
- Engine-scoped resolution diagnostics report unresolved repository-local imports, unmatched
  repository-like prefixes (`@/` or `~/`), escaping/invalid paths, unsupported query/hash
  specifiers, and ambiguous Rust modules once per statement node per run with severity `"error"`;
  they are not suppressed by `allow` or rule `level = "off"`. Resolution, aliases, Rust lowering,
  and limits are specified in
  [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies).

## Test files

Test files use `*.test.bantay` and are parsed only by `bantay test`. They contain one contextual
`test <rule_id> { ... }` declaration; `test` is not an active keyword and existing identifiers named
`test` remain valid. The expected-fix assertion field is `output`; `fix` remains reserved.

```ebnf
test_file            ::= test_decl EOF ;

test_decl            ::= "test" IDENT "{" (test_case ("," test_case)* ","?)? "}" ;

test_case            ::= case_kind STRING "{" plain_items? "}"
                       | "parameterized" case_kind STRING "{" parameterized_items "}" ;

case_kind            ::= "valid" | "invalid" ;

plain_items          ::= plain_entry ("," plain_entry)* ","? ;
parameterized_items  ::= parameterized_member ("," parameterized_member)* ","? ;
parameterized_member ::= parameter_source | plain_entry ;
parameter_source     ::= "fixture" "=" concrete_path
                       | parameters_block ;

parameters_block     ::= "parameters" "{" (parameter_row ("," parameter_row)* ","?)? "}" ;
parameter_row        ::= "row" STRING "{" (IDENT "=" scalar_value ("," IDENT "=" scalar_value)* ","?)? "}" ;
scalar_value         ::= STRING | TEXT | NUMBER | "-" NUMBER | BOOL ;

plain_entry          ::= "language" "=" language_id
                       | "path" "=" template_path
                       | "source" "=" template_text
                       | "file" template_path "=" template_text
                       | "file" template_path "from" template_path
                       | "support" "file" template_path "=" template_text
                       | "support" "file" template_path "from" template_path
                       | "entries" "=" "[" (template_path ("," template_path)* ","?)? "]"
                       | "diagnostics" "=" template_int
                       | "diagnostic" "(" diagnostic_args ")"
                       | "output" "=" template_text
                       | "output" "=" "[" (file_output ("," file_output)* ","?)? "]" ;

file_output          ::= "file" template_path "=" template_text ;
diagnostic_args      ::= diagnostic_arg ("," diagnostic_arg)* ","? ;
diagnostic_arg       ::= "message" "=" template_string
                       | "severity" "=" template_string
                       | "path" "=" (template_path | "null")
                       | "start_line" "=" template_int
                       | "start_column" "=" template_int
                       | "end_line" "=" template_int
                       | "end_column" "=" template_int
                       | "fix_kind" "=" template_string ;

template_text        ::= STRING | TEXT | PARAM ;
template_string      ::= STRING | TEXT | PARAM ;
template_path        ::= PATH_PATTERN | PARAM ;
template_int         ::= INT | PARAM ;
concrete_path        ::= PATH_PATTERN ;
```

- `TEXT` is a test-file raw text token using `"""..."""` or `'''...'''` with no escape processing;
  the first newline after the opening delimiter is trimmed, and content cannot contain the matching
  delimiter. `STRING` remains available for single-line fixture/output text. See
  [Tokens](https://github.com/karlrobeck/bantay/wiki/Reference-Tokens).
- `PARAM` is the test-file token `@{name}`; exact `@{name}` placeholders may also appear inside
  `STRING`, `TEXT`, and `PATH_PATTERN` values in parameterized template fields. Write `@@{name}` for
  a literal `@{name}`. Expansion is single-pass after lexing/decoding and before fixture parsing,
  path validation, or assertion matching. The template pass scans only parameterized template
  fields; in parameterized cases, placeholder syntax in `language`, `fixture` paths, names, row
  keys, or row values is not substituted and is a validation error, while identifier/path fields
  also fail their grammar or concrete-path validation. In non-parameterized cases `@` and braces in
  fixture literals are ordinary text. Parameterized templates must reference at least one
  placeholder.
- Every case runs in a hermetic in-memory virtual repository containing only declared target files,
  `support file` entries, and explicitly loaded external fixture files. `pattern` cases use `source`
  plus `path` or one or more target `file` entries; `files` cases require one concrete selector-
  matching `path`; `layout` cases require exact `entries` (no implied parents); `dependencies` cases
  use multi-file target `file` entries. `support file` entries are not evaluated.
- `valid` asserts zero observed diagnostics and no output; `invalid` requires `diagnostics = N`
  (`N >= 1` or a placeholder resolving to an integer >= 1) or one or more ordered `diagnostic(...)`
  entries. `diagnostic(...)` fields are restricted by rule kind; span coordinates are 1-based,
  start-inclusive, end-exclusive. `path = null` asserts repository-level layout diagnostics.
- `output` asserts exact fixed text (single file or per-file map); omitted `output` asserts no rewrite
  is produced. Rewrites apply once in deterministic source order; overlaps fail the case. `output`
  and `fix_kind` are invalid outside code-family `pattern` rules.
- Full semantics, fixture matrices, parameter validation, CLI contract, and test validation errors
  are in [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing).

## Validation errors

Rule files are validated before evaluation. Disabled (`level = "off"`) rules are still validated.
Rules whose effective language set is empty are skipped: structural and metadata validation still
run, while family-specific and snippet-language checks apply only when the effective set is
non-empty. This list, together with the lexical errors in
[Tokens](https://github.com/karlrobeck/bantay/wiki/Reference-Tokens) and the grammar restrictions
above, is exhaustive for rule files in v0.1.0; the validator rejects:

- a file with zero or more than one `rule` declaration, or a duplicate rule ID in a rulebase;
- unknown metadata keys, unknown language or profile identifiers, or wrong metadata/value types;
- more than one rule body, or none;
- `languages`, `profile`, or `resolve_refs` on a `files` or `layout` rule; `profile` or
  `resolve_refs` on a code-family or markup-family `pattern` rule when the effective language set is
  non-empty; `profile`, `resolve_refs`, `where`/conditions, `register_diagnostic`, `=>`, or `fix_kind`
  on a `dependencies` rule; non-code language IDs in `dependencies` `languages`;
- a non-empty effective language set that mixes code, data, and markup families;
- `profile` naming an unknown profile, or declared `languages` incompatible with the profile;
- a `pattern` rule (code, data, or markup) with no `register_diagnostic` call, a `files` rule with
  no `register_diagnostic` call, or a `layout` rule with no `require`;
- with a non-empty effective language set: bare backtick snippets unless the rule is code-family
  with exactly one effective code language, any snippet in a data/markup-family rule, or a
  language-tagged snippet whose language is not in the effective set;
- with a non-empty effective language set: a bare backtick snippet replacement in a multi-language
  (more than one effective code language) rule;
- a rewrite replacement that is not a snippet, a metavariable bound to a snippet/text, or `.`;
- with a non-empty effective language set: `jp"..."` in a non-data rule, `xp"..."` in a non-markup
  rule, or `schema(...)` outside a data-family rule;
- `schema(...)` in a condition position or `register_diagnostic(...)` in a pattern position;
- a `schema(...)` call missing `file`, with unknown arguments, an unsupported dialect, or invalid
  schema path-pattern syntax; during normal rule load, a missing or invalid schema file, a remote
  schema `$ref`, or a schema `$ref` escaping the repository root is also a validation error. Under
  `bantay test`, schema file existence/validity, remote `$ref`, and `$ref` escape checks are deferred
  to each case's virtual repository and fail as validation errors (exit 2); argument, dialect, and
  schema path-pattern syntax checks still run at rule load;
- `sequential` anywhere except the top-level pattern;
- `span` in a file/layout rule, both `span` and `path` on one diagnostic call; layout rules cannot
  call `register_diagnostic` at all;
- with a non-empty effective language set: `path` in a code/data/markup rule;
- a diagnostic call missing `span`/`path` or `message`, with unknown arguments, wrong argument value
  types, a `span` that is not a metavariable bound to a UAST node, a `path` that is not a path value
  (`$filename` or a `p"..."` literal), or an invalid severity/fix_kind value;
- `fix_kind` or `=>` in a file/layout rule, or `=>` in a `layout` block;
- with a non-empty effective language set: `fix_kind` or `=>` in a data/markup-family rule;
- `$program` or `$document` in a file, layout, or `dependencies` rule;
- with a non-empty effective language set: `$program` in a data/markup-family rule or `$document` in
  a code-family rule;
- `$bantay_*` metavariable names;
- an active or future-reserved keyword used as a rule ID, path capture name, or user-defined
  metavariable name (predefined `$program`, `$document`, and `$filename` are exempt; contextual-only
  identifiers such as `file`, `entries`, and `test` are not reserved; keyword spellings are allowed in
  field-name and named-argument positions);
- captures inside a `layout` `require` path pattern or a `dependencies` `forbid`/`allow` `from`/`to`
  path pattern; a `dependencies` body with no `forbid` clause, invalid clause syntax, missing
  `from`/`to`, `message` on `allow`, or a non-string `message`;
- invalid path patterns (empty, absolute, leading or trailing `/`, `.`/`..` segments, duplicate `/`,
  invalid capture names not matching `[a-z_][a-z0-9_]*` or matching a reserved keyword, invalid
  `{a,b}` alternations with empty alternatives or non-literal contents; unknown path-pattern escapes
  are lexical errors);
- invalid selectors (malformed JSONPath/XPath, unsupported JSONPath extensions, invalid XPath subset
  features, undeclared namespace prefixes against the XML document root, or namespace prefixes in
  HTML, which has no namespace declarations);
- a regex capture list whose length differs from the number of capturing groups in the regex;
- unknown keywords, tokens, UAST node kinds, or fields (UAST fields are checked against
  [UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST); unknown fields are rejected even
  when the field name is a contextual identifier spelling).

### Test file validation errors

`bantay test` validates test files, fixture files, and virtual repositories before execution. The
complete test validation contract is in
[Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing#validation-errors); this
list is exhaustive together with the lexical rules in
[Tokens](https://github.com/karlrobeck/bantay/wiki/Reference-Tokens). The validator rejects:

- lexical/template errors: unterminated `TEXT`, invalid `TEXT` delimiter or carriage return, invalid
  `PARAM`/placeholder names, malformed `@{` in parameterized template fields, standalone `PARAM`
  outside `parameterized` cases, reserved keywords as parameter/placeholder names, and
  unserializable values;
- test declaration errors: zero or multiple `test` declarations, empty declarations, duplicate case
  names or post-expansion display names, and unknown target rule IDs;
- fixture-field errors: missing/unknown/forbidden entries by rule kind, duplicate singleton entries
  or file paths, mixing `source` with target `file` entries, mixing target files across families,
  invalid/inconsistent `language` versus path extension, unknown target extensions, `files` candidate
  paths not matching the rule selector, missing/duplicate layout `entries`, and schema files
  referenced by `schema(...)` declared as target `file` entries instead of `support file` entries;
- parameterization errors: `parameterized` cases with both/neither `fixture` and `parameters` or
  duplicate `fixture`/`parameters` sources, non-parameterized cases with `fixture`/`parameters`,
  empty `parameters` blocks/rows, duplicate inline row names/keys, parameterized templates with no
  placeholders, invalid `fixture.json` version/keys/duplicate keys/row names/values/names,
  unknown/missing/unreferenced placeholders, unreferenced defaults, placeholder syntax in prohibited
  fields of parameterized cases, invalid scalar coercion, and unresolved/invalid span or count
  values;
- test-mode language/profile errors: pattern or dependency cases with an empty target-language set;
  target fixture language outside declared `languages` (including `languages = []`); pattern
  effective languages mixing families; profile-incompatible fixture languages or no target fixture
  document detected as the rule's profile; dependency target fixture language not in the code family;
- assertion errors: `valid` with `diagnostic`/`diagnostics`/`output`; `invalid` with neither
  assertion; both `diagnostics` and `diagnostic(...)`; `diagnostics = 0`; empty `diagnostic()` or
  duplicate/unknown arguments; wrong target fields for the rule kind; `fix_kind` outside
  code-family pattern rules; `output` outside code-family pattern rules or with empty/wrong-shape
  output; multi-file pattern diagnostics missing `path` or naming a non-target file; diagnostic
  `path` naming a support file; `output` paths naming non-target or support files; `path = null`
  outside layout; non-concrete/duplicate output paths; and invalid enum values;
- path and placement errors: concrete path constraints, path escapes or symlink escapes, missing,
  unreadable, invalid, or non-UTF-8 fixture/storage/support/schema files, remote schema `$ref`s or
  schema `$ref`s escaping the repository root, rule bodies in test files, test declarations or
  test-only entries in rule files, and `*.test.bantay` files treated as rule files by normal
  discovery.
