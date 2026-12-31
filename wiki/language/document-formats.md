# Document formats

bantay v0.1.0 supports structured data and markup documents in addition to source code. Document
rules use the **Document UAST** and two selector dialects:

- **Data family** — `json`, `yaml`, `toml` — uses `jp"..."` JSONPath selectors.
- **Markup family** — `xml`, `html` — uses `xp"..."` XPath selectors.

Document rules are **diagnostics only** in v0.1.0: `=>` and `fix_kind` are validation errors.
Schema validation is not bundled; see
[Profiles](https://github.com/karlrobeck/bantay/wiki/Language-Profiles) for wiring local JSON
Schema files with `schema(...)` or `[[schemas]]`. The node catalogue is in
[UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST).

## Language IDs and files

| Language ID | Family | File extensions | Parser |
| --- | --- | --- | --- |
| `json` | data | `.json` | Strict JSON (no comments or trailing commas) |
| `yaml` | data | `.yaml`, `.yml` | YAML 1.2 core semantics with anchors, aliases, merge keys, tags, and multi-document streams |
| `toml` | data | `.toml` | TOML 1.0.0 (tables, arrays of tables, inline tables, dotted keys, dates/times) |
| `xml` | markup | `.xml`, `.svg`, `.xhtml`, `.xsd`, `.xsl`, `.xslt` | XML 1.0 with namespaces |
| `html` | markup | `.html`, `.htm` | HTML5 tree construction (implied elements, void elements, raw text) |

A pattern rule targets languages from one family only. Mixing code, data, and markup language IDs in
one rule's `languages` is a validation error. `files` and `layout` rules are language-agnostic.

## Data formats matrix

Data documents lower to `document(body = list<root value>)`; the data nodes `mapping`, `entry`,
`sequence`, `scalar`, and `alias` are defined in
[UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST#data-nodes).

| Construct / syntax | JSON | YAML | TOML | Document UAST | Notes |
| --- | --- | --- | --- | --- | --- |
| Document root | One root value (object, array, or scalar) | One root value per document in a `---` stream | Root table | `document` with `body` list | JSON/TOML have one root value; YAML may have several |
| Object / mapping | `{ "key": value }` | Block or flow mapping (`key: value`, `{ key: value }`) | `[table]` header or inline table `{ key = value }` | `mapping(entries)` | Source order preserved |
| Key/value member | `"key": value` | `key: value` | `key = value` | `entry(key, value)` | `key` is always a `scalar` |
| Array / sequence | `[a, b]` | Block (`- a`) or flow (`[a, b]`) sequence | Array `[a, b]` / array of tables `[[items]]` | `sequence(items)` | Arrays of tables become a sequence of mappings in the data view |
| Key syntax | Double-quoted string | Plain, single-quoted, double-quoted, or complex key | Bare, quoted, or dotted key | `entry.key` scalar | TOML dotted keys (`a.b = 1`) nest mappings in the data view; raw tree keeps written keys |
| String scalar | `"text"` with JSON escapes | Plain, single/double-quoted, block (`\|`, `>`) | Basic `"..."`, literal `'...'`, multiline `"""..."""` / `'''...'''` | `scalar(kind = "string", value, raw)` | `value` is decoded; `raw` is source spelling |
| Integer / float | `1`, `-1`, `1.5`, `1e3` | `1`, `1.5`, `.inf`, `.nan` | `1`, `0x1f`, `1_000`, `1.5`, `inf`, `nan` | `scalar(kind = "integer" \| "float", value, raw)` | `value` is the literal text; YAML/TOML bases and underscores stay in `raw` |
| Boolean | `true`, `false` | `true`, `false` (YAML 1.2 core; `yes`/`on` are strings) | `true`, `false` | `scalar(kind = "boolean")` | YAML 1.2 semantics avoid YAML 1.1 boolean guessing |
| Null | `null` | `null`, `~`, or empty value | — (TOML has no null) | `scalar(kind = "null")` | JSON/YAML only |
| Date/time | — | Timestamp scalars (`2026-01-02`, `2026-01-02T03:04:05Z`) | Offset/local date-times, local date, local time | `scalar(kind = "date" \| "time" \| "datetime")` | TOML has the full set; YAML timestamps lower to `datetime` or `date` |
| Comment | — (strict JSON rejects comments) | `# ...` | `# ...` | `comment` in `document.comments` | Not in the data view |
| Anchor / alias | — | `&anchor value`, `*alias` | — | `anchor` field on the anchored node; `alias(name)` node for aliases | Raw tree keeps aliases; data view expands them |
| Merge key | — | `<<: *anchor` or `<<: [*a, *b]` | — | `entry(key = scalar("<<"), value = alias/sequence)` | Data view merges; explicit keys win over merged keys |
| Tag | — | `!!str 1`, `!custom value` | — | `tag` field on the value node | Standard tags resolve scalar kinds; unknown tags stay in `tag` |
| Multi-document stream | — | `---` separators | — | One root value per document in `document.body` | Top-level document patterns and selectors evaluate per document |
| Duplicate keys | Preserved in raw tree; parse diagnostic; still evaluated | Preserved in raw tree; parse diagnostic; still evaluated | Parse error (TOML forbids duplicates) | Multiple `entry` nodes in raw tree | JSON/YAML data view uses last-wins lookup; TOML document is skipped |
| `$ref` mapping | `{ "$ref": "..." }` | `$ref: ...` | `$ref = "..."` | Plain `mapping` in raw tree | Resolved in data view only when `resolve_refs = true` |
| Syntax error | Parse diagnostic | Parse diagnostic | Parse diagnostic | — | Malformed documents are skipped by pattern rules |

Example TOML rule:

```bantay
rule toml_package_name {
  level = "warn",
  description = "TOML packages declare a name.",
  languages = [toml],
  pattern jp"$.package" as $package where {
    ! $package <: jp"$.name",
    register_diagnostic(span = $package, message = "Add package.name.")
  }
}
```

## Markup formats matrix

Markup documents lower to `document` with `element`, `attribute`, `text`, `comment`,
`processing_instruction`, and `doctype` nodes, defined in
[UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST#markup-nodes). XML and HTML share
these nodes but use different parsers: **HTML is not XML**.

| Construct / syntax | XML | HTML | Document UAST | Notes |
| --- | --- | --- | --- | --- |
| Document root | Optional prolog, doctype, root element | Doctype, implied `html` with `head` and `body` | `document` | Markup rules match the `document` node as subject |
| Element | `<name>...</name>`, `<name/>` | `<name>...</name>`, void elements without end tags | `element(name, local_name, namespace, attributes, children, implied, void)` | `implied = true` for parser-inserted HTML elements |
| Empty / void elements | `<br/>` is a normal empty element | `br`, `img`, `input`, `meta`, `link`, etc. are void (`void = true`) | `element` with empty children | Closing a void element or self-closing a non-void element is an HTML parse error |
| Optional / implied tags | End tags required; well-formedness error otherwise | `html`, `head`, `body`, `p`, `li`, `td`, etc. may be omitted; parser inserts them | `element(implied = true)` | XPath sees the parsed tree with implied elements |
| Case sensitivity | Case-sensitive names | Tag and attribute names lowercased | `name`, `local_name` | HTML `name` is the parser-normalized (lowercase) name |
| Attribute | `name="value"` (quoted) | `name="value"`, `name='value'`, valueless `disabled` | `attribute(name, local_name, namespace, value)` | `value` is a `text` node or `null` for valueless HTML attributes |
| Namespace / prefix | `xmlns`, `xmlns:p`, `<p:name>` | Namespaces only in foreign content | `element.namespace`, `attribute.namespace`, `local_name` | Raw qualified names stay in `name`; prefixes resolve against in-scope declarations |
| Text | Character data, entity references | Text, character references | `text(kind = "text", text, raw)` | `text` decoded; `raw` keeps entity source spelling |
| CDATA | `<![CDATA[...]]>` | Not recognized (parsed as bogus comment) | `text(kind = "cdata")` | XML only |
| Raw-text elements | — | `script`, `style` content is not markup | `text(kind = "raw_text")` | HTML only |
| Comment | `<!-- ... -->` | `<!-- ... -->` | `comment` node | Also listed in `document.comments` |
| Processing instruction | `<?target data?>` | Bogus comment | `processing_instruction(target, data)` | XML only |
| Doctype | `<!DOCTYPE ...>` | `<!DOCTYPE html>` | `doctype(text)` | Raw doctype text |
| Parse errors | Well-formedness errors, unclosed tags, duplicate attributes | Parser recovery, duplicate attributes, invalid nesting | Parse diagnostics at offending spans | Malformed markup is skipped by pattern rules |

Example XML rule:

```bantay
rule xml_service_requires_name {
  level = "warn",
  description = "Services declare a name.",
  languages = [xml],
  pattern xp"//service[not(@name)]" as $service where {
    register_diagnostic(span = $service, message = "Add a name attribute to <service>.")
  }
}
```

Example HTML rule:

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

## Data view and resolution

Selectors (`jp"..."`) evaluate the **data view**, while UAST node patterns and XPath evaluate the
**raw tree**. The difference matters for YAML and TOML.

- **YAML anchors and aliases.** The raw tree has `anchor` fields and `alias(name)` nodes. The data
  view expands aliases to copies of the anchored node.
- **YAML merge keys.** A `<<` entry with an alias (or sequence of aliases) merges the referenced
  mapping's entries into the receiving mapping. Explicit keys in the receiver override merged keys;
  earlier aliases in a sequence take precedence over later ones.
- **YAML scalar resolution.** Follows YAML 1.2 core schema semantics: `true`/`false` are booleans,
  `null`/`~`/empty are null, numeric forms become integer/float, and `yes`/`no`/`on`/`off` stay
  strings. Standard tags (`!!str`, `!!int`, etc.) override resolution.
- **YAML multi-document files.** Each document is a separate data subject. A top-level selector or
  node pattern runs once per document; diagnostics report spans inside that document. `$document`
  refers to the file-level `document` node whose `body` holds all document root values.
- **TOML normalization.** Tables, inline tables, and dotted keys become nested `mapping` nodes;
  arrays of tables become `sequence` nodes of `mapping` in the data view. Raw UAST keeps the written
  table/key structure and `native_kind`.
- **Duplicate keys.** Preserved as separate `entry` nodes in the raw tree. JSON and YAML duplicate
  keys produce parse diagnostics but the document is still evaluated; the data view resolves member
  lookup with last-wins semantics. TOML forbids duplicate keys, so a TOML duplicate is a syntax
  error and the document is skipped by pattern rules.
- **`$ref` resolution.** Off by default. With `resolve_refs = true`, a `mapping` whose only entry
  has key `"$ref"` and a string value is resolved in the data view:
  - `#/json/pointer` resolves against the current document root (RFC 6901 JSON Pointer);
  - `relative/path.json#/pointer` resolves a repository-relative file (the fragment is optional);
  - schemes (`http:`, `https:`, etc.), absolute paths, and paths escaping the repository root are
    resolution errors;
  - cycles are detected, reported once, and the unresolved mapping is left as written;
  - raw node patterns (and `$document`) still see the original `$ref` mapping.
- **Schema validation.** `schema(...)` validates the selected data-view value; `[[schemas]]` validates
  each document of a matching file. See
  [Profiles](https://github.com/karlrobeck/bantay/wiki/Language-Profiles).

## JSONPath selectors (`jp"..."`)

`jp"..."` selectors use RFC 9535 JSONPath semantics plus a small, closed set of key extensions.
Selector bodies are single-line; only `\"` is recognized by the DSL lexer as an escape, so prefer
single-quoted strings inside selector bodies.

### RFC 9535 base

| Feature | Example | Meaning |
| --- | --- | --- |
| Root / current | `$`, `@` | Query root (current subject); `@` is the current node in filters |
| Child | `$.info.title`, `$['info']['title']` | Member or index selection |
| Descendant | `$..containers[*]` | Recursive descent |
| Wildcard | `$.services.*` | All children of an object or array |
| Index / slice | `$.servers[0]`, `$.tags[1:3]` | Array element or slice |
| Union | `$['get','post']`, `$.items[0,1]` | Multiple selectors in one bracket |
| Filter | `$.paths.*[?@.operationId]`, `$[?@.price < 10]` | Select children satisfying a filter expression |
| Functions | `match(@.name, '^[a-z]+$')`, `search(...)`, `length(...)`, `count(...)`, `value(...)` | RFC 9535 function extensions usable in filters |

### Key extensions

| Extension | Example | Meaning |
| --- | --- | --- |
| `~` property-name selector | `jp"$.paths.*~"` | Returns key nodes (scalar nodes with the key's span) instead of values |
| `@property` (alias `@key`) | `jp"$.paths.*[?(@property == 'get')]"` | In a filter, the current member name (or array index as text) |
| `@path` | `jp"$..*[?(@path == \"$['info']['title']\")]"` | Normalized JSONPath of the current node |

Out of scope for v0.1.0: parent selector `^`, JSONPath Plus type selectors (`@string()`, etc.),
sandbox/custom functions, and script expressions. Unsupported syntax is a rule validation error.

### Evaluation

- **Subject.** At top level the subject is the document subject (each YAML document root value, or
  the single root value for JSON/TOML). Inside `$x <: jp"..."` the subject is `$x`; `$` refers to
  `$x`.
- **Matches.** Selected nodes are returned in document order as UAST nodes with spans. `as $x`
  binds each node in turn; a selector that matches nothing does not match.
- **Keys.** `~` returns scalar key nodes whose `value`/`raw` is the key text and whose span covers
  the key.
- **Missing members.** Select the parent and negate a child selector:
  `! $operation <: jp"$.summary"`.
- **Data view.** Selectors read the resolved data view (anchors/merge keys expanded, TOML normalized,
  `$ref` resolved only with `resolve_refs = true`).

Example: every Compose service must declare an image:

```bantay
rule compose_services_require_image {
  level = "warn",
  description = "Every Compose service declares an image.",
  profile = compose,
  languages = [yaml],
  pattern jp"$.services.*" as $service where {
    ! $service <: jp"$.image",
    register_diagnostic(span = $service, message = "Add an image to this service.")
  }
}
```

## XPath selectors (`xp"..."`)

`xp"..."` selectors use an XPath 1.0 subset over the XML or HTML tree. The context node is the
selector subject: the `document` node at top level, or `$x` inside `$x <: xp"..."`.

- **Axes:** child (default), descendant (`//`), descendant-or-self, parent (`..`), ancestor,
  ancestor-or-self, self (`.`), attribute (`@`), following-sibling, preceding-sibling.
- **Node tests:** element names (`service`, `p:service`), `*`, `@name`, `@*`, `text()`,
  `comment()`, `processing-instruction()`, `node()`.
- **Predicates and operators:** `[expr]`, `and`, `or`, `not()`-style boolean logic, `=`, `!=`, `<`,
  `<=`, `>`, `>=`, `+`, `-`, `*`, `div`, `mod`, `|`.
- **Functions:** `string`, `string-length`, `contains`, `starts-with`, `substring`,
  `substring-before`, `substring-after`, `normalize-space`, `concat`, `translate`, `not`, `count`,
  `name`, `local-name`, `position`, `last`, `boolean`, `number`, `true`, `false`.
- Not supported in v0.1.0: XPath 2.0/3.x features, variables, extension functions, and CSS
  selectors.

**Namespaces and HTML.** In XML, namespace prefixes in XPath resolve against in-scope namespace
declarations on the document; use `local-name()` to match on local names. In HTML, tag and attribute
names are lowercased and the HTML5 parser's implied elements are present, so `//img[not(@alt)]`
matches images anywhere in the parsed tree. XPath attribute results are `attribute` UAST nodes with
spans; text and comment results are `text` and `comment` nodes.

## Limitations in v0.1.0

- Document rules report diagnostics only; there are no `=>` rewrites or fixes.
- No bundled schemas or rule libraries: wire JSON Schemas through `schema(...)` or `[[schemas]]`
  (see [Profiles](https://github.com/karlrobeck/bantay/wiki/Language-Profiles)).
- No remote schema or `$ref` fetching: all schema and reference files must live in the repository.
- JSON is strict; JSONC/YAML-style comments and trailing commas are parse errors.
- YAML uses YAML 1.2 core scalar semantics; the YAML 1.1 boolean `yes`/`no`/`on`/`off` forms are
  strings. Merge keys (`<<`) are supported as a data-view extension.
- TOML has no null value; YAML complex keys lower to `unknown`.
- HTML is parsed with HTML5 tree construction, not XML; the parsed tree (implied elements, raw text,
  lowercased names) is what XPath sees. XML strictness is not applied to HTML.
- CSS selectors and XSD/RELAX NG/Schematron validation are future work.
- `[[schemas]]` applies to JSON/YAML/TOML files; markup validation requires rule-level XPath/node
  patterns in v0.1.0.

See [Patterns](https://github.com/karlrobeck/bantay/wiki/Language-Patterns) for selector usage with
node patterns and conditions, [Profiles](https://github.com/karlrobeck/bantay/wiki/Language-Profiles)
for profile detection and schema wiring, and the examples:
[OpenAPI](https://github.com/karlrobeck/bantay/wiki/Examples-OpenAPI),
[Kubernetes and Compose](https://github.com/karlrobeck/bantay/wiki/Examples-Kubernetes-Compose),
[Data and markup](https://github.com/karlrobeck/bantay/wiki/Examples-Data-Markup).
