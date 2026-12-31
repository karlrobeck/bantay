# OpenAPI examples

OpenAPI descriptions are JSON or YAML documents handled by the `openapi` profile
(`languages = [json, yaml]`). bantay does not bundle OpenAPI schemas or a ruleset; the examples
below are `.bantay` rules plus optional local schema checks. Detection rules and schema wiring are
in [Profiles](https://github.com/karlrobeck/bantay/wiki/Language-Profiles); selector and node-pattern
syntax is in [Patterns](https://github.com/karlrobeck/bantay/wiki/Language-Patterns).

## Require a summary on operations

`$.paths.*` selects each path item mapping; the filter keeps only children whose member name is an
HTTP operation. `! $operation <: jp"$.summary"` reports operations with no summary.

```bantay
// rules/openapi_operation_summary.bantay
rule openapi_operation_summary {
  title = "Require operation summaries",
  description = "Every operation needs a summary.",
  level = "warn",
  profile = openapi,
  languages = [json, yaml],
  pattern jp"$.paths.*[?(@property == 'get' || @property == 'post' || @property == 'put' || @property == 'patch' || @property == 'delete' || @property == 'options' || @property == 'head' || @property == 'trace')]" as $operation where {
    ! $operation <: jp"$.summary",
    register_diagnostic(span = $operation, message = "Add a summary to this operation.")
  }
}
```

Violating `openapi.yaml`:

```yaml
openapi: 3.1.0
info:
  title: Billing API
  version: 1.0.0
paths:
  /invoices:
    get:
      responses:
        "200":
          description: OK
```

The `get` operation mapping is reported at its span. Adding `summary: List invoices` under `get`
satisfies the rule. The rule runs only on documents detected as `openapi`; a plain YAML file with a
`paths` key is not checked.

## Require HTTPS server URLs

```bantay
// rules/openapi_servers_require_https.bantay
rule openapi_servers_require_https {
  title = "Use HTTPS servers",
  description = "OpenAPI server URLs must use HTTPS.",
  level = "warn",
  profile = openapi,
  languages = [json, yaml],
  pattern jp"$.servers[*].url" as $url where {
    $url <: scalar(kind = "string", value = $value),
    $value <: not r"^https://.*",
    register_diagnostic(span = $url, message = "Use an https:// server URL.")
  }
}
```

Violating YAML:

```yaml
openapi: 3.1.0
info:
  title: Billing API
  version: 1.0.0
servers:
  - url: http://api.example.test
paths: {}
```

One warning is reported on the `http://api.example.test` scalar. `https://api.example.test` matches
the regex and is allowed.

## Require lowercase path keys

The `~` key extension returns property-name nodes instead of values, so `jp"$.paths.*~"` selects
the path keys themselves:

```bantay
// rules/openapi_lowercase_paths.bantay
rule openapi_lowercase_paths {
  title = "Lowercase path keys",
  description = "OpenAPI path keys use lowercase segments.",
  level = "warn",
  profile = openapi,
  languages = [json, yaml],
  pattern jp"$.paths.*~" as $key where {
    $key <: scalar(value = $path),
    $path <: not r"^/[a-z0-9/{}._-]*$",
    register_diagnostic(span = $key, message = "Use lowercase path segments, for example /invoices/{id}.")
  }
}
```

`/invoices/{id}` is allowed; `/Invoices` is reported at the key span.

## Require schemas on parameters, resolving `$ref`

With `resolve_refs = true`, parameter entries that reference `#/components/parameters/...` or a
repository-relative file resolve to their target mappings in the selector data view:

```bantay
// rules/openapi_parameters_require_schema.bantay
rule openapi_parameters_require_schema {
  title = "Parameters declare a schema",
  description = "Every OpenAPI parameter must declare a schema.",
  level = "warn",
  profile = openapi,
  languages = [json, yaml],
  resolve_refs = true,
  pattern jp"$..parameters[*]" as $parameter where {
    ! $parameter <: jp"$.schema",
    register_diagnostic(span = $parameter, message = "Add a schema to this parameter.")
  }
}
```

The recursive selector finds parameter arrays under paths and operations as well as entries under
`components.parameters`; reference entries resolve first, so the rule checks the target parameter
object. Raw UAST node patterns still see the `$ref` mapping if you want a rule about references
themselves; for example, a node pattern can check that a mapping has a single entry whose key is
`$ref`.

## Validate against a vendored schema

Vendor the official OpenAPI 3.1 JSON Schema under `schemas/` and validate with `schema(...)`:

```bantay
// rules/openapi_schema_valid.bantay
rule openapi_schema_valid {
  title = "OpenAPI schema validity",
  description = "OpenAPI documents must match the vendored OpenAPI 3.1 schema.",
  level = "error",
  profile = openapi,
  languages = [json, yaml],
  resolve_refs = true,
  pattern jp"$" as $document where {
    ! $document <: schema(file = p"schemas/openapi-3.1.schema.json"),
    register_diagnostic(span = $document, message = "Document does not match the OpenAPI 3.1 schema.")
  }
}
```

`jp"$"` selects the document root mapping. The schema predicate reports nothing by itself, so the
negated condition registers a diagnostic at the root span. For one diagnostic per schema violation
on every matching file, use a `[[schemas]]` entry instead:

```toml
[[schemas]]
include = ["openapi/**/*.yaml", "openapi/**/*.json"]
file = "schemas/openapi-3.1.schema.json"
dialect = "2020-12"
level = "error"
```

Schema files must be repository-local; bantay never fetches remote schemas. OpenAPI 3.0 documents
use a different schema dialect; vendor the matching 3.0 schema file and, if needed, a separate
`[[schemas]]` entry.
