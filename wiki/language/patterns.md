# Patterns

Patterns are the core of bantay's code rules. A pattern describes the structure to match, can bind
captured values to metavariables, can be constrained by `where` conditions, and can rewrite the
matched code. Patterns appear in the `pattern` body of code rules, as the right-hand side of `<:`
conditions, as node-pattern field values, and in the `where` conditions of file rules.

The grammar is defined in [Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax).

## Code snippets

A **snippet** is source code in the target language that bantay parses and compares structurally.
Formatting and trivia do not matter, and equivalent syntax in the supported language matches.

- **Backtick snippets** use `` `...` `` and may span lines. They are parsed in the rule's language
  and are allowed only when the rule's effective language set has exactly one language.
  Inside a snippet, `\``, `\$`, and `\\` escape a backtick, a dollar sign, and a backslash; all other
  backslashes are passed through verbatim.
- **Language-tagged snippets** use a language identifier immediately followed by a double-quoted
  string, for example `typescript"console.log($message)"`. They may appear in rules that target
  several languages. Escapes are `\"`, `\$`, and `\\`; all other backslashes are passed through
  verbatim. They are single-line.

```bantay
rule no_eval {
  level = "warn",
  description = "Do not call eval.",
  languages = [typescript],
  pattern `eval($code)` as $call where {
    register_diagnostic(span = $call, message = "Avoid eval(); it executes arbitrary code.")
  }
}
```

The same rule written with a language-tagged snippet:

```bantay
rule no_eval_tagged {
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
```

Snippets are lowered to the same [UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST)
as hand-written node patterns, so snippet and node patterns can be mixed in one rule.

## Metavariables

Metavariables capture parts of the matched structure.

| Form | Meaning |
| --- | --- |
| `$name` | Named capture; identifiers match `[A-Za-z_][A-Za-z0-9_]*` |
| `${name}` | Braced named capture, used for clarity next to adjacent text |
| `$_` | Anonymous capture; matches any value without binding it |
| `$...` | Spread capture; matches zero or more nodes where a list is accepted |
| `$program` | Predefined: the file's root `program` UAST node |
| `$filename` | Predefined: the file's repository-relative POSIX path (a path value) |

- Metavariables are scoped to the whole rule. Once bound, a metavariable keeps its value; reusing
  a metavariable in a pattern requires the same structure (or text for string/path captures).
- `bubble { ... }` starts a fresh metavariable scope. `bubble($x, $y) { ... }` lets the listed
  metavariables keep their outer values inside the bubble.
- Metavariable names beginning with `$bantay_` are reserved.
- Path pattern captures (for example `{feature}` in `p"src/features/{feature}/..."`) bind
  metavariables of the same name (`$feature`) for use in `where` conditions.

A metavariable used more than once matches only identical structure:

```bantay
rule self_comparison {
  level = "warn",
  description = "A value compared with itself is always equal.",
  languages = [typescript, javascript],
  pattern binary_expression(left = $x, operator = $op, right = $x) as $expr where {
    $op <: or { "==", "===", "!=", "!==" },
    register_diagnostic(span = $expr, message = "This comparison compares a value with itself.")
  }
}
```

## UAST node patterns

Node patterns match UAST nodes by kind and named fields:

```text
kind(field = pattern, other_field = pattern)
```

- Omitting a field matches any value for it; `kind()` matches any node of that kind.
- Node kinds and fields are defined in
  [UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST).
- Field values can be any pattern: literals, metavariables, nested node patterns, snippets, regexes,
  path patterns, or combinators.
- `program(...)` matches the root node; `$program` is the same node as a metavariable.

```bantay
rule no_unwrap {
  level = "warn",
  description = "Avoid unwrap(); handle the error explicitly.",
  languages = [rust],
  pattern call_expression(
    callee = member_expression(property = identifier(name = "unwrap"))
  ) as $call where {
    register_diagnostic(span = $call, message = "Handle the error instead of calling unwrap().")
  }
}
```

Node patterns work identically across every language that produces the matching UAST kind:

```bantay
rule short_function_names {
  level = "warn",
  description = "Function names need at least two characters.",
  languages = [rust, typescript, javascript],
  pattern function_definition(name = identifier(name = r"^.$")) as $fn where {
    register_diagnostic(span = $fn, message = "Use a descriptive function name.")
  }
}
```

## Combinators and modifiers

| Pattern | Meaning |
| --- | --- |
| `and { p1, p2, ... }` | Matches when every pattern matches the same value |
| `or { p1, p2, ... }` | Matches when any pattern matches |
| `not p` | Matches when `p` does **not** match |
| `maybe p` | Tries `p`; always matches, binding metavariables if `p` matched |
| `any { p }` | List pattern: matches zero or more elements matching `p` |
| `some { p }` | List pattern: requires at least one element matching `p` |
| `every { p }` | List pattern: requires every element to match `p` |
| `contains p` | Matches a node with a descendant matching `p` |
| `within p` | Matches a node whose ancestor matches `p` |
| `after p` | Matches a node that occurs after a node matching `p` in source order |
| `before p` | Matches a node that occurs before a node matching `p` in source order |
| `if (condition) p1 else p2` | Matches `p1` when the condition holds, otherwise `p2` |
| `bubble { p }` | Evaluates `p` in a fresh metavariable scope |
| `bubble($x, ...) { p }` | Fresh scope with `$x, ...` inherited from the outer scope |
| `sequential { p1, p2, ... }` | Top-level only: applies patterns to the file in order |
| `range(start_line = ..., end_line = ..., start_column = ..., end_column = ...)` | Matches nodes intersecting a 1-based line/column range |
| `limit N` | Caps matches of the preceding pattern to the first `N` matches per file |
| `p as $x` | Binds the value matched by `p` to `$x` |
| `p where { conditions }` | Restricts `p` to matches satisfying the conditions |

