# TypeScript and JavaScript examples

These examples target `typescript` and/or `javascript`. The node kinds used here are defined in
[UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST) and mapped for these languages in
[Supported languages](https://github.com/karlrobeck/bantay/wiki/Reference-Languages#syntax-to-uast-matrix-rust-typescript-javascript).

## Replace `console.log` in both languages

A multi-language rule with a safe fix uses one language arm per target language:

```bantay
// rules/no_console_log.bantay
rule no_console_log {
  title = "Disallow console.log",
  description = "Use the project logger instead of console.log.",
  level = "warn",
  languages = [typescript, javascript],
  pattern or {
    typescript"console.log($message)" as $call where {
      register_diagnostic(
        span = $call,
        message = "Use logger.info instead of console.log.",
        fix_kind = "safe"
      ),
      $call => typescript"logger.info($message)"
    },
    javascript"console.log($message)" as $call where {
      register_diagnostic(
        span = $call,
        message = "Use logger.info instead of console.log.",
        fix_kind = "safe"
      ),
      $call => javascript"logger.info($message)"
    }
  }
}
```

Violating input in `src/app.ts`:

```typescript
console.log("ready");
```

Violating input in `src/legacy.js`:

```javascript
console.log("ready");
```

Each file reports one warning on its `console.log` call and offers a safe fix to
`logger.info("ready");`. The `typescript` arm only runs on TypeScript files and the `javascript` arm
only on JavaScript files.

## Disallow the `any` type

Keyword types lower to `type_reference`, so `any` is matched by name:

```bantay
// rules/no_explicit_any.bantay
rule no_explicit_any {
  level = "warn",
  description = "Avoid the any type.",
  languages = [typescript],
  pattern type_reference(name = "any") as $node where {
    register_diagnostic(
      span = $node,
      message = "Use unknown or a specific type instead of any."
    )
  }
}
```

Violating code:

```typescript
function parse(input: any): any {
  return input;
}
```

The rule reports two warnings: one on the parameter's `any` and one on the return type's `any`,
because the pattern is tested at every UAST node.

## Disallow `var`

`let`, `const`, and `var` lower to `variable_declaration` with a `kind` field:

```bantay
// rules/no_var.bantay
rule no_var {
  level = "warn",
  description = "Use let or const instead of var.",
  languages = [typescript, javascript],
  pattern variable_declaration(kind = "var") as $decl where {
    register_diagnostic(
      span = $decl,
      message = "Replace var with let or const."
    )
  }
}
```

Violating code:

```javascript
var total = 0;
```

One warning is reported on `var total = 0;`. `let total = 0;` and `const total = 0;` do not match.

## Loose equality except against `null`

Conditions filter node patterns. This rule allows `== null` / `!= null` and reports other loose
comparisons:

```bantay
// rules/no_loose_equality.bantay
rule no_loose_equality {
  level = "warn",
  description = "Prefer strict equality.",
  languages = [typescript, javascript],
  pattern binary_expression(operator = $op, left = $lhs, right = $rhs) as $expr where {
    $op <: or { "==", "!=" },
    ! $lhs <: literal(kind = "null"),
    ! $rhs <: literal(kind = "null"),
    register_diagnostic(
      span = $expr,
      message = "Use === or !== instead of == or !=."
    )
  }
}
```

Violating code:

```javascript
if (value == "ready") { /* report */ }
if (value == null) { /* allowed */ }
```

Only the first comparison is reported: `$op` is bound to the operator text, and `$lhs`/`$rhs` are
checked against `literal(kind = "null")`.

## Exclude generated files with configuration

Use `bantay.toml` to skip generated trees for all rules:

```toml
version = "0.1"
rulebase = ["rules"]
exclude = ["dist/**", "generated/**", "node_modules/**"]
```

Selected files for pattern rules are those matching `include` (default all), not matching `exclude`,
not `.git/` entries, not Git-ignored when the root is inside a Git worktree, and in a language
allowed by the rule and configuration.
