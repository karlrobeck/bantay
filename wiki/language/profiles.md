# Profiles and schema validation

A **profile** is a detected document kind layered over a data language. Profiles let a rule apply
only to documents that match a known format such as OpenAPI, JSON Schema, Docker Compose, or
Kubernetes, without changing the file's language (`json`, `yaml`, or `toml`).

Profiles in v0.1.0 are **detection and gating only**. bantay does not bundle profile schemas or rule
libraries. Schema validation is wired by you with either the `schema(...)` pattern builtin or
`[[schemas]]` entries in `bantay.toml`, using repository-local JSON Schema files.

## Profile metadata

`profile = <profile_id>` is valid on data-family `pattern` rules only. The rule runs only on
documents detected as that profile; for YAML multi-document files, detection and evaluation happen
per document.

| Profile | Compatible languages | Common resolution mechanisms |
| --- | --- | --- |
| `openapi` | `json`, `yaml` | `resolve_refs` (`$ref`); YAML anchors/aliases/merge keys when YAML |
| `json_schema` | `json`, `yaml` | `resolve_refs` (`$ref`); YAML anchors/aliases/merge keys when YAML |
| `compose` | `yaml` | YAML anchors/aliases/merge keys; `resolve_refs` also available generically |
| `kubernetes` | `yaml`, `json` | YAML anchors/aliases/merge keys; `resolve_refs` also available generically |

Resolution is generic to the data family: `resolve_refs = true` works on any data-family pattern
rule (regardless of profile), and YAML anchors/aliases/merge keys are expanded in the data view for
any YAML document. The table lists the common mechanisms per profile.

- When a rule has `profile` and omits `languages`, its effective languages are the profile's
  compatible languages intersected with the configured `languages`.
- When a rule has both `profile` and `languages`, every declared language must be compatible with
  the profile; otherwise it is a validation error.
- If the effective language set is empty after intersection, the rule is skipped.
- Profiles are not mutually exclusive: a document may match more than one profile's detection
  signals. A rule only checks whether its own profile is detected.
- `profile` is invalid on `files`, `layout`, `dependencies`, code-family, and markup-family rules.
  `resolve_refs` is invalid on those same non-data-family rules, including `dependencies`.

## Detection rules

Detection runs on each document's raw root value after parsing. A YAML file with several documents
is tested document by document.

| Profile | Detected when |
| --- | --- |
| `openapi` | The document root is a `mapping` containing an `openapi` scalar whose value matches `^3\.(0\|1\|2)\.` (OpenAPI 3.0, 3.1, or 3.2) |
| `json_schema` | The document root is a `mapping` containing a `$schema` scalar whose value contains `json-schema.org`, or the file path ends with `.schema.json` |
| `compose` | The file is YAML and either its repository-relative path matches a Compose filename (`compose.yaml`, `compose.yml`, `docker-compose.yaml`, `docker-compose.yml`, `compose.override.yaml`, `compose.override.yml`, `docker-compose.override.yaml`, `docker-compose.override.yml`, `compose.*.yaml`, `compose.*.yml`, `*.compose.yaml`, `*.compose.yml`) or its root is a `mapping` containing a `services` `mapping` |
| `kubernetes` | The document root is a `mapping` containing scalar `apiVersion` and scalar `kind` fields; `kind: List` is detected and its `items` sequence can be selected with `jp"$.items[*]"` |

Notes:

- Swagger 2.0 (`swagger: "2.0"`) is not detected as `openapi` in v0.1.0 (`swagger` is reserved).
- Detection reads the document root as written (the raw tree, not the resolved data view); a root
  that is only a `$ref` mapping or a YAML alias is not detected as a profile.
- JSON Schema documents that are boolean schemas (`true` / `false`) are not detected by content;
  use a `*.schema.json` filename.
- TOML files do not have a profile in v0.1.0; use selectors, node patterns, and `[[schemas]]`.

## Reference resolution (`resolve_refs`)

`resolve_refs = true` is valid on data-family pattern rules (default `false`). It resolves `$ref`
mappings in the **data view** used by `jp"..."` selectors and `schema(...)`. Raw UAST node patterns
and `$document` still see the original mapping. A resolved selector binds the raw target node, or a
synthesized TOML normalization node when the target is synthesized.

- A mapping is a reference when it has exactly one entry, whose key is the scalar `$ref` and whose
  value is a string scalar. Sibling entries next to `$ref` (for example an OpenAPI 3.1 `$ref` with
  `description`) keep the mapping unresolved.
- `#/json/pointer` resolves against the current document root using RFC 6901 JSON Pointer.
- `relative/path.json#/pointer` (the fragment is optional) resolves a repository-relative file;
  the path must stay inside the repository root.
- External schemes (`http:`, `https:`, etc.), absolute paths, and paths escaping the repository root
  are resolution errors.
- Cycles are detected, reported once as a resolution diagnostic, and the mapping is left unresolved.
- Resolution errors are diagnostics; they do not stop other rules.
- Data `$ref` resolution is separate from dependency-rule import resolution; dependency rules never
  resolve data `$ref` mappings. See
  [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies).

