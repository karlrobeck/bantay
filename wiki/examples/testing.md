# Testing examples

These examples show `*.test.bantay` test files for rule kinds in v0.1.0. Test files contain exactly
one `test <rule_id> { ... }` declaration each; see
[Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing) for the complete test
model and [Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax#test-files) for the
grammar. Each test file block below is a complete independent example; when combining cases for one
rule, place them under one `test` declaration in one file.

## Code rule tests

The rule under test (`rules/no_console_log.bantay`) reports `console.log` and rewrites it to
`logger.info`:

```bantay
// rules/no_console_log.bantay
rule no_console_log {
  title = "Disallow console.log",
  description = "Use the project logger instead of console.log.",
  level = "warn",
  languages = [typescript],
  pattern `console.log($message)` as $call where {
    register_diagnostic(
      span = $call,
      message = "Use logger.info instead of console.log.",
      fix_kind = "safe"
    ),
    $call => `logger.info($message)`
  }
}
```

```bantay
// rules/no_console_log.test.bantay
test no_console_log {
  valid "accepts logger call" {
    path = p"src/app.ts",
    source = """logger.info("ready");""",
  },

  invalid "reports console.log" {
    path = p"src/app.ts",
    source = """console.log("ready");""",
    diagnostic(
      message = "Use logger.info instead of console.log.",
      severity = "warn",
      path = p"src/app.ts",
      start_line = 1,
      start_column = 1,
      fix_kind = "safe"
    ),
    output = """logger.info("ready");""",
  },
}
```

The path extension determines the fixture language (`typescript`). `output` asserts the exact fixed
text; omitting `output` would assert that no rewrite is produced.

## Inline parameterized tests

Rows expand row-wise; `@{argument}` is a placeholder, and `@@{name}` writes a literal `@{name}` in
parameterized template fields:

```bantay
// rules/no_console_log.test.bantay
test no_console_log {
  parameterized invalid "reports console.log with argument" {
    parameters {
      row "string literal" { argument = "\"ready\"" },
      row "identifier" { argument = "value" },
    },
    path = p"src/app.ts",
    source = """console.log(@{argument});""",
    diagnostic(
      message = "Use logger.info instead of console.log.",
      severity = "warn",
      path = p"src/app.ts",
      start_line = 1,
      start_column = 1,
      fix_kind = "safe"
    ),
    output = """logger.info(@{argument});""",
  },
}
```

## External `fixture.json` rows

`rules/no_console_log.fixture.json` supplies shared defaults and one row per case:

```json
{
  "version": "0.1",
  "defaults": { "severity": "warn" },
  "rows": [
    { "name": "string literal", "values": { "argument": "\"ready\"" } },
    { "name": "identifier", "values": { "argument": "value" } }
  ]
}
```

```bantay
// rules/no_console_log.test.bantay
test no_console_log {
  parameterized invalid "uses fixture.json rows" {
    fixture = p"rules/no_console_log.fixture.json",
    path = p"src/app.ts",
    source = """console.log(@{argument});""",
    diagnostic(
      message = "Use logger.info instead of console.log.",
      severity = @{severity},
      path = p"src/app.ts",
      start_line = 1,
      start_column = 1
    ),
    output = """logger.info(@{argument});""",
  },
}
```

## External fixtures with logical and storage paths

`file p"<logical>" from p"<storage>"` loads a repository fixture from `storage` while presenting it
at the `logical` path for `$filename`, path conditions, profile detection, and diagnostic paths.

`tests/fixtures/console_log.ts` contains exactly `console.log("ready");` with no trailing newline:

```typescript
console.log("ready");
```

```bantay
// rules/no_console_log.test.bantay
test no_console_log {
  invalid "loads repository fixture at a logical path" {
    file p"src/app.ts" from p"tests/fixtures/console_log.ts",
    diagnostic(
      message = "Use logger.info instead of console.log.",
      severity = "warn",
      path = p"src/app.ts",
      start_line = 1,
      start_column = 1,
      fix_kind = "safe"
    ),
    output = """logger.info("ready");""",
  },
}
```

## Multi-file pattern tests

Target files are evaluated in ascending repository-relative path order. Multi-file span diagnostics
use `path` to identify the producing file, and multi-file `output` uses a per-file list:

```bantay
// rules/no_console_log.test.bantay
test no_console_log {
  invalid "reports each file" {
    file p"src/a.ts" = """console.log("a");""",
    file p"src/b.ts" = """console.log("b");""",
    diagnostic(
      message = "Use logger.info instead of console.log.",
      severity = "warn",
      path = p"src/a.ts",
      start_line = 1,
      start_column = 1,
      fix_kind = "safe"
    ),
    diagnostic(
      message = "Use logger.info instead of console.log.",
      severity = "warn",
      path = p"src/b.ts",
      start_line = 1,
      start_column = 1,
      fix_kind = "safe"
    ),
    output = [
      file p"src/a.ts" = """logger.info("a");""",
      file p"src/b.ts" = """logger.info("b");""",
    ],
  },
}
```

## Data profile tests

The `openapi_operation_summary` rule uses `profile = openapi` and target languages `json` and
`yaml`. The fixture root `openapi: 3.1.0` triggers content-based `openapi` profile detection;
fixture paths also participate in path-based profile detection (for example `*.schema.json` or
Compose filenames):

```bantay
// rules/openapi_operation_summary.test.bantay
test openapi_operation_summary {
  valid "operation has summary" {
    file p"api/openapi.yaml" = """openapi: 3.1.0
paths:
  /pets:
    get:
      summary: List pets
""",
  },

  invalid "operation missing summary" {
    file p"api/openapi.yaml" = """openapi: 3.1.0
paths:
  /pets:
    get:
      responses: {}
""",
    diagnostic(
      message = "Add a summary to this operation.",
      severity = "warn",
      path = p"api/openapi.yaml"
    ),
  },
}
```

## Data schema tests with a support file

The rule under test uses `schema(...)`; the schema file is supplied as a virtual `support file` and
is not evaluated as a target document:

```bantay
// rules/schema_name_string.bantay
rule schema_name_string {
  level = "error",
  description = "Application objects declare a string name.",
  languages = [json],
  pattern jp"$" as $doc where {
    ! $doc <: schema(file = p"schemas/app.schema.json"),
    register_diagnostic(span = $doc, message = "Application name must be a string.")
  }
}
```

```bantay
// rules/schema_name_string.test.bantay
test schema_name_string {
  invalid "name is not a string" {
    file p"config/app.json" = """{ "name": 1 }""",
    support file p"schemas/app.schema.json" = """{
      "$schema": "https://json-schema.org/draft/2020-12/schema",
      "type": "object",
      "properties": { "name": { "type": "string" } },
      "required": ["name"]
    }""",
    diagnostic(
      message = "Application name must be a string.",
      severity = "error",
      path = p"config/app.json"
    ),
  },
}
```

## Markup tests

```bantay
// rules/html_img_requires_alt.bantay
rule html_img_requires_alt {
  level = "warn",
  description = "Every HTML image must have an alt attribute.",
  languages = [html],
  pattern xp"//img[not(@alt)]" as $image where {
    register_diagnostic(span = $image, message = "Add an alt attribute to every image.")
  }
}
```

```bantay
// rules/html_img_requires_alt.test.bantay
test html_img_requires_alt {
  invalid "image missing alt" {
    path = p"src/page.html",
    source = """<!DOCTYPE html><img src="logo.png">""",
    diagnostic(
      message = "Add an alt attribute to every image.",
      severity = "warn",
      path = p"src/page.html"
    ),
  },
}
```

## `files` rule tests

A `files` test case supplies one concrete candidate path that must match the rule's selector:

```bantay
// rules/vertical_slicing_layout.test.bantay
test vertical_slicing_layout {
  valid "feature file" {
    path = p"src/features/billing/billing.component.tsx",
  },

  invalid "misplaced file" {
    path = p"src/utils/helper.ts",
    diagnostic(
      path = p"src/utils/helper.ts",
      message = "Move this file under src/features/ or src/shared/.",
      severity = "warn"
    ),
  },
}
```

## `layout` rule tests and `path = null`

`entries` is the exact virtual repository entry set; parent directories are not implied. A concrete
missing requirement uses its path, while a wildcard requirement uses `path = null` to assert a
repository-level diagnostic.

```bantay
// rules/repository_baseline.bantay
rule repository_baseline {
  level = "error",
  description = "Repositories provide agent guidance and vertical-slice roots.",
  layout {
    require p"AGENTS.md" message = "Add an AGENTS.md at the repository root.",
    require p"src/features" message = "Add src/features/ for vertical slices.",
    require p"src/shared" message = "Add src/shared/ for shared code."
  }
}
```

```bantay
// rules/repository_baseline.test.bantay
test repository_baseline {
  valid "baseline present" {
    entries = [p"AGENTS.md", p"src/features", p"src/shared"],
  },

  invalid "missing shared root" {
    entries = [p"AGENTS.md", p"src/features"],
    diagnostic(
      path = p"src/shared",
      message = "Add src/shared/ for shared code.",
      severity = "error"
    ),
  },
}
```

```bantay
// rules/test_files_exist.bantay
rule test_files_exist {
  level = "error",
  description = "Repositories include at least one test file.",
  layout {
    require p"tests/**/*.test.ts" message = "Add at least one test file."
  }
}
```

```bantay
// rules/test_files_exist.test.bantay
test test_files_exist {
  invalid "no test files" {
    entries = [p"src/app.ts"],
    diagnostic(
      path = null,
      message = "Add at least one test file.",
      severity = "error"
    ),
  },
}
```

## Deterministic CLI output

For the single-file code tests above:

```text
$ bantay test rules/no_console_log.test.bantay
rules/no_console_log.test.bantay
  PASS  accepts logger call
  PASS  reports console.log

2 passed, 0 failed
```

For the external `fixture.json` parameterized test file (an alternate test file for the same rule):

```text
$ bantay test rules/no_console_log.test.bantay
rules/no_console_log.test.bantay
  PASS  uses fixture.json rows [string literal]
  PASS  uses fixture.json rows [identifier]

2 passed, 0 failed
```

## Related pages

- [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing)
- [Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax#test-files)
- [Dependency examples](https://github.com/karlrobeck/bantay/wiki/Examples-Dependencies)
- [Repository convention examples](https://github.com/karlrobeck/bantay/wiki/Examples-Repository-Conventions)
