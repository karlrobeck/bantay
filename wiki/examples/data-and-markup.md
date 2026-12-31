# Data and markup examples

These examples cover JSON, TOML, XML, and HTML rules. JSON/YAML/TOML use JSONPath selectors
(`jp"..."`) and the data UAST; XML/HTML use XPath selectors (`xp"..."`) and the markup UAST. All
document-format rules are diagnostics only in v0.1.0. See
[Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats) for selector
dialects and parser semantics, and
[Profiles](https://github.com/karlrobeck/bantay/wiki/Language-Profiles) for profile detection and
schema wiring.

## JSON Schema: require descriptions

A JSON Schema document (`.json` or `.yaml`) is detected by its `$schema` value or a
`*.schema.json` filename:

```bantay
// rules/json_schema_requires_description.bantay
rule json_schema_requires_description {
  title = "JSON Schemas declare a description",
  description = "Every JSON Schema document must provide a description.",
  level = "warn",
  profile = json_schema,
  languages = [json, yaml],
  pattern jp"$" as $schema where {
    ! $schema <: jp"$.description",
    register_diagnostic(span = $schema, message = "Add a description to this schema.")
  }
}
```

Violating `schemas/user.schema.json`:

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "type": "object",
  "properties": {
    "id": { "type": "string" }
  }
}
```

The root mapping is reported at its span. Adding a top-level `"description"` satisfies the rule.

## TOML: Cargo manifest edition

TOML rules use `jp"..."` over the TOML data view: tables and dotted keys become nested mappings,
arrays of tables become sequences. Gate Cargo-specific rules with `$filename <: p"Cargo.toml"`:

```bantay
// rules/cargo_package_edition.bantay
rule cargo_package_edition {
  title = "Cargo manifests use edition 2024",
  description = "Cargo manifests must set package.edition to 2024.",
  level = "warn",
  languages = [toml],
  pattern jp"$.package.edition" as $edition where {
    $filename <: p"Cargo.toml",
    $edition <: scalar(kind = "string", value = $value),
    $value <: not "2024",
    register_diagnostic(span = $edition, message = "Set package.edition = \"2024\".")
  }
}
```

Violating `Cargo.toml`:

```toml
[package]
name = "bantay"
version = "0.1.0"
edition = "2021"
```

The `edition` value scalar is reported; `edition = "2024"` passes. Use `p"**/Cargo.toml"` to cover
workspace members at any depth.

## TOML: no wildcard dependency versions

```bantay
// rules/cargo_no_wildcard_dependencies.bantay
rule cargo_no_wildcard_dependencies {
  title = "Pin Cargo dependency versions",
  description = "Cargo dependencies must not use wildcard versions.",
  level = "warn",
  languages = [toml],
  pattern jp"$.dependencies.*" as $version where {
    $filename <: p"Cargo.toml",
    $version <: scalar(kind = "string", value = "*"),
    register_diagnostic(span = $version, message = "Pin a version instead of using *.")
  }
}
```

Selectors are not limited to scalar values: `$version` is bound to whatever node
`$.dependencies.*` selects, and the `scalar(...)` node pattern narrows it to dependency entries whose
value is the string `"*"`. Table-form dependencies
(`serde = { version = "1", features = ["derive"] }`) are mappings and do not match this pattern; a
separate rule can inspect `jp"$.dependencies.*.version"` if needed.

## TOML/JSON configuration schemas with `[[schemas]]`

For whole-file JSON Schema validation that reports one diagnostic per violation, wire the schema in
`bantay.toml` and vendor the schema file:

```toml
[[schemas]]
include = ["Cargo.toml"]
file = "schemas/cargo.schema.json"
dialect = "draft-07"
level = "error"

[[schemas]]
include = ["config/**/*.json"]
file = "schemas/app-config.schema.json"
level = "warn"
```

The first matching entry applies to a file; each document of a YAML multi-document file is validated
separately. For rule-level checks with custom messages, use the `schema(...)` pattern instead.

## HTML: images require alt text

HTML is parsed with the HTML5 tree construction algorithm; XPath sees the parsed tree, including
implied `html`/`head`/`body` elements and lowercased names:

```bantay
// rules/html_img_requires_alt.bantay
rule html_img_requires_alt {
  title = "Images have alt text",
  description = "Every HTML image must have an alt attribute.",
  level = "warn",
  languages = [html],
  pattern xp"//img[not(@alt)]" as $image where {
    register_diagnostic(span = $image, message = "Add an alt attribute to every image.")
  }
}
```

Violating `index.html`:

```html
<!DOCTYPE html>
<html>
  <body>
    <img src="logo.png">
  </body>
