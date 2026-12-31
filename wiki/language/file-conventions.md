# File conventions

bantay enforces repository design conventions with **file rules** (`files`) and **layout rules**
(`layout`). Both use path patterns written as `p"..."` literals and operate on normalized
repository-relative paths. File conventions are diagnostics only in v0.1.0.

Typical conventions:

- required files such as `AGENTS.md` at the repository root;
- directory layouts such as vertical slicing (`src/features/**` and `src/shared/**`);
- filename formats such as `{feature}.{type}.{ext}` with placeholder consistency;
- forbidden paths such as log files under `src/`.

## Repository root and path model

- The **repository root** is the directory containing the discovered `bantay.toml`; when no
  configuration file is discovered, it is the Git worktree root, or the current working directory
  outside a Git repository. Discovery is defined in
  [CLI](https://github.com/karlrobeck/bantay/wiki/Reference-CLI#configuration-discovery-and-repository-root).
- Paths are repository-relative, use `/` as the separator, and never have a leading `./` or `/`.
  Directories are named without a trailing `/`.
- Matching is **case-sensitive** on the repository path text, including on case-insensitive
  filesystems.
- `.git/` is always skipped. When the root is inside a Git worktree, Git-ignored paths are skipped.
  Hidden files and directories are included unless excluded.
- Configuration `include` and `exclude` globs filter repository entries for every rule kind
  (`pattern`, `files`, `layout`, and `dependencies` importers) and for `[[schemas]]` mappings (see
  [Rulebase and configuration](https://github.com/karlrobeck/bantay/wiki/Reference-Rulebase)).
  Dependency resolution targets use the full repository file index, including excluded and
  Git-ignored files; see
  [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies).
- Entries are processed in ascending lexicographic path order.
- `files` selects **files only**. `layout` `require` statements match **files or directories**.

## Path patterns

A path pattern is a `p"..."` literal:

```text
p"src/features/{feature}/{feature}.{type}.{ext}"
```

| Element | Matches |
| --- | --- |
| Literal characters | Themselves, case-sensitively |
| `*` | Zero or more characters within one segment, except `/` (matches dots and leading dots) |
| `?` | Exactly one character within one segment, except `/` |
| `**` | As a complete segment: zero or more path segments (including none) |
| `{a,b}` | Alternation between comma-separated literal strings, for example `{ts,tsx}` |
| `{name}` | A **capture** binding `$name` to one or more characters excluding `/` and `.` |

Rules for path patterns:

- A pattern is matched against the **entire** repository-relative path.
- Pattern text cannot be empty, and cannot contain a leading or trailing `/`, empty segments (`//`),
  or `.` / `..` segments.
- Capture names match `[a-z_][a-z0-9_]*`, must not be active or future-reserved keywords, and bind
  metavariables of the same name (`$name`).
- A capture never crosses `/` or `.`, so `{feature}` in `{feature}.{type}.{ext}` matches exactly
  one dot-delimited component of the file name.
- Repeating a capture name is a **backreference**: the later occurrence must match the same text.
  In `src/features/{feature}/{feature}.{type}.{ext}`, the directory name and the first filename
  component must be identical.
- If a capture name is already bound in the enclosing `where` scope (for example from an earlier
  condition), the occurrence in a nested path pattern must equal the bound value.
- Alternation `{a,b}` is for literal alternatives; it does not contain globs or captures, and an
  alternative cannot be `.` or `..`. Capture braces contain only an identifier.
- Matching is deterministic: segments and atoms match left to right, and `*`, `**`, alternations,
  and captures are greedy with backtracking (a longer capture is tried first; a repeated capture's
  backreference can force a shorter earlier capture).
- `**` is recursive only as a complete segment. Elsewhere each `*` is an ordinary segment wildcard,
  so `a**b` matches like `a*b`. Unescaped `[` and `]` are literal characters.
- Escapes inside `p"..."`: `\"`, `\\`, `\*`, `\?`, `\{`, `\}`, `\[`, `\]`. Any other backslash is a
  lexical error.
- `**` matches zero or more segments: `src/**` matches `src` itself and everything beneath it, and
  `src/**/*.log` matches both `src/app.log` and `src/a/b/app.log`.
- `layout` `require` patterns and `dependencies` `from`/`to` patterns accept globs and alternations
  but **not** captures.

## `files` rules

```text
rule <rule_id> {
  level = "...",
  description = "...",
  files p"<selector>" where {
    <conditions>
  }
}
```

- The selector chooses repository files whose path matches.
- Conditions are evaluated in source order and must **all** hold for the rule to report. Express
  violations with a negated condition, followed by `register_diagnostic`.
- Report with `register_diagnostic(path = $filename, message = "...")`, or a `p"..."` path literal
  for the target. `severity` is optional and defaults to the rule's effective level.
- `fix_kind` and `=>` are invalid in file rules. `languages`, `profile`, and `resolve_refs` metadata
  are invalid on file rules.

### Vertical slicing layout

Every file under `src/` must live in a feature slice or the shared tree, and the baseline
directories must exist:

```bantay
rule vertical_slicing_layout {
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
```

A `layout` rule requiring the directories themselves:

```bantay
rule vertical_slicing_roots {
  level = "error",
  description = "Repositories use vertical slicing with features/ and shared/ roots.",
  layout {
    require p"src/features" message = "Add src/features/ for vertical slices.",
    require p"src/shared" message = "Add src/shared/ for shared code."
  }
}
```

### Filename format with captures

Feature files follow `<feature>.<type>.<ext>`. The `{feature}` placeholder must equal the feature
directory name, `{type}` must be one of the allowed kinds, and `{ext}` must be `ts` or `tsx`:

```bantay
rule feature_file_naming {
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
```

How the pattern evaluates for `src/features/billing/billing.component.tsx`:

| Placeholder | Value |
| --- | --- |
| `{feature}` | `billing` (directory), backreferenced as `billing` in the file name |
| `{type}` | `component` (allowed) |
| `{ext}` | `tsx` (allowed) |

`src/features/billing/index.ts` has only two dot-delimited components in its file name, and
`src/features/billing/other.component.tsx` fails the `{feature}` backreference. Both do not match
the guarded pattern, so `not (...)` succeeds and the rule reports a diagnostic.

### Forbidden files

```bantay
rule no_log_files_in_src {
  level = "error",
  description = "Do not commit .log files under src/.",
  files p"src/**/*.log" where {
    register_diagnostic(
      path = $filename,
      message = "Remove log files from src/."
    )
  }
}
```

A `files` rule with only `register_diagnostic` in its `where` block reports on every selected file.

### Using captures in conditions

Captures are metavariables once the path pattern matches. Test them with string patterns, `or`, or
regexes:

```text
$filename <: p"src/features/{feature}/{feature}.{type}.{ext}",
$type <: or { "component", "hook", "util", "test" },
$ext <: r"^(?:ts|tsx)$"
```

## `layout` rules

```text
rule <rule_id> {
  level = "...",
  description = "...",
  layout {
    require p"<path-pattern>" message = "...",
    require p"<path-pattern>"
  }
}
```

- `layout` runs once per repository.
- Each `require` must match at least one repository entry (file or directory). An unmatched item
  reports a diagnostic at the rule's effective level using its `message`, or the rule's description
  when `message` is omitted.
- Concrete required paths (such as `AGENTS.md` or `src/features`) report a path diagnostic targeted
  at that path. Requirements using wildcards are reported at the repository level.
- `require` accepts globs and alternations but not captures.
- Layout rules have no `where` block, no `languages`/`profile`/`resolve_refs`, and no fixes. Layout
  rules never call `register_diagnostic`; unmatched `require` items report automatically.
- In `*.test.bantay` tests, `entries` is the exact virtual repository entry set (no implied parent
  directories); a concrete missing requirement is asserted with its path and a wildcard requirement
  with `path = null`. See [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing)
  and [Testing examples](https://github.com/karlrobeck/bantay/wiki/Examples-Testing).

Required root documentation:

```bantay
rule required_agents_md {
  level = "error",
  description = "Repositories document agent guidance in AGENTS.md.",
  layout {
    require p"AGENTS.md" message = "Add an AGENTS.md at the repository root."
  }
}
```

`p"AGENTS.md"` matches only the root-level file. A nested `packages/app/AGENTS.md` does not satisfy
the requirement; use `p"**/AGENTS.md"` if any depth is acceptable.

## Testing file and layout rules

`files` and `layout` rules are tested in `*.test.bantay` files:

- A `files` test case supplies one concrete `path = p"..."` candidate that must match the rule's
  selector; a non-matching candidate is a validation error. `diagnostic(...)` requires the concrete
  diagnostic `path`.
- A `layout` test case supplies exact `entries = [p"...", ...]`; parent directories are not implied
  and `entries = []` is an empty repository. `diagnostic(path = p"...")` asserts a concrete-path
  diagnostic, while `diagnostic(path = null, ...)` asserts a repository-level wildcard diagnostic.
- Test data is hermetic and never reads repository source files. See
  [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing) and
  [Testing examples](https://github.com/karlrobeck/bantay/wiki/Examples-Testing).

## Limitations in v0.1.0

- File and layout rules report diagnostics only; creating, renaming, or deleting files is not
  supported.
- `files` never selects directories. Directory existence is checked with `layout` `require`;
  empty disallowed directories are not reported.
- There is no per-directory iteration or `exists(...)` predicate in v0.1.0 (`exists` is reserved).
- Captures cannot contain `/` or `.`; use `*` or alternation for segments with dots.
- Path matching is case-sensitive and does not follow symlinks outside the repository.
- A file rule cannot be scoped by language; use path patterns such as `*.{ts,tsx}` instead.
- Dependency `from`/`to` patterns match final repository file paths and reject captures; see
  [Dependencies](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies) for resolution and
  matching limits.