Examples:

```text
or { `console.log($_)`, `console.warn($_)` }
```

```bantay
rule no_any_parameters {
  level = "warn",
  description = "Avoid parameters typed as any.",
  languages = [typescript],
  pattern function_definition(parameters = $params) as $fn where {
    $params <: some { parameter(type = type_reference(name = "any")) },
    register_diagnostic(span = $fn, message = "Avoid parameters typed as any.")
  }
}
```

```bantay
rule no_console_in_main {
  level = "warn",
  description = "Do not log from the entry function.",
  languages = [typescript],
  pattern `console.log($message)` as $call where {
    $call <: within function_definition(name = identifier(name = "main")),
    register_diagnostic(span = $call, message = "Do not log from main().")
  }
}
```

`sequential` applies its steps in order and is only valid as the top-level pattern. Use `bubble`
inside `contains` when the same inner pattern should match repeatedly without retaining bindings
from earlier matches:

```text
contains bubble {
  `console.log($message)` as $call where {
    register_diagnostic(span = $call, message = "Remove debug logging."),
    $call => .
  }
}
```

## Conditions in `where`

A `where { ... }` block contains comma-separated conditions; all must hold for the enclosing pattern
to match. Conditions are evaluated in order.

| Condition | Meaning |
| --- | --- |
| `$x <: p` | Matches the value bound to `$x` against pattern `p` |
| `! condition` | Negates a condition |
| `and { c1, c2 }` | True when every condition holds |
| `or { c1, c2 }` | True when any condition holds |
| `if (c1) { c2 } else { c3 }` | Runs `c2` when `c1` holds, otherwise `c3` |
| `$x = value` | Assigns a value to a metavariable |
| `$x += value` | Appends to a list or concatenates a string bound to `$x` |
| `$x => p` or `$x => .` | Rewrites the value(s) bound to `$x`; `.` deletes them |
| `register_diagnostic(...)` | Reports a diagnostic when evaluation reaches this condition |

String patterns compare the full text of the value. Regex patterns must match the full text.
Path patterns in conditions are described in
[File conventions](https://github.com/karlrobeck/bantay/wiki/Language-File-Conventions).

```bantay
rule no_loose_equality {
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
```

`literal(kind = "null")` matches a null literal node; the `null` keyword is the null value used in
values and assignments, not a node pattern.

## Rewrites and fixes

- `pattern => replacement` rewrites each matched source span using `replacement`. The replacement is
  a snippet, a metavariable bound to a snippet or text, or a language-tagged snippet.
- `pattern => .` deletes the matched span.
- Rewrites are usable anywhere a pattern or condition is valid. In a `where` block the left side
  must be a metavariable: `$call => `logger.info($message)``.
- Fixes apply only to code rules. `fix_kind = "safe"` marks a semantic-preserving fix; `fix_kind =
  "unsafe"` (the default) marks a fix that may change behavior. `fix_kind` is passed to
  `register_diagnostic`.
- In a rule targeting several languages, use a language-tagged replacement scoped to the matching
  language arm. A rewrite whose language tag does not match the current file does not apply.

```bantay
rule prefer_logger {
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
```

Fixes replace source spans; they do not reformat the surrounding file and do not preserve comments
inside the replaced span. Cross-file edits, creating files, and renaming files are outside v0.1.0.

## Regex patterns

A regex literal is written `r"..."` and uses Rust regular-expression syntax. The regex body is
passed to the engine verbatim; `\"` is the only escape recognized by the lexer and denotes a literal
quote character. Regexes match against the **entire** text of the value; include `.*` (or anchor
appropriately) when matching part of a value.

Optional capture names after the literal bind captured groups to metavariables:

```bantay
rule hard_coded_url {
  level = "warn",
  description = "Route URL literals through the API client.",
  languages = [typescript],
  pattern literal(kind = "string", value = $value) as $node where {
    $value <: r"^\"https?://(.*)\"$"($url),
    register_diagnostic(span = $node, message = "Avoid hard-coded URLs; use the API client.")
  }
}
```

`$url` is bound to the text matched by the first capture group. Captures are positional.

## Path patterns in conditions

Path patterns match normalized repository paths and bind captures:

```text
$filename <: p"src/features/{feature}/{feature}.{type}.{ext}",
$type <: or { "component", "hook", "util", "test" }
```

A complete naming-convention rule that reports files which do **not** match the pattern is shown in
[File conventions](https://github.com/karlrobeck/bantay/wiki/Language-File-Conventions).

See [File conventions](https://github.com/karlrobeck/bantay/wiki/Language-File-Conventions) for the
path pattern language, capture rules, and file-rule semantics.

## Values and lists

- Strings are double-quoted literals with escapes (`\"`, `\\`, `\n`, `\r`, `\t`, `\0`, `\u{HEX}`).
- Numbers are integers (`10`) or decimals (`1.5`); a leading `-` makes a negative number.
- Booleans are `true` and `false`; the null value is `null`.
- Lists are written `[...]` and may contain values, patterns, or metavariables. List indexing uses
  `$list[0]`; negative indices count from the end. `$list += value` appends to a list.
- Lists are matched with the list quantifiers `any { ... }`, `some { ... }`, and `every { ... }`.