</html>
```

The `img` element is reported. `<img src="logo.png" alt="bantay logo">` passes. Because HTML is not
XML, `<br>` and unclosed optional tags are valid HTML and parse into the tree; they are not XML
well-formedness errors.

## HTML: buttons require an explicit type

XPath predicates handle attributes directly:

```bantay
// rules/html_button_requires_type.bantay
rule html_button_requires_type {
  title = "Buttons declare a type",
  description = "Every HTML button needs a type attribute.",
  level = "warn",
  languages = [html],
  pattern xp"//button[not(@type)]" as $button where {
    register_diagnostic(span = $button, message = "Add a type attribute to every button.")
  }
}
```

The same check can mix XPath selection with a Document UAST node pattern (a `pattern` fragment
shown without the surrounding rule declaration):

```text
pattern xp"//button" as $button where {
  ! $button <: element(attributes = some { attribute(name = "type") }),
  register_diagnostic(span = $button, message = "Add a type attribute to every button.")
}
```

## XML: services declare a name attribute

```bantay
// rules/xml_service_requires_name.bantay
rule xml_service_requires_name {
  title = "XML services declare a name",
  description = "Every <service> element needs a name attribute.",
  level = "warn",
  languages = [xml],
  pattern xp"//service[not(@name)]" as $service where {
    register_diagnostic(span = $service, message = "Add a name attribute to <service>.")
  }
}
```

Violating `config.xml`:

```xml
<services>
  <service port="8080"/>
</services>
```

The `<service>` element is reported at its span; `<service name="billing" port="8080"/>` passes.
XML documents must be well-formed: `<service>` without a closing tag is a parse error and produces a
parse diagnostic instead of running the rule.

## XML: namespace-aware matching

XPath prefixes resolve from in-scope namespace declarations on the **document root** (a bantay
extension; XPath 1.0 uses the expression context). Use `local-name()` to match a local name
regardless of where the prefix is declared:

```bantay
// rules/xml_namespaced_services_require_name.bantay
rule xml_namespaced_services_require_name {
  title = "Namespaced services declare a name",
  description = "Every service element needs a name attribute.",
  level = "warn",
  languages = [xml],
  pattern xp"//*[local-name() = 'service' and not(@name)]" as $service where {
    register_diagnostic(span = $service, message = "Add a name attribute to <service>.")
  }
}
```

`<services xmlns:svc="urn:billing"><svc:service port="8080"/></services>` is reported by the
`local-name()` rule. Prefix matching such as `//svc:service` also works here because `svc` is
declared on the document root. If `xmlns:svc` is declared only on an inner element, `//svc:service`
is an error (undeclared at the document root); use `local-name()` for such documents.

## JSON: required keys with node patterns

For structural checks over raw keys (including duplicate keys or anchors), use Document UAST node
patterns. This rule matches the raw root mapping and reports JSON root objects that do not declare
`name`:

```bantay
// rules/json_object_requires_name.bantay
rule json_object_requires_name {
  title = "JSON objects declare name",
  description = "JSON root objects must contain a name field.",
  level = "warn",
  languages = [json],
  pattern mapping(entries = $entries) as $root where {
    ! $entries <: some { entry(key = scalar(value = "name")) },
    register_diagnostic(span = $root, message = "Add a name field to this object.")
  }
}
```

For nested objects, select them with JSONPath (for example `jp"$..items[*]"`) and apply the same
node pattern condition to the selected mapping. Selectors traverse the data view (anchors/merge keys
expanded, TOML normalized, `$ref` resolved only with `resolve_refs = true`) and return UAST nodes
with spans: raw-backed nodes where present, or synthesized TOML normalization nodes (see
[Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats)). Node
patterns and conditions on a raw-backed selected value inspect its raw fields; a resolved alias,
merge key, or `$ref` binds the target's raw backing node (or synthesized TOML node), so inspect the
parent raw mapping to see `<<`, alias, or `$ref` entries as written.
