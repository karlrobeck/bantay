# Dependency examples

Dependency rules check direct resolved import/export boundaries between repository files. They use
`dependencies { forbid ... allow ... }` rule bodies and are diagnostics-only in v0.1.0. See
[Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies),
[Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax#dependency-rules-dependencies), and
[Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase#import-aliases).

## Configuration and aliases

Dependency rules target code languages; aliases are configured explicitly for TypeScript and
JavaScript:

```toml
# bantay.toml
version = "0.1"
rulebase = ["rules"]
languages = ["rust", "typescript", "javascript"]

[[imports.aliases]]
prefix = "@/"
target = "src"

[[imports.aliases]]
prefix = "~shared/"
target = "src/shared"
```

`target` uses the repository-relative path model without a trailing slash. Alias matching is
case-sensitive literal prefix matching with longest prefix winning; a single pass replaces the
matched prefix with its target.

## Shared code must not import feature code

```bantay
// rules/shared_no_feature_imports.bantay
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

`allow` is order-independent: a matching `allow` suppresses the edge even when declared after the
`forbid` clause.

- `src/shared/http/client.ts` importing `../../features/billing/api` resolves to
  `src/features/billing/api.ts` and reports a warning at the import statement span.
- `src/shared/http/client.ts` importing `@/features/billing/api` resolves to the same target
  through the `@/` alias and reports the same warning.
- `src/shared/http/client.ts` importing `@/features/shared-contract/types` resolves to
  `src/features/shared-contract/types.ts` and is suppressed by the `allow` clause.
- `src/shared/http/client.ts` importing `@/shared/http/request` resolves to
  `src/shared/http/request.ts` and is allowed because it is not under `src/features/**`.
- External packages such as `react` or `node:fs` are `external` and are not matched by repository
  `to` clauses.

Unmatched repository-like prefixes such as `@/features/billing/api` when no `@/` alias is configured
produce an engine-scoped resolution diagnostic instead of being silently treated as external.

## Rust module boundaries

Rust uses file-convention module resolution and has no alias mappings in v0.1.0. A module such as
`src/features` can live at `src/features.rs` or `src/features/mod.rs`, so rules that should cover
both layouts include clauses for both final repository paths:

```bantay
// rules/shared_no_feature_imports_rust.bantay
rule shared_no_feature_imports_rust {
  level = "warn",
  description = "Shared Rust modules must not depend on feature modules.",
  languages = [rust],
  dependencies {
    forbid from p"src/shared/**" to p"src/features/**"
      message = "Shared code must not import feature code.",
    forbid from p"src/shared/**" to p"src/features.rs"
      message = "Shared code must not import feature code.",
    forbid from p"src/shared.rs" to p"src/features/**"
      message = "Shared code must not import feature code.",
    forbid from p"src/shared.rs" to p"src/features.rs"
      message = "Shared code must not import feature code.",
  }
}
```

In `src/shared/http/client.rs`, `use crate::features::billing::api;` resolves to
`src/features/billing/api.rs` or `src/features/billing/api/mod.rs`; if both exist, the module is
ambiguous and reports a resolution diagnostic. `self::`, `super::`, inline modules (indexed to their
enclosing file), grouped `use` trees, `self`, globs, and `as` aliases are resolved by the documented
file-convention algorithm; `#[path]`, re-export facades, bare edition paths, workspace/custom Cargo
targets, and macro-generated imports are documented gaps.

## Dependency rule test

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

  invalid "shared imports feature through alias" {
    file p"src/shared/http/client.ts" = """import { api } from "@/features/billing/api";""",
    file p"src/features/billing/api.ts" = """export const api = {};""",
    diagnostic(
      message = "Shared code must not import feature code.",
      severity = "warn",
      path = p"src/shared/http/client.ts",
      start_line = 1,
      start_column = 1
    ),
  },

  valid "shared contract import is allowed" {
    file p"src/shared/http/client.ts" = """import { Contract } from "@/features/shared-contract/types";""",
    file p"src/features/shared-contract/types.ts" = """export interface Contract {}""",
  },

  valid "shared imports shared" {
    file p"src/shared/http/client.ts" = """import { request } from "./request";""",
    file p"src/shared/http/request.ts" = """export const request = {};""",
  },

  invalid "unmatched repository-like prefix" {
    file p"src/shared/http/client.ts" = """import { x } from "~/missing/thing";""",
    diagnostic(
      message = "Unmatched repository alias prefix in import \"~/missing/thing\" in src/shared/http/client.ts; add [[imports.aliases]] to bantay.toml.",
      severity = "error",
      path = p"src/shared/http/client.ts",
      start_line = 1,
      start_column = 1
    ),
  },

  invalid "invalid absolute import path" {
    file p"src/shared/http/client.ts" = """import { x } from "/abs/path";""",
    diagnostic(
      message = "Import \"/abs/path\" in src/shared/http/client.ts does not resolve inside the repository root.",
      severity = "error",
      path = p"src/shared/http/client.ts",
      start_line = 1,
      start_column = 1
    ),
  },

  invalid "unsupported query suffix" {
    file p"src/shared/http/client.ts" = """import data from "./data.json?raw";""",
    diagnostic(
      message = "Unsupported import specifier \"./data.json?raw\" in src/shared/http/client.ts: query/hash suffixes are not supported.",
      severity = "error",
      path = p"src/shared/http/client.ts",
      start_line = 1,
      start_column = 1
    ),
  },
}
```

## Rust dependency rule test and resolution diagnostics

```bantay
// rules/shared_no_feature_imports_rust.test.bantay
test shared_no_feature_imports_rust {
  invalid "shared imports feature" {
    support file p"src/lib.rs" = """// crate root""",
    file p"src/shared/http/client.rs" = """use crate::features::billing::api;""",
    file p"src/features/billing/api.rs" = """pub fn api() {}""",
    diagnostic(
      message = "Shared code must not import feature code.",
      severity = "warn",
      path = p"src/shared/http/client.rs",
      start_line = 1,
      start_column = 1
    ),
  },

  valid "shared imports shared" {
    support file p"src/lib.rs" = """// crate root""",
    file p"src/shared/http/client.rs" = """use crate::shared::http::request;""",
    file p"src/shared/http/request.rs" = """pub fn request() {}""",
  },

  valid "inline module resolves to enclosing file" {
    support file p"src/lib.rs" = """pub mod inline { pub fn helper() {} }""",
    file p"src/shared/http/client.rs" = """use crate::inline::helper;""",
  },

  invalid "file module layout" {
    support file p"src/lib.rs" = """// crate root""",
    file p"src/shared.rs" = """use crate::features;""",
    file p"src/features.rs" = """pub fn feature() {}""",
    diagnostic(
      message = "Shared code must not import feature code.",
      severity = "warn",
      path = p"src/shared.rs",
      start_line = 1,
      start_column = 1
    ),
  },

  invalid "ambiguous Rust module layout" {
    support file p"src/lib.rs" = """// crate root""",
    file p"src/shared/http/client.rs" = """use crate::features::billing::api;""",
    file p"src/features/billing/api.rs" = """pub fn api() {}""",
    file p"src/features/billing/api/mod.rs" = """pub fn api_mod() {}""",
    diagnostic(
      message = "Ambiguous Rust module \"features::billing::api\" in src/shared/http/client.rs: both src/features/billing/api.rs and src/features/billing/api/mod.rs exist.",
      severity = "error",
      path = p"src/shared/http/client.rs",
      start_line = 1,
      start_column = 1
    ),
  },

  invalid "unresolved repository-local Rust import" {
    support file p"src/lib.rs" = """// crate root""",
    file p"src/shared/http/client.rs" = """use crate::features::missing::Thing;""",
    diagnostic(
      message = "Unresolved repository-local import \"crate::features::missing::Thing\" in src/shared/http/client.rs (tried src/features/missing/Thing.rs, src/features/missing/Thing/mod.rs, src/features/missing.rs, src/features/missing/mod.rs, src/features.rs, src/features/mod.rs).",
      severity = "error",
      path = p"src/shared/http/client.rs",
      start_line = 1,
      start_column = 1
    ),
  },
}
```

Dependency test cases use multi-file target fixtures in a hermetic virtual repository. Multi-file
`diagnostic(...)` assertions require `path`; `output` and `fix_kind` are invalid for dependency
cases. Repository `[[imports.aliases]]` entries are loaded in test mode, and resolution runs against
the virtual repository only. Engine resolution diagnostics are included in the observed diagnostic
list and can be asserted by count or exact message; see
[Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies#resolution-test-matrix)
for the full resolution test matrix, [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing),
and [Testing examples](https://github.com/karlrobeck/bantay/wiki/Examples-Testing).

## Direct-only limits

Dependency rules check direct edges only. A chain `src/shared -> src/util -> src/features` passes the
rule above unless a clause also forbids `src/shared -> src/util` or `src/util -> src/features`.
Dynamic `import()`, CommonJS `require()`, `module.exports`, TypeScript import-equals, and Rust
`extern crate`/macro-generated imports are not edges in v0.1.0. Query/hash specifiers are unsupported
and produce an unsupported-specifier resolution diagnostic. External packages and crates cannot be
banned with repository path clauses.

## Related pages

- [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies)
- [Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax#dependency-rules-dependencies)
- [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing)
- [Testing examples](https://github.com/karlrobeck/bantay/wiki/Examples-Testing)
- [Repository convention examples](https://github.com/karlrobeck/bantay/wiki/Examples-Repository-Conventions)
- [External references](https://github.com/karlrobeck/bantay/wiki/External-References)
