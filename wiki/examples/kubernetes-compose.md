# Kubernetes and Compose examples

Kubernetes manifests (`.yaml`, `.json`) and Docker Compose files (`.yaml`, `.yml`) use the
`kubernetes` and `compose` profiles. Both profiles detect documents per YAML document; YAML anchors
and merge keys are expanded in the selector data view. bantay does not bundle Kubernetes or Compose
schemas or rule libraries. See
[Profiles](https://github.com/karlrobeck/bantay/wiki/Language-Profiles) for detection and schema
wiring.

## Compose: pin image tags or digests

```bantay
// rules/compose_image_requires_tag.bantay
rule compose_image_requires_tag {
  title = "Pin Compose image tags",
  description = "Compose images must pin a tag or digest.",
  level = "warn",
  profile = compose,
  languages = [yaml],
  pattern jp"$.services.*.image" as $image where {
    $image <: scalar(kind = "string", value = $reference),
    $reference <: not r"^.+:[\w][\w.-]*$|^.+@sha256:[0-9a-f]{12,}$",
    register_diagnostic(span = $image, message = "Pin an explicit image tag or digest.")
  }
}
```

Violating `compose.yaml`:

```yaml
services:
  api:
    image: nginx
  worker:
    image: registry.example.test:5000/worker
  database:
    image: postgres:17
```

The `api` and `worker` images are reported; `registry.example.test:5000/worker` has a registry port
but no tag, so it does not match the tag/digest regex. `postgres:17` matches and is allowed.
`postgres@sha256:<64 hex>` also matches the digest alternative.

## Compose: require a restart policy

```bantay
// rules/compose_services_require_restart.bantay
rule compose_services_require_restart {
  title = "Compose services declare restart policy",
  description = "Compose services should declare a restart policy.",
  level = "warn",
  profile = compose,
  languages = [yaml],
  pattern jp"$.services.*" as $service where {
    ! $service <: jp"$.restart",
    register_diagnostic(span = $service, message = "Add a restart policy to this service.")
  }
}
```

YAML merge keys are resolved in the data view. This Compose file inherits `restart` from the anchor
and is not reported:

```yaml
x-defaults: &defaults
  restart: unless-stopped

services:
  api:
    <<: *defaults
    image: nginx:1.27
```

Raw node patterns still see the `<<` entry and the `alias(name = "defaults")` value, but a top-level
node pattern matches only the document subject. Select the service first, then inspect its raw
mapping:

```bantay
rule compose_no_merge_keys {
  level = "warn",
  description = "Compose services must not use YAML merge keys.",
  profile = compose,
  languages = [yaml],
  pattern jp"$.services.*" as $service where {
    $service <: mapping(entries = some { entry(key = scalar(value = "<<")) }),
    register_diagnostic(span = $service, message = "Remove YAML merge keys from services.")
  }
}
```

## Kubernetes: containers declare resource limits

```bantay
// rules/kubernetes_container_limits.bantay
rule kubernetes_container_limits {
  title = "Kubernetes containers declare limits",
  description = "Every Kubernetes container must declare resource limits.",
  level = "warn",
  profile = kubernetes,
  languages = [yaml, json],
  pattern jp"$..containers[*]" as $container where {
    ! $container <: jp"$.resources.limits",
    register_diagnostic(span = $container, message = "Add resources.limits to this container.")
  }
}
```

Violating manifest:

```yaml
apiVersion: apps/v1
kind: Deployment
metadata:
  name: api
spec:
  template:
    spec:
      containers:
        - name: api
          image: registry.example.test/api:1.0.0
```

The container mapping is reported; `resources.limits` is missing. The recursive selector finds
containers in Deployments, StatefulSets, DaemonSets, Pods, Jobs, and `kind: List` manifests. Each
YAML document in a `---` stream is evaluated separately, so the rule applies to every Kubernetes
document in the file.

## Kubernetes: disallow the `latest` image tag

```bantay
// rules/kubernetes_no_latest_tag.bantay
rule kubernetes_no_latest_tag {
  title = "No latest image tags",
  description = "Kubernetes container images must not use the latest tag.",
  level = "warn",
  profile = kubernetes,
  languages = [yaml, json],
  pattern jp"$..containers[*].image" as $image where {
    $image <: scalar(value = $reference),
    $reference <: r"^.*:latest$",
    register_diagnostic(span = $image, message = "Replace :latest with an immutable tag or digest.")
  }
}
```

`registry.example.test/api:latest` and `nginx:latest` are reported; `nginx:1.27` and
`nginx@sha256:<digest>` are not. YAML anchors that produce an image value are resolved by the data
view before this selector runs.

## Kubernetes: gate by `kind` with a node pattern

Selectors find nodes; document UAST node patterns inspect raw keys. This rule reports Deployments
that do not set `metadata.labels.app`:

```bantay
// rules/kubernetes_deployments_require_app_label.bantay
rule kubernetes_deployments_require_app_label {
  title = "Deployments declare an app label",
  description = "Deployments must set metadata.labels.app.",
  level = "warn",
  profile = kubernetes,
  languages = [yaml, json],
  pattern jp"$" as $doc where {
    $doc <: mapping(entries = some { entry(key = scalar(value = "kind"), value = scalar(value = "Deployment")) }),
    ! $doc <: jp"$.metadata.labels.app",
    register_diagnostic(span = $doc, message = "Add metadata.labels.app to this Deployment.")
  }
}
```

Only Deployments are reported; Services, ConfigMaps, and other kinds pass through. For
`kind: List`, select `jp"$.items[*]"` and wrap the kind check in a condition to inspect each item.

## Kubernetes: validate a kind against a vendored schema

Vendor per-kind JSON Schemas (for example produced from the Kubernetes OpenAPI spec or CRDs under
`schemas/kubernetes/`) and use `schema(...)` on the document root:

```bantay
// rules/kubernetes_deployment_schema.bantay
rule kubernetes_deployment_schema {
  title = "Deployment schema validity",
  description = "Deployments must match the vendored Kubernetes schema.",
  level = "error",
  profile = kubernetes,
  languages = [yaml, json],
  pattern jp"$" as $doc where {
    $doc <: mapping(entries = some { entry(key = scalar(value = "kind"), value = scalar(value = "Deployment")) }),
    ! $doc <: schema(file = p"schemas/kubernetes/deployment.schema.json"),
    register_diagnostic(span = $doc, message = "Deployment does not match the vendored schema.")
  }
}
```

A `[[schemas]]` entry applies one schema to every document in a matching file (each document in a
YAML multi-document file is validated separately against that same schema), so mixed-kind Kubernetes
streams cannot switch schemas per document with one entry. Prefer per-kind `schema(...)` rules like
this one for Kubernetes. For single-kind documents and TOML/JSON/YAML config files, `[[schemas]]` in
`bantay.toml` reports one diagnostic per violation. Kubernetes admission controllers and server-side
validation remain outside schema validation.