`resolve_refs` is generic for data-family documents: it does not depend on a profile. Profiles such
as `openapi` and `json_schema` are the common use case, but a `json`/`yaml`/`toml` rule without a
profile can use it too.

Example: require every operation to have a summary, resolving parameter/operation references:

```bantay
rule openapi_operation_summary {
  level = "warn",
  description = "Every operation needs a summary.",
  profile = openapi,
  languages = [json, yaml],
  pattern jp"$.paths.*[?(@property == 'get' || @property == 'post')]" as $operation where {
    ! $operation <: jp"$.summary",
    register_diagnostic(span = $operation, message = "Add a summary to this operation.")
  }
}
```

## Schema validation with `schema(...)`

`schema(file = p"...", dialect = "...")` is a built-in pattern for data-family rules. It matches a
data node when its data-view value validates against the JSON Schema file.

- `file` is required: a repository-relative path pattern naming the schema file.
- `dialect` is optional: `"2020-12"`, `"draft-07"`, or `"draft-04"`. When omitted it is taken from
  the schema's `$schema` keyword if present, otherwise `"2020-12"`. Other dialects (including
  draft-06 and 2019-09) are validation errors.
- The schema file must exist inside the repository root and be valid JSON. Schema `$ref`s resolve
  relative to the schema file within the repository root; remote schema references are invalid.
- Validation always validates the selected node's data-view value (YAML anchors/merge keys
  expanded; `$ref` resolved when the rule sets `resolve_refs = true`).
- The predicate reports nothing by itself. Negate it in a condition and register a diagnostic with
  your own message. Validation errors are not expanded into individual diagnostics for
  `schema(...)`; use `[[schemas]]` for per-violation reporting.

```bantay
rule openapi_matches_schema {
  level = "error",
  description = "Validate OpenAPI documents against the vendored schema.",
  profile = openapi,
  languages = [json, yaml],
  resolve_refs = true,
  pattern jp"$" as $doc where {
    ! $doc <: schema(file = p"schemas/openapi-3.1.schema.json"),
    register_diagnostic(span = $doc, message = "Document does not match the OpenAPI 3.1 schema.")
  }
}
```

Kubernetes documents often need per-kind schema checks. Select the document root and gate on `kind`
with a node pattern before applying the schema:

```bantay
rule kubernetes_deployment_schema {
  level = "error",
  description = "Deployments match the vendored Kubernetes schema.",
  profile = kubernetes,
  languages = [yaml, json],
  pattern jp"$" as $doc where {
    $doc <: mapping(entries = some { entry(key = scalar(value = "kind"), value = scalar(value = "Deployment")) }),
    ! $doc <: schema(file = p"schemas/kubernetes/deployment.schema.json"),
    register_diagnostic(span = $doc, message = "Deployment does not match the schema.")
  }
}
```

## Schema validation with `[[schemas]]`

For whole-file validation that reports one diagnostic per violation, add `[[schemas]]` entries to
`bantay.toml`. They apply to JSON, YAML, and TOML files matched by `include`.

```toml
[[schemas]]
include = ["Cargo.toml"]
file = "schemas/cargo.schema.json"
dialect = "draft-07"
level = "error"

[[schemas]]
include = ["pyproject.toml"]
file = "schemas/pyproject.schema.json"
dialect = "draft-07"
level = "error"

[[schemas]]
include = ["openapi/**/*.yaml", "openapi/**/*.json"]
file = "schemas/openapi-3.1.schema.json"
dialect = "2020-12"
level = "error"
```

| Key | Type | Required | Meaning |
| --- | --- | --- | --- |
| `include` | list of path globs | yes | Repository-relative globs (path-pattern glob syntax, no captures) selecting files to validate |
| `file` | string | yes | Repository-relative path to the JSON Schema file |
| `dialect` | string | no | `"2020-12"`, `"draft-07"`, or `"draft-04"`; inferred from `$schema`, else `"2020-12"` |
| `level` | string | no | Diagnostic level: `"error"`, `"warn"`, `"info"`, or `"hint"`; default `"error"` |

- Entries are evaluated in declaration order; the **first** matching entry applies to a file.
- Each document in a YAML multi-document file is validated separately.
- A violation reports a diagnostic at the invalid node's span with the JSON Pointer in the message
  (for example `schema: /info/title: expected string`).
- Schema files are repository-local; remote schema URLs are invalid. A missing or malformed schema
  file is a configuration error.
- `[[schemas]]` does not run for non-data languages; files from code or markup families are
  ignored even if they match `include`.

## Testing profile and schema rules

Data and profile rules are tested in `*.test.bantay` files in an isolated virtual repository:

- Target fixture files are declared with `source` + `path` or multi-file `file` entries; the
  logical path extension determines the fixture language and participates in profile detection.
- Profile-gated rules require at least one target fixture document detected as the rule's profile;
  otherwise the test case fails validation.
