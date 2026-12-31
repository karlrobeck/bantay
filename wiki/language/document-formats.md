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
| `yaml` | data | `.yaml`, `.yml` | YAML 1.2 core scalar semantics plus bantay extensions (timestamps, underscore numbers, merge keys); anchors, aliases, tags, and multi-document streams |
| `toml` | data | `.toml` | TOML 1.0.0 (tables, arrays of tables, inline tables, dotted keys, dates/times) |
| `xml` | markup | `.xml`, `.svg`, `.xhtml`, `.xsd`, `.xsl`, `.xslt` | XML 1.0 with namespaces |
| `html` | markup | `.html`, `.htm` | HTML5 tree construction (implied elements, void elements, raw text) |

A pattern rule's non-empty effective language set must come from one family only. Mixing code, data,
and markup language IDs in one rule's effective languages is a validation error. `files` and
`layout` rules are language-agnostic.

## Data formats matrix

Data documents lower to `document(body = list<root value>)`; the data nodes `mapping`, `entry`,
`sequence`, `scalar`, and `alias` are defined in
[UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST#data-nodes).

| Construct / syntax | JSON | YAML | TOML | Document UAST | Notes |
| --- | --- | --- | --- | --- | --- |
| Document root | One root value (object, array, or scalar) | One root value per document in a `---` stream | Root table | `document` with `body` list | JSON/TOML have one root value; YAML may have several |
| Object / mapping | `{ "key": value }` | Block or flow mapping (`key: value`, `{ key: value }`) | `[table]` header or inline table `{ key = value }` | `mapping(entries)` | Source order preserved |
| Key/value member | `"key": value` | `key: value` | `key = value` | `entry(key, value)` | `key` is normally a `scalar`; complex YAML keys lower to `unknown` key nodes |
| Array / sequence | `[a, b]` | Block (`- a`) or flow (`[a, b]`) sequence | Array `[a, b]` / array of tables `[[items]]` | `sequence(items)` | Arrays of tables become a sequence of mappings in the data view |
| Key syntax | Double-quoted string | Plain, single-quoted, double-quoted, complex key (→ `unknown` key node) | Bare, quoted, or dotted key | `entry.key` node | TOML dotted keys (`a.b = 1`) nest mappings in the data view; raw tree keeps written keys |
| String scalar | `"text"` with JSON escapes | Plain, single/double-quoted, block (`\|`, `>`) | Basic `"..."`, literal `'...'`, multiline `"""..."""` / `'''...'''` | `scalar(kind = "string", value, raw)` | `value` is decoded; `raw` is source spelling |
| Integer / float | `1`, `-1`, `1.5`, `1e3` | `1`, `1.5`, `.inf`, `.nan`; underscore forms (`1_000`) as a bantay extension | `1`, `0x1f`, `1_000`, `1.5`, `inf`, `nan` | `scalar(kind = "integer" \| "float", value, raw)` | `value` is the literal text; bases/underscores stay in `raw`; YAML 1.2 core int/float regexes do not include underscores (bantay extension) |
| Boolean | `true`, `false` | `true`, `false` (YAML 1.2 core; `yes`/`no`/`on`/`off` are strings) | `true`, `false` | `scalar(kind = "boolean")` | YAML 1.2 semantics avoid YAML 1.1 boolean guessing |
| Null | `null` | `null`, `~`, or empty value | — (TOML has no null) | `scalar(kind = "null")` | JSON/YAML only |
| Date/time | — | Timestamp scalars (`2026-01-02`, `2026-01-02T03:04:05Z`); bantay extension (YAML 1.1 timestamp type; not in YAML 1.2 core) | Offset/local date-times, local date, local time | `scalar(kind = "date" \| "time" \| "datetime")` | TOML has the full set; YAML timestamps lower to `datetime` or `date` |
| Comment | — (strict JSON rejects comments) | `# ...` | `# ...` | `comment` in `document.comments` | Not in the data view |
| Anchor / alias | — | `&anchor value`, `*alias` | — | `anchor` field on the anchored node; `alias(name)` node for aliases | Raw tree keeps aliases; data view expands them |
| Merge key | — | Plain `<<` (or `!!merge`) with a mapping or sequence of mappings (`<<: *anchor`, `<<: [*a, *b]`); quoted `'<<'` is an ordinary key | — | `entry(key = scalar("<<"), value = alias/mapping/sequence)` | Raw tree keeps the merge entry; data view merges. Explicit receiver keys override merged keys regardless of position; earlier mappings in a sequence override later ones |
| Tag | — | `!!str 1`, `!custom value` | — | `tag` field on the value node | Standard tags resolve scalar kinds; unknown tags stay in `tag` |
| Multi-document stream | — | `---` separators | — | One root value per document in `document.body` | Top-level document patterns and selectors traverse per document |
| Duplicate keys | Preserved in raw tree; parse diagnostic; still evaluated | Preserved in raw tree; parse diagnostic; still evaluated | Parse error (TOML forbids duplicates) | Multiple `entry` nodes in raw tree | JSON/YAML data view uses last-wins lookup; TOML document is skipped |
| `$ref` mapping | `{ "$ref": "..." }` | `$ref: ...` | `"$ref" = "..."` | Plain `mapping` in raw tree | Resolved in data view only when `resolve_refs = true`; TOML `$ref` key must be quoted because `$` is not a bare-key character |
| Syntax error | Parse diagnostic | Parse diagnostic | Parse diagnostic | — | Malformed JSON/YAML/TOML documents are skipped by pattern rules (HTML exception below) |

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
| Document root | Optional prolog, doctype, root element | Doctype, parser-inserted `html` with `head` and `body` when omitted | `document` | Markup rules match the `document` node as subject |
| Element | `<name>...</name>`, `<name/>` | `<name>...</name>`, void elements without end tags, SVG/MathML foreign elements | `element(name, local_name, namespace, attributes, children, implied, void)` | `implied = true` only for parser-inserted elements from omitted start tags; explicit elements whose end tag was omitted stay `implied = false` |
| Empty / void elements | `<br/>` is a normal empty element | In the HTML namespace, `br`, `img`, `input`, `meta`, `link`, etc. are void (`void = true`); SVG/MathML foreign elements may use self-closing syntax | `element` with empty children | Closing an HTML-namespace void element or self-closing a non-void HTML-namespace element is an HTML parse error; self-closing foreign elements are valid |
| Optional / implied tags | Start and end tags required; well-formedness error otherwise | Some start tags (`html`, `head`, `body`, `tbody`, ...) and some end tags (`p`, `li`, `td`, ...) may be omitted | `element(implied = true)` only when a start tag is omitted and the parser inserts the element; omitted end tags close explicit elements (`implied = false`) | XPath sees the parsed tree; omitted end tags do not create implied elements |
| Case sensitivity | Case-sensitive names | HTML-namespace tag and attribute names lowercased; HTML5 canonical case adjustments apply in SVG/MathML foreign content | `name`, `local_name` | HTML `name` is parser-normalized; XML `name` is source spelling |
| Attribute | `name="value"` (quoted) | `name="value"`, `name='value'`, valueless `disabled`; namespaced foreign attributes in SVG/MathML | `attribute(name, local_name, namespace, value)` | `value` is a `text` node or `null` for valueless HTML attributes |
| Namespace / prefix | `xmlns`, `xmlns:p`, `<p:name>` | No namespace declarations, even in SVG/MathML foreign content; implicit HTML/SVG/MathML namespaces from HTML5 tree construction; HTML5 fixed foreign-attribute adjustments for `xlink:actuate`, `xlink:arcrole`, `xlink:href`, `xlink:role`, `xlink:show`, `xlink:title`, `xlink:type`, `xml:lang`, `xml:space`, `xmlns`, and `xmlns:xlink`; other `xlink:*`/`xml:*`/`xmlns*` attributes remain ordinary attributes and do not bind namespaces | `element.namespace`, `attribute.namespace`, `local_name` | XML: raw qualified names stay in `name`, and prefixes resolve against in-scope declarations on the document root (bantay extension). HTML: parser-assigned namespaces; HTML-namespace names are lowercased and foreign-content names get HTML5 case adjustments |
| Text | Character data, entity references | Text, character references | `text(kind = "text", text, raw)` | `text` decoded; `raw` keeps entity source spelling |
| CDATA | `<![CDATA[...]]>` | Recognized only in SVG/MathML foreign content; in HTML content parsed as a bogus comment and reported as a parse error | `text(kind = "cdata")` | XML and foreign content; not HTML namespace content |
| Raw-text elements | — | `script`, `style` content is not markup | `text(kind = "raw_text")` | HTML only |
| Comment | `<!-- ... -->` | `<!-- ... -->` | `comment` node | Also listed in `document.comments` |
| Processing instruction | `<?target data?>` | Bogus comment | `processing_instruction(target, data)` | XML only |
| Doctype | `<!DOCTYPE ...>` | `<!DOCTYPE html>` | `doctype(text)` | Raw doctype text |
| Parse errors | Well-formedness errors, unclosed tags, duplicate attributes | HTML5 recovery: duplicate attributes, invalid nesting, parse errors; recovered tree is built | Parse diagnostics at offending spans | Malformed XML is skipped by pattern rules; HTML5 parse errors report diagnostics but the recovered tree is still evaluated |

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

Selectors (`jp"..."`) **traverse** the data view, while UAST node patterns and XPath inspect the
**raw tree** unless a node pattern is applied to a synthesized TOML normalization result (see below).
The difference matters for YAML and TOML.

- **Backing raw nodes.** Data-view nodes that correspond to source constructs are backed by raw UAST
  nodes at their source locations; selector results return those raw nodes with their raw spans and
  raw fields. Node patterns and conditions applied to a raw-backed selector value inspect its raw
  fields; resolved aliases/merge keys/`$ref`s bind the target node's raw backing node (or synthesized
  TOML node when the target is synthesized). TOML normalization also
  creates synthesized nodes with no direct raw counterpart (intermediate dotted-key mappings and the
  array-of-tables sequence wrapper); they carry spans covering the contributing raw source and bind
  as synthesized data-view UAST nodes, whose synthesized fields node patterns inspect.
