//! Rule and test fixtures adapted from the v0.1.0 wiki examples.
//!
//! Sources: `wiki/language/overview.md`, `wiki/examples/testing.md`,
//! `wiki/examples/dependencies.md`, and `wiki/examples/repository-conventions.md`.
//! Whitespace follows the published blocks; fixtures are parsed syntactically only because rule
//! validation happens in a later layer.

pub const NO_CONSOLE_LOG: &str = r#"rule no_console_log {
  title = "Disallow console.log",
  description = "Use the project logger instead of console.log.",
  level = "warn",
  languages = [typescript],
  pattern `console.log($message)` as $call where {
    register_diagnostic(
      span = $call,
      message = "Use logger.info instead of console.log.",
      severity = "warn",
      fix_kind = "safe"
    ),
    $call => `logger.info($message)`
  }
}
"#;

pub const NO_EVAL: &str = r#"rule no_eval {
  level = "warn",
  description = "Do not call eval.",
  languages = [typescript],
  pattern `eval($code)` as $call where {
    register_diagnostic(span = $call, message = "Avoid eval(); it executes arbitrary code.")
  }
}
"#;

pub const NO_EVAL_TAGGED: &str = r#"rule no_eval_tagged {
  level = "warn",
  description = "Do not call eval.",
  languages = [typescript, javascript],
  pattern or {
    typescript"eval($code)" as $call,
    javascript"eval($code)" as $call
  } where {
    register_diagnostic(span = $call, message = "Avoid eval(); it executes arbitrary code.")
  }
}
"#;

pub const SELF_COMPARISON: &str = r#"rule self_comparison {
  level = "warn",
  description = "A value compared with itself is always equal.",
  languages = [typescript, javascript],
  pattern binary_expression(left = $x, operator = $op, right = $x) as $expr where {
    $op <: or { "==", "===", "!=", "!==" },
    register_diagnostic(span = $expr, message = "This comparison compares a value with itself.")
  }
}
"#;

pub const NO_UNWRAP: &str = r#"rule no_unwrap {
  level = "warn",
  description = "Avoid unwrap(); handle the error explicitly.",
  languages = [rust],
  pattern call_expression(
    callee = member_expression(property = identifier(name = "unwrap"))
  ) as $call where {
    register_diagnostic(span = $call, message = "Handle the error instead of calling unwrap().")
  }
}
"#;

pub const SHORT_FUNCTION_NAMES: &str = r#"rule short_function_names {
  level = "warn",
  description = "Function names need at least two characters.",
  languages = [rust, typescript, javascript],
  pattern function_definition(name = identifier(name = r"^.$")) as $fn where {
    register_diagnostic(span = $fn, message = "Use a descriptive function name.")
  }
}
"#;

pub const DATA_OBJECT_REQUIRES_NAME: &str = r#"rule data_object_requires_name {
  level = "warn",
  description = "Data objects must declare a name field.",
  languages = [json],
  pattern mapping(entries = $entries) as $object where {
    ! $entries <: some { entry(key = scalar(value = "name")) },
    register_diagnostic(span = $object, message = "Add a name field.")
  }
}
"#;

pub const HTML_BUTTON_REQUIRES_TYPE: &str = r#"rule html_button_requires_type {
  level = "warn",
  description = "Buttons need an explicit type.",
  languages = [html],
  pattern xp"//button" as $button where {
    ! $button <: element(attributes = some { attribute(name = "type") }),
    register_diagnostic(span = $button, message = "Add a type attribute to every button.")
  }
}
"#;

pub const OPENAPI_OPERATION_SUMMARY: &str = r#"rule openapi_operation_summary {
  level = "warn",
  description = "Every operation needs a summary.",
  profile = openapi,
  languages = [json, yaml],
  pattern jp"$.paths.*[?(@property == 'get' || @property == 'post')]" as $operation where {
    ! $operation <: jp"$.summary",
    register_diagnostic(span = $operation, message = "Add a summary to this operation.")
  }
}
"#;

pub const LOWERCASE_PATH_KEYS: &str = r#"rule lowercase_path_keys {
  level = "warn",
  description = "OpenAPI path keys use lowercase segments.",
  profile = openapi,
  languages = [json, yaml],
  pattern jp"$.paths.*~" as $key where {
    $key <: scalar(value = $name),
    $name <: not r"^/[a-z0-9/{}._-]*$",
    register_diagnostic(span = $key, message = "Use a lowercase path key.")
  }
}
"#;

pub const HTML_IMG_REQUIRES_ALT: &str = r#"rule html_img_requires_alt {
  level = "warn",
  description = "Images need alt text.",
  languages = [html],
  pattern xp"//img[not(@alt)]" as $img where {
    register_diagnostic(span = $img, message = "Add an alt attribute to every image.")
  }
}
"#;

pub const OPENAPI_MATCHES_SCHEMA: &str = r#"rule openapi_matches_schema {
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
"#;

pub const HARD_CODED_URL: &str = r#"rule hard_coded_url {
  level = "warn",
  description = "Route URL literals through the API client.",
  languages = [typescript],
  pattern literal(kind = "string", value = $value) as $node where {
    $value <: r"^\"https?://(.*)\"$"($url),
    register_diagnostic(span = $node, message = "Avoid hard-coded URLs; use the API client.")
  }
}
"#;

pub const NO_ANY_PARAMETERS: &str = r#"rule no_any_parameters {
  level = "warn",
  description = "Avoid parameters typed as any.",
  languages = [typescript],
  pattern function_definition(parameters = $params) as $fn where {
    $params <: some { parameter(type = type_reference(name = "any")) },
    register_diagnostic(span = $fn, message = "Avoid parameters typed as any.")
  }
}
"#;

