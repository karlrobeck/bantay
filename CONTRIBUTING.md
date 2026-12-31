# Contributing to bantay

Thanks for your interest in contributing.

## Prerequisites

- [Rust](https://rustup.rs) 1.85 or newer on the stable channel, installed through `rustup`.
  `rust-toolchain.toml` adds `rustfmt` and `clippy` to your active toolchain.
- For policy and release checks:
  - `cargo install cargo-deny --locked --version 0.22.3`
  - `cargo install cargo-dist --locked --version 0.34.0` (provides the `dist` command)

## Local checks

Run the same checks as CI before opening a pull request:

```sh
cargo fmt --all -- --check
cargo lint
cargo test --workspace --all-features --locked
cargo deny check
```

`cargo lint` is an alias for
`cargo clippy --workspace --all-targets --all-features --locked -- -D warnings`.

Additional checks that CI runs:

- MSRV: `rustup toolchain install 1.85 --profile minimal`, then
  `cargo +1.85 check --workspace --all-targets --all-features --locked`.
- Release workflow sync (after editing `dist-workspace.toml`): `dist generate --check`.

## Wiki documentation

The v0.1.0 language specification is published to the
[GitHub wiki](https://github.com/karlrobeck/bantay/wiki). Its source of truth is the `wiki/`
directory in this repository, reviewed like any other change.

Source files map to flat wiki page names (the wiki has a flat page namespace):

| Source in `wiki/` | Wiki page |
| ----------------- | --------- |
| `Home.md`, `_Sidebar.md`, `_Footer.md`, `External-References.md` | same names |
| `language/<name>.md` | `Language-<Title>.md` |
| `references/<name>.md` | `Reference-<Title>.md` |
| `guides/<name>.md` | `Guide-<Title>.md` |
| `examples/<name>.md` | `Examples-<Title>.md` |

For example, `wiki/language/testing.md` publishes as `Language-Testing.md`,
`wiki/language/dependencies.md` as `Language-Dependencies.md`, `wiki/examples/testing.md` as
`Examples-Testing.md`, and `wiki/examples/dependencies.md` as `Examples-Dependencies.md`.

- Page bodies link to other pages with full wiki URLs
  (`https://github.com/karlrobeck/bantay/wiki/Reference-Tokens`) so links work both in the
  repository view and on the wiki. `_Sidebar.md` uses flat page names.
- Keep `wiki/Home.md`, `wiki/references/tokens.md`, and `wiki/references/keywords.md` in sync with
  `wiki/language/overview.md`, `wiki/language/syntax.md`, `wiki/language/patterns.md`,
  `wiki/language/rules.md`, `wiki/language/testing.md`, `wiki/language/dependencies.md`,
  `wiki/language/file-conventions.md`, `wiki/language/document-formats.md`,
  `wiki/language/profiles.md`, `wiki/references/languages.md`, `wiki/references/rulebase.md`, and
  `wiki/references/uast.md` whenever the language changes, and keep `wiki/references/cli.md` in
  sync with the CLI contract it documents. Update `wiki/_Sidebar.md` whenever a page is added or
  removed. Keep `wiki/External-References.md` current when adding external sources, and
  update the guides/examples (including `wiki/examples/testing.md` and
  `wiki/examples/dependencies.md`) when their snippets describe the changed contract.

Publishing requires the wiki repository to exist. GitHub creates `bantay.wiki.git` only after the
first page is saved in the repository's Wiki tab; this is a one-time manual step. After that:

1. Clone `https://github.com/karlrobeck/bantay.wiki.git` into a temporary directory outside the
   workspace.
2. Copy `Home.md`, `_Sidebar.md`, `_Footer.md`, and `External-References.md` unchanged, then copy
   each remaining source file under its flat wiki page name from the table above.
3. Commit and push to the wiki's default branch (typically `master`). Never force-push; wiki edits
   made through the browser are overwritten only by normal history merges.
4. Verify each page URL returns 200 and that `_Sidebar.md` links resolve.

## Branching and pull requests

The repository uses two long-lived branches:

| Branch    | Purpose                                                          |
| --------- | ---------------------------------------------------------------- |
| `preview` | Integration branch. All feature work merges here first.          |
| `main`    | Stable branch. Only accepts pull requests from `preview`.        |

Workflow:

1. Branch from `preview` using a descriptive prefix (`feat/`, `fix/`, `docs/`, `chore/`, `ci/`,
   `test/`, `refactor/`).
2. Open a pull request into `preview` and make sure CI is green.
3. Maintainers promote `preview` to `main` with a `preview` → `main` pull request.

Rulesets protect both branches: direct pushes and force pushes are rejected, and `main` pull
requests must come from this repository's `preview` branch (enforced by the `preview-source`
check). Dependabot pull requests target `preview`.

Use Conventional Commit style subjects when practical (`feat:`, `fix:`, `docs:`, `test:`, `ci:`,
`chore:`, `refactor:`). Keep pull requests focused and describe the behavior change and the
verification you ran.

## Releases

Releases are tag-driven using [cargo-dist](https://opensource.axo.dev/cargo-dist/) and publish
GitHub Releases only. The crate is not published to crates.io because the `bantay` name is taken
there (`publish = false` in `Cargo.toml`).

Pre-1.0 versioning: breaking changes bump the minor version; everything else bumps the patch
version. After 1.0, standard SemVer applies.

To cut a release (maintainers):

1. Ensure `preview` is green and contains everything for the release.
2. Open a pull request into `preview` that:
   - bumps `version` in `Cargo.toml` and updates `Cargo.lock`;
   - moves the `Unreleased` entries in `CHANGELOG.md` under `## [X.Y.Z] - YYYY-MM-DD` and leaves a
     fresh `## [Unreleased]` section.
3. Merge the release changes into `preview`, then merge the `preview` → `main` pull request.
4. On the merged `main` commit, create and push the tag:

   ```sh
   git switch main
   git pull --ff-only
   git tag -a vX.Y.Z -m "vX.Y.Z"
   git push origin vX.Y.Z
   ```

5. The tag triggers `.github/workflows/release.yml`, which builds all five targets, creates
   archives, SHA-256 checksums, the shell and PowerShell installers, provenance attestations, and
   publishes the GitHub Release. Verify the release assets.

Never move or delete a published tag; fix forward with a new patch release. Release tags are
protected by a ruleset.

### Release configuration

`.github/workflows/release.yml` is generated by cargo-dist. Change `dist-workspace.toml` (and
`Cargo.toml` metadata) and run:

```sh
dist generate
dist generate --check
```

Never edit `.github/workflows/release.yml` by hand.

## Maintainer bootstrap

One-time repository settings that are not stored in files:

1. Rename the default branch to `main` and create `preview`:

   ```sh
   git branch -m master main
   git push -u origin main
   gh repo edit karlrobeck/bantay --default-branch main
   git push origin --delete master
   git switch -c preview main
   git push -u origin preview
   ```

2. After the workflows are on `main`, apply the rulesets in `.github/rulesets/`:

   ```sh
   gh api --method POST repos/karlrobeck/bantay/rulesets --input .github/rulesets/main.json
   gh api --method POST repos/karlrobeck/bantay/rulesets --input .github/rulesets/preview.json
   gh api --method POST repos/karlrobeck/bantay/rulesets --input .github/rulesets/tags.json
   ```

   If a ruleset already exists, update it with
   `gh api --method PUT repos/karlrobeck/bantay/rulesets/<id> --input <file>`.

3. In the repository settings under **Security**, enable **Private vulnerability reporting** (used
   by `SECURITY.md`).

## License

By contributing, you agree that your contributions are licensed under the MIT License (see
`LICENSE.md`).