- **YAML anchors and aliases.** The raw tree has `anchor` fields and `alias(name)` nodes. The data
  view expands aliases to the anchored node.
- **YAML merge keys.** A plain `<<` (or `!!merge`) key whose value is a mapping node or a sequence
  of mapping nodes merges the referenced mappings into the receiving mapping. A quoted `'<<'` is an
  ordinary string key. Explicit keys in the receiver override merged keys regardless of position;
  earlier mappings in a sequence override later ones.
- **YAML scalar resolution.** YAML 1.2 core schema semantics apply to `null`, booleans, numbers,
  and strings (`yes`/`no`/`on`/`off` stay strings; core integer/float forms have no underscores).
  bantay adds explicit extensions: timestamp/date scalars (the YAML 1.1 timestamp type, not YAML 1.2
  core), underscore-separated numbers, and merge keys. Standard tags (`!!str`, `!!int`, etc.)
  override resolution.
- **YAML multi-document files.** Each document is a separate data subject. A top-level selector or
  node pattern runs once per document; diagnostics report spans inside that document. `$document`
  refers to the file-level `document` node whose `body` holds all document root values.
- **TOML normalization.** Tables, inline tables, and dotted keys become nested `mapping` nodes;
  arrays of tables become `sequence` nodes of `mapping` in the data view. Raw UAST keeps the written
  table/key structure and `native_kind`. Intermediate mappings synthesized from dotted keys (for
  example `a` from `a.b = 1`) and the `sequence` wrapper synthesized for arrays of tables
  (`[[items]]`) have no direct raw counterpart: each has a span covering the contributing raw
  entries/headers,
  binds as a synthesized data-view UAST node, and is matched by node patterns against its synthesized
  fields. Each array-of-tables item mapping is backed by its raw table mapping. Selecting a
  raw-backed parent mapping observes the written keys.
