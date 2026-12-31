# Rust examples

These examples target `languages = [rust]`. Diagnostics are reported on the matched UAST node's
span; no fixes are attached (diagnostic-only examples). See
[Rust mapping](https://github.com/karlrobeck/bantay/wiki/Reference-Languages#syntax-to-uast-matrix-rust-typescript-javascript) for the
node kinds used here.

## Ban `dbg!` macros

`dbg!(value)` lowers to `macro_invocation(name = "dbg")`; macro arguments stay raw text.

```bantay
// rules/no_dbg.bantay
rule no_dbg {
  title = "Disallow dbg! macros",
  description = "Remove dbg! before merging.",
  level = "warn",
  languages = [rust],
  pattern macro_invocation(name = "dbg") as $call where {
    register_diagnostic(
      span = $call,
      message = "Remove dbg! before committing."
    )
  }
}
```

Violating code:

```rust
fn total(items: &[i32]) -> i32 {
    dbg!(items.len());
    0
}
```

Reported diagnostic: a warning on `dbg!(items.len())` with the rule's message. A call to a macro
with a different name, such as `println!`, is not matched.

## Avoid `unwrap()` outside test functions

Method calls lower to `call_expression(callee = member_expression(property = identifier(name = ...)))`.
Use `within` to exclude test functions:

```bantay
// rules/no_unwrap_outside_tests.bantay
rule no_unwrap_outside_tests {
  level = "warn",
  description = "Handle errors instead of calling unwrap() in production code.",
  languages = [rust],
  pattern call_expression(
    callee = member_expression(property = identifier(name = "unwrap"))
  ) as $call where {
    ! $call <: within function_definition(name = identifier(name = r"^test_.*")),
    register_diagnostic(
      span = $call,
      message = "Handle the error instead of calling unwrap()."
    )
  }
}
```

Violating code:

```rust
fn load(path: &str) -> String {
    std::fs::read_to_string(path).unwrap()
}

fn test_load() {
    let _ = load("fixture.txt").unwrap();
}
```

The first `unwrap()` is reported; the call inside `test_load` is not, because it is within a
function whose name starts with `test_`. `$call <: within ...` checks ancestors, and `!` negates the
condition.

## Disallow `#[allow(dead_code)]`

Attributes lower to `attribute(name = ..., arguments = ...)`. The `arguments` field is raw text, so
use a regex to match it:

```bantay
// rules/no_allow_dead_code.bantay
rule no_allow_dead_code {
  level = "warn",
  description = "Remove dead code instead of silencing the warning.",
  languages = [rust],
  pattern attribute(name = "allow", arguments = r".*dead_code.*") as $attr where {
    register_diagnostic(
      span = $attr,
      message = "Remove dead code or document why it must stay."
    )
  }
}
```

Violating code:

```rust
#[allow(dead_code)]
fn legacy_helper() {}
```

Reported diagnostic: a warning on `#[allow(dead_code)]`. `#[allow(unused_variables)]` does not
match because `arguments` does not contain `dead_code`. Attribute `arguments` text can include
spacing and multiple lints, which the `.*dead_code.*` regex accommodates.

## Restrict a rule to one file path

Code rules report on a node span (`span = ...`); the target file can be constrained with the
predefined `$program` metavariable and its `path` field. Use a `files` rule for path-only checks.

```bantay
// rules/no_panic_in_lib_root.bantay
rule no_panic_in_lib_root {
  level = "error",
  description = "Library roots should not call panic! directly.",
  languages = [rust],
  pattern macro_invocation(name = "panic") as $call where {
    $program <: program(path = p"src/lib.rs"),
    register_diagnostic(
      span = $call,
      message = "Return a Result from src/lib.rs instead of calling panic!."
    )
  }
}
```

Violating code in `src/lib.rs`:

```rust
pub fn parse(input: &str) -> u32 {
    panic!("invalid input: {input}")
}
```

The `panic!` invocation is reported. The same call in `src/main.rs` is not matched because
`$program`'s `path` does not match `p"src/lib.rs"`.