pub const NO_CONSOLE_IN_MAIN: &str = r#"rule no_console_in_main {
  level = "warn",
  description = "Do not log from the entry function.",
  languages = [typescript],
  pattern `console.log($message)` as $call where {
    $call <: within function_definition(name = identifier(name = "main")),
    register_diagnostic(span = $call, message = "Do not log from main().")
  }
}
"#;

pub const NO_LOOSE_EQUALITY: &str = r#"rule no_loose_equality {
  level = "warn",
  description = "Prefer strict equality.",
  languages = [typescript, javascript],
  pattern binary_expression(operator = $op, left = $lhs, right = $rhs) as $expr where {
    $op <: or { "==", "!=" },
    ! $lhs <: literal(kind = "null"),
    ! $rhs <: literal(kind = "null"),
    register_diagnostic(span = $expr, message = "Use === or !== instead of == or !=.")
  }
}
"#;

pub const PREFER_LOGGER: &str = r#"rule prefer_logger {
  level = "warn",
  description = "Replace console.log with the project logger.",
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
"#;

pub const REQUIRED_AGENTS_MD: &str = r#"rule required_agents_md {
  level = "error",
  description = "Repositories document agent guidance in AGENTS.md.",
  layout {
    require p"AGENTS.md" message = "Add an AGENTS.md at the repository root."
  }
}
"#;

pub const VERTICAL_SLICING_ROOTS: &str = r#"rule vertical_slicing_roots {
  level = "error",
  description = "Repositories use vertical slicing with features/ and shared/ roots.",
  layout {
    require p"src/features" message = "Add src/features/ for vertical slices.",
    require p"src/shared" message = "Add src/shared/ for shared code."
  }
}
"#;

pub const VERTICAL_SLICING_LAYOUT: &str = r#"rule vertical_slicing_layout {
  level = "warn",
  description = "Source files live under src/features/ or src/shared/.",
  files p"src/**" where {
    ! $filename <: or { p"src/features/**", p"src/shared/**" },
    register_diagnostic(
      path = $filename,
      message = "Move this file under src/features/ or src/shared/."
    )
  }
}
"#;

pub const FEATURE_FILE_NAMING: &str = r#"rule feature_file_naming {
  level = "warn",
  description = "Feature files follow <feature>.<type>.<ext>.",
  files p"src/features/**" where {
    $filename <: not (p"src/features/{feature}/{feature}.{type}.{ext}" where {
      $type <: or { "component", "hook", "util", "test" },
      $ext <: or { "ts", "tsx" }
    }),
    register_diagnostic(
      path = $filename,
      message = "Rename to <feature>.<type>.<ext>, for example billing.component.tsx."
    )
  }
}
"#;

pub const NO_LOG_FILES_IN_SRC: &str = r#"rule no_log_files_in_src {
  level = "error",
  description = "Do not commit .log files under src/.",
  files p"src/**/*.log" where {
    register_diagnostic(
      path = $filename,
      message = "Remove log files from src/."
    )
  }
}
"#;

pub const SHARED_NO_FEATURE_IMPORTS: &str = r#"rule shared_no_feature_imports {
  level = "warn",
  description = "Shared code must not depend on feature code.",
  languages = [typescript, javascript],
  dependencies {
    forbid from p"src/shared/**" to p"src/features/**"
      message = "Shared code must not import feature code.",
    allow from p"src/shared/**" to p"src/features/shared-contract/**",
  }
}
"#;

pub const SHARED_NO_FEATURE_IMPORTS_RUST: &str = r#"rule shared_no_feature_imports_rust {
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
"#;

pub const TEST_NO_CONSOLE_LOG: &str = r#"test no_console_log {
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
"#;

pub const TEST_PARAMETERIZED_INLINE: &str = r#"test no_console_log {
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
"#;

pub const TEST_PARAMETERIZED_FIXTURE: &str = r#"test no_console_log {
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
"#;

pub const TEST_EXTERNAL_FIXTURE: &str = r#"test no_console_log {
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
"#;

pub const TEST_MULTI_FILE_OUTPUT: &str = r#"test no_console_log {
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
"#;

pub const SCHEMA_NAME_STRING: &str = r#"rule schema_name_string {
  level = "error",
  description = "Application objects declare a string name.",
  languages = [json],
  pattern jp"$" as $doc where {
    ! $doc <: schema(file = p"schemas/app.schema.json"),
    register_diagnostic(span = $doc, message = "Application name must be a string.")
  }
}
"#;

pub const TEST_DATA_PROFILE: &str = r#"test openapi_operation_summary {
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
"#;

pub const TEST_SCHEMA_SUPPORT_FILE: &str = r#"test schema_name_string {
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
"#;

pub const TEST_MARKUP_HTML: &str = r#"test html_img_requires_alt {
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
"#;

pub const TEST_FILES_RULE: &str = r#"test vertical_slicing_layout {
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
"#;

pub const REPOSITORY_BASELINE: &str = r#"rule repository_baseline {
  level = "error",
  description = "Repositories provide agent guidance and vertical-slice roots.",
  layout {
    require p"AGENTS.md" message = "Add an AGENTS.md at the repository root.",
    require p"src/features" message = "Add src/features/ for vertical slices.",
    require p"src/shared" message = "Add src/shared/ for shared code."
  }
}
"#;

pub const TEST_LAYOUT_ENTRIES: &str = r#"test repository_baseline {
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
"#;

pub const TEST_LAYOUT_PATH_NULL: &str = r#"test test_files_exist {
  invalid "no test files" {
    entries = [p"src/app.ts"],
    diagnostic(
      path = null,
      message = "Add at least one test file.",
      severity = "error"
    ),
  },
}
"#;

pub const TEST_DEPENDENCY: &str = r#"test shared_no_feature_imports {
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
}
"#;