- **Duplicate keys.** Preserved as separate `entry` nodes in the raw tree. JSON and YAML duplicate
  keys produce parse diagnostics but the document is still evaluated; the data view resolves member
  lookup with last-wins semantics. TOML forbids duplicate keys, so a TOML duplicate is a syntax
  error and the document is skipped by pattern rules.
- **`$ref` resolution.** Off by default. With `resolve_refs = true`, a `mapping` whose **only**
  entry has key `"$ref"` and a string value is resolved in the data view; mappings with sibling
  entries next to `$ref` stay unresolved:
  - `#/json/pointer` resolves against the current document root (RFC 6901 JSON Pointer);
  - `relative/path.json#/pointer` resolves a repository-relative file (the fragment is optional);
  - schemes (`http:`, `https:`, etc.), absolute paths, and paths escaping the repository root are
    resolution errors;
  - cycles are detected, reported once, and the unresolved mapping is left as written;
  - raw node patterns (and `$document`) still see the original `$ref` mapping; a resolved selector
    binds the target's raw backing node, or a synthesized TOML normalization node when the target is
    synthesized.
- **Schema validation.** `schema(...)` validates the selected data-view value; `[[schemas]]` validates
  each document of a matching file. See
  [Profiles](https://github.com/karlrobeck/bantay/wiki/Language-Profiles).

## JSONPath selectors (`jp"..."`)

`jp"..."` selectors use RFC 9535 JSONPath semantics plus a small, closed subset of JSONPath Plus
extensions (`~`, `@property`, and `@path`), with the bantay alias `@key` for `@property`. Selector
bodies are single-line; only `\"` is recognized by the DSL lexer as an escape, so prefer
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
| Functions | `match(@.name, '[a-z]+')`, `search(...)`, `length(...)`, `count(...)`, `value(...)` | RFC 9535 function extensions usable in filters; `match` is whole-string over RFC 9485 I-Regexp (no `^`/`$` anchors; those are literal characters) |

### Supported JSONPath Plus extensions

| Extension | Example | Meaning |
| --- | --- | --- |
| `~` property-name selector | `jp"$.paths.*~"` | Returns each entry's key node instead of its value: `scalar` nodes for scalar keys (with the key's span), or `unknown` key nodes for complex YAML keys |
| `@property` (bantay alias `@key`) | `jp"$.paths.*[?(@property == 'get')]"` | In a filter, the current member name (or array index as text); `@key` is a bantay alias, not a JSONPath Plus variable |
| `@path` | `jp"$..*[?(@path == \"$['info']['title']\")]"` | Normalized JSONPath of the current node |