- Rule-level `schema(file = p"...")` checks use the case virtual repository only. Schema existence,
  validity, remote `$ref`, and `$ref` escape validation is deferred from rule load to case expansion,
  so the schema file must be declared as a virtual `support file` entry (not a target `file` entry)
  and is not evaluated as a target document; missing or invalid schema files, remote schema
  references, and escaping `$ref`s fail with exit 2.
- `$ref` resolution uses the virtual repository; `resolve_refs` resolution errors and cycles are
  engine diagnostics included in the ordered observed test diagnostics.
- `[[schemas]]` whole-file mappings in `bantay.toml` are **not executed** by `bantay test` in
  v0.1.0; test rules with `schema(...)` instead.

See [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing) and
[Testing examples](https://github.com/karlrobeck/bantay/wiki/Examples-Testing).

## Wiring official schemas

bantay does not download or bundle schemas. Vendor the schema files you need into the repository
(usually under `schemas/`) and reference them from `schema(...)` or `[[schemas]]`. Upstream sources
to copy from at release time include:

- **OpenAPI 3.0/3.1/3.2 meta-schemas:** `https://spec.openapis.org/oas/`.
  - The official OpenAPI 3.0 meta-schema is JSON Schema **draft-04**; bantay supports `"draft-04"`,
    so it can be vendored and used directly (OpenAPI 3.0 Schema Objects themselves use the older
    Wright Draft 00 subset and are not identical to plain draft-04 validation).
  - OpenAPI 3.1/3.2 Schema Objects are JSON Schema 2020-12 supersets. The `schema/` iterations
    validate document structure only; `schema-base/` validates Schema Objects too but contains
    external `$ref`s (for example to the dialect/meta-schema URIs). Because bantay rejects remote
    schema references, vendor/bundle `schema-base/` and rewrite its external `$ref`s to
    repository-local relative files before use.
- **Docker Compose specification schema:**
  `https://github.com/compose-spec/compose-spec/blob/main/schema/compose-spec.json`.
- **Kubernetes JSON Schemas** generated from the Kubernetes OpenAPI spec, for example the
  `kubernetes-json-schema` registry used by kubeconform; CustomResourceDefinitions must be converted
  to JSON Schema first.
- **JSON Schema meta-schemas:** 2020-12, draft-07, and draft-04 (`https://json-schema.org/`).
- **TOML schemas:** SchemaStore manifests for `Cargo.toml` and `pyproject.toml` are separate files
  (`cargo.json` and `pyproject.json`), not interchangeable. SchemaStore manifests are **not
  standalone**: they reference companion schema files with relative `$ref`s and/or absolute
  `https://www.schemastore.org/...` `$ref`s. Vendor every referenced file and rewrite remote/absolute
  `$ref`s to repository-local relative paths before using them with bantay.

These are references, not bundled assets. Keeping copies in the repository makes validation
deterministic and offline-safe.

## Examples

Require Compose services to declare a restart policy (profile detection plus selector):

```bantay
rule compose_services_require_restart {
  level = "warn",
  description = "Compose services should declare a restart policy.",
  profile = compose,
  languages = [yaml],
  pattern jp"$.services.*" as $service where {
    ! $service <: jp"$.restart",
    register_diagnostic(span = $service, message = "Add a restart policy to this service.")
  }
}
```

Require Kubernetes containers to declare resource limits:

```bantay
rule kubernetes_container_limits {
  level = "warn",
  description = "Kubernetes containers must declare resource limits.",
  profile = kubernetes,
  languages = [yaml, json],
  pattern jp"$..containers[*]" as $container where {
    ! $container <: jp"$.resources.limits",
    register_diagnostic(span = $container, message = "Add resources.limits to this container.")
  }
}
```

## Limitations in v0.1.0

- No bundled profiles' schemas or built-in rulesets; profiles detect and gate only.
- No server-side validation: Kubernetes admission checks, Compose `docker compose config`
  semantics, and OpenAPI prose constraints are outside bantay's schema validation.
- `$ref` resolution handles single-entry `$ref` mappings; sibling keywords keep the mapping
  unresolved. External/remote `$ref`s and URLs are rejected.
- `[[schemas]]` reports schema violations; it does not validate JSON Schema `format` keywords beyond
  the dialect's default vocabulary, and it does not expand individual validation errors for
  `schema(...)` predicates.
- Schema validation is available for JSON/YAML/TOML; XML/HTML use XPath/node patterns instead
  (XSD/RELAX NG/Schematron are future work).
- `bantay test` does not execute `[[schemas]]` configuration mappings in v0.1.0; use rule-level
  `schema(...)` predicates with virtual support files to test schema behavior.

See [Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats) for
selector dialects, [Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase)
for the full `bantay.toml` schema, [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing)
for fixture and schema testing, and
[Examples: OpenAPI](https://github.com/karlrobeck/bantay/wiki/Examples-OpenAPI) and
[Examples: Kubernetes and Compose](https://github.com/karlrobeck/bantay/wiki/Examples-Kubernetes-Compose).
