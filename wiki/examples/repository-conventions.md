# Repository convention examples

These rules enforce repository design conventions for a vertical-slicing codebase:

- `AGENTS.md` must exist at the repository root.
- Source code lives under `src/features/**` or `src/shared/**`.
- Feature files follow `<feature>.<type>.<ext>`, where the feature directory name matches the
  filename placeholder.
- Log files are not committed under `src/`.

All examples are diagnostics only, as required for file conventions in v0.1.0. Path syntax and
semantics are defined in
[File conventions](https://github.com/karlrobeck/bantay/wiki/Language-File-Conventions).

## Layout

```text
repository-root/
├── AGENTS.md
├── bantay.toml
├── rules/
│   ├── feature_file_naming.bantay
│   ├── no_log_files_in_src.bantay
│   ├── required_agents_md.bantay
│   ├── vertical_slicing_layout.bantay
│   └── vertical_slicing_roots.bantay
└── src/
    ├── features/
    │   └── billing/
    │       ├── billing.component.tsx
    │       └── billing.util.ts
    └── shared/
        └── http.client.ts
```

## Configuration

```toml
# bantay.toml
version = "0.1"
rulebase = ["rules"]
languages = ["rust", "typescript", "javascript"]
exclude = ["target/**", "node_modules/**", "dist/**", ".git/**"]
```

`include` and `exclude` filter repository entries for every rule kind (pattern, `files`, and
`layout`) and for `[[schemas]]` mappings. The repository root
is the directory containing `bantay.toml`; all `p"..."` paths are relative to it.

## 1. Require `AGENTS.md` at the root

```bantay
// rules/required_agents_md.bantay
rule required_agents_md {
  level = "error",
  description = "Repositories document agent guidance in AGENTS.md.",
  layout {
    require p"AGENTS.md" message = "Add an AGENTS.md at the repository root."
  }
}
```

- `p"AGENTS.md"` matches exactly the root-level entry.
- A file at `packages/api/AGENTS.md` does not satisfy the requirement. To require `AGENTS.md` at any
  depth, use `require p"**/AGENTS.md"` (a wildcard requirement reported at repository level).
- When the file is missing, the rule reports an error at `AGENTS.md` with the given message.

## 2. Require vertical-slice roots

```bantay
// rules/vertical_slicing_roots.bantay
rule vertical_slicing_roots {
  level = "error",
  description = "Repositories use vertical slicing with features/ and shared/ roots.",
  layout {
    require p"src/features" message = "Add src/features/ for vertical slices.",
    require p"src/shared" message = "Add src/shared/ for shared code."
  }
}
```

`layout require` matches files or directories, so `p"src/features"` is satisfied by the directory
entry `src/features`. If either directory is missing, the rule reports an error targeted at the
missing path.

## 3. Restrict `src/` to feature and shared trees

```bantay
// rules/vertical_slicing_layout.bantay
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

- The selector `p"src/**"` matches every file under `src/` at any depth.
- `$filename` is the file's repository-relative path. `! $filename <: or { ... }` holds when the file
  is **not** under an allowed tree.
- Each violating file gets one warning targeted at its path.

For example, `src/utils/format.ts` is reported; `src/features/billing/billing.util.ts` and
`src/shared/http.client.ts` are not. Empty disallowed directories are not reported because `files`
selects files only.

## 4. Enforce `{feature}.{type}.{ext}` feature filenames

```bantay
// rules/feature_file_naming.bantay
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

Path breakdown for `src/features/billing/billing.component.tsx`:

| Pattern piece | Match |
| --- | --- |
| `src/features/` | Literal directory prefix |
| `{feature}` (directory) | `billing` |
| `/{feature}` (file name start) | Backreference: must equal `billing` |
| `.{type}` | `component`, checked against the allowed set |
| `.{ext}` | `tsx`, checked against the allowed set |

| File path | Outcome |
| --- | --- |
| `src/features/billing/billing.component.tsx` | Matches guarded pattern; no diagnostic |
| `src/features/billing/billing.util.ts` | Matches; `util` and `ts` are allowed |
| `src/features/billing/other.component.tsx` | `{feature}` backreference mismatch; reported |
| `src/features/billing/index.ts` | Only two file components; pattern fails; reported |
| `src/features/billing/billing.view.tsx` | `view` is not an allowed `{type}`; reported |
| `src/features/billing/billing.component.js` | `js` is not an allowed `{ext}`; reported |

Captures never cross `/` or `.`, so `{type}` is a single filename component: `billing.test.tsx` has
type `test`, not `test.tsx`. The negation wraps the path pattern **and** its `where` guard, so a file
is reported when either the format fails or the captured `{type}`/`{ext}` is disallowed.

## 5. Forbid log files under `src/`

```bantay
// rules/no_log_files_in_src.bantay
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

- `**` matches zero or more segments, so `src/**/*.log` matches both `src/app.log` and
  `src/features/billing/debug.log`.
- The `where` block has only `register_diagnostic`, so every selected file is reported.
- The rule reports an error targeted at each matching file path.

## Notes

- All five rules live in one rulebase and share `bantay.toml`.
- File and layout rules do not set `languages`, `profile`, or `resolve_refs` and do not accept
  fixes (`fix_kind`, `=>`). Layout rules never call `register_diagnostic`; unmatched `require` items
  report automatically.
- To allow generated files under `src/`, add a narrower exclusion or adjust the path patterns;
  `exclude` applies to layout requirements too.
- `layout require` patterns cannot contain captures; use captures only in `files` selectors and
  conditions such as `$filename <: ...`.