Out of scope for v0.1.0: all other JSONPath Plus extensions, including the parent selector `^`,
`@parent`, `@parentProperty`, `@root`, type selectors (`@string()`, etc.), backtick escaping, and
sandbox/custom functions or script expressions. Unsupported syntax is a rule validation error.

### Evaluation

- **Subject.** At top level the subject is the document subject (each YAML document root value, or
  the single root value for JSON/TOML). Inside `$x <: jp"..."` the subject is `$x`; `$` refers to
  `$x`.
- **Matches.** Selected nodes are returned in document order as UAST nodes with spans. A data-view
  node backed by a raw node binds that raw UAST node; a synthesized TOML normalization node binds as
  a synthesized data-view node. `as $x` binds each node in turn; a selector that matches nothing
  does not match. Conditions and node patterns on a raw-backed selector value inspect raw fields
  (aliases, `<<`, duplicate entries, and `$ref` mappings remain visible; resolved
  aliases/merge keys/`$ref`s bind the target's raw backing node, or a synthesized TOML node when the
  target is synthesized); on a synthesized node they inspect the synthesized data-view fields.
- **Keys.** `~` returns each entry's key node: scalar keys yield `scalar` nodes whose `value`/`raw`
  is the key text and whose span covers the key; complex YAML keys yield their `unknown` key node.
- **Missing members.** Select the parent and negate a child selector:
  `! $operation <: jp"$.summary"`.
- **Data view.** Selectors traverse the resolved data view (anchors/merge keys expanded, TOML
  normalized, `$ref` resolved only with `resolve_refs = true`) and return raw-backed or synthesized
  data-view UAST nodes with spans.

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
  `name`, `local-name`, `namespace-uri`, `position`, `last`, `boolean`, `number`, `true`, `false`.
- Not supported in v0.1.0: XPath 2.0/3.x features, variables, extension functions, and CSS
  selectors.

**XML namespaces.** In XML, XPath namespace prefixes resolve against in-scope declarations on the
**document root** (a bantay extension; XPath 1.0 uses the expression context's namespace
declarations). A prefix that is not declared at the document root is an error; use `local-name()`
or `namespace-uri()` for locally declared namespaces.

**HTML.** The HTML syntax does not support namespace declarations, even in SVG/MathML foreign
elements; `xmlns` and `xmlns:*` attributes never declare namespaces or bind XPath prefixes.
Namespace prefixes are therefore errors in HTML selectors; elements receive their HTML, SVG, or
MathML namespaces only from HTML5 tree construction (with HTML-namespace tag and attribute names
lowercased, fixed foreign-attribute namespaces, and HTML5 case-adjustment and CDATA rules in
foreign content). The HTML5 parser's recovered tree, including elements implied by omitted start
tags, is what XPath sees, so `//img[not(@alt)]` matches images anywhere in the parsed tree. HTML5
parse errors report diagnostics but rules still evaluate the recovered tree. XPath attribute results
are `attribute` UAST nodes with spans; text and comment results are `text` and `comment` nodes.

## Testing document rules

Data and markup rules are tested in `*.test.bantay` files with hermetic virtual fixtures:

- Target fixture files use `source` + `path` or multi-file `file` entries; fixture language is
  inferred from the path extension (or explicit `language` for an inline `source` case). The
  fixture path participates in path conditions and profile detection (`*.schema.json`, Compose
  filenames, and so on).
- Fixture parsing follows normal document behavior: JSON/YAML/TOML/XML syntax errors produce parse
  diagnostics and skip pattern rules; HTML5 parse errors produce diagnostics and the recovered tree
  is still evaluated. All engine parse/resolution diagnostics are part of the ordered observed
  diagnostic list that test assertions match.
- `schema(file = p"...")` and `$ref` targets resolve only inside the case virtual repository; schema
  files must be declared as `support file` entries and are not evaluated as target documents. Other
  `$ref` target files may be target or support files; target files are also evaluated by the target
  rule. `resolve_refs` resolution errors/cycles are included in observed diagnostics.
- `[[schemas]]` whole-file mappings are not executed by `bantay test`; test `schema(...)` rules
  directly.

See [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing) and
[Testing examples](https://github.com/karlrobeck/bantay/wiki/Examples-Testing).

## Limitations in v0.1.0

- Document rules report diagnostics only; there are no `=>` rewrites or fixes.
- No bundled schemas or rule libraries: wire JSON Schemas through `schema(...)` or `[[schemas]]`
  (see [Profiles](https://github.com/karlrobeck/bantay/wiki/Language-Profiles)).
- No remote schema or `$ref` fetching: all schema and reference files must live in the repository.
- JSON is strict; JSONC/YAML-style comments and trailing commas are parse errors.
- YAML uses YAML 1.2 core scalar semantics; the YAML 1.1 boolean `yes`/`no`/`on`/`off` forms are
  strings. Timestamps/dates, underscore-separated numbers, and merge keys (`<<`/`!!merge`) are bantay
  extensions over YAML 1.2 core.
- TOML has no null value; YAML complex keys lower to `unknown` (`entry.key` is a node, normally a
  `scalar`).
- HTML is parsed with HTML5 tree construction (error recovery, implied elements from omitted start
  tags, void elements, raw text, foreign-content rules), not XML; parse errors are diagnostics and
  the recovered tree is what XPath sees. HTML has no namespace declarations, even in SVG/MathML
  foreign content, so `xmlns*` attributes do not bind XPath prefixes. XML strictness is not applied
  to HTML.
- CSS selectors and XSD/RELAX NG/Schematron validation are future work.
- `[[schemas]]` applies to JSON/YAML/TOML files; markup validation requires rule-level XPath/node
  patterns in v0.1.0.

See [Patterns](https://github.com/karlrobeck/bantay/wiki/Language-Patterns) for selector usage with
node patterns and conditions, [Profiles](https://github.com/karlrobeck/bantay/wiki/Language-Profiles)
for profile detection and schema wiring, [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing)
for document fixtures and assertions, and the examples:
[OpenAPI](https://github.com/karlrobeck/bantay/wiki/Examples-OpenAPI),
[Kubernetes and Compose](https://github.com/karlrobeck/bantay/wiki/Examples-Kubernetes-Compose),
[Data and markup](https://github.com/karlrobeck/bantay/wiki/Examples-Data-Markup),
[Testing](https://github.com/karlrobeck/bantay/wiki/Examples-Testing).
