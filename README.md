# bantay

[![CI](https://github.com/karlrobeck/bantay/actions/workflows/ci.yml/badge.svg)](https://github.com/karlrobeck/bantay/actions/workflows/ci.yml)
[![Release](https://github.com/karlrobeck/bantay/actions/workflows/release.yml/badge.svg)](https://github.com/karlrobeck/bantay/actions/workflows/release.yml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE.md)

An all-in-one rule enforcer and linter for your codebase, powered by a custom file extension and DSL.

> bantay is under early development; the CLI is still being built.

## Documentation

The v0.1.0 language specification lives in the [bantay wiki](https://github.com/karlrobeck/bantay/wiki):

- [Language overview](https://github.com/karlrobeck/bantay/wiki/Language-Overview)
- [CLI](https://github.com/karlrobeck/bantay/wiki/Reference-CLI) (`bantay lint`, `bantay test`, and
  `bantay ast`)
- [Tokens](https://github.com/karlrobeck/bantay/wiki/Reference-Tokens) and
  [Keywords](https://github.com/karlrobeck/bantay/wiki/Reference-Keywords)
- [UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST) and
  [supported languages](https://github.com/karlrobeck/bantay/wiki/Reference-Languages) (Rust and
  TypeScript/JavaScript syntax-to-UAST matrices)
- [Testing rules](https://github.com/karlrobeck/bantay/wiki/Language-Testing) and
  [testing examples](https://github.com/karlrobeck/bantay/wiki/Examples-Testing)
- [Dependency rules](https://github.com/karlrobeck/bantay/wiki/Language-Dependencies) and
  [dependency examples](https://github.com/karlrobeck/bantay/wiki/Examples-Dependencies)
- [File conventions](https://github.com/karlrobeck/bantay/wiki/Language-File-Conventions)
- [Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats) (JSON,
  YAML, TOML, XML, HTML) and
  [profiles](https://github.com/karlrobeck/bantay/wiki/Language-Profiles) (OpenAPI, JSON Schema,
  Compose, Kubernetes)
- [External references](https://github.com/karlrobeck/bantay/wiki/External-References)

## Installation

Prebuilt binaries for Linux, macOS, and Windows are published on the
[GitHub Releases](https://github.com/karlrobeck/bantay/releases) page. The crate is not published to
crates.io.

Install the latest release with the shell installer (Linux and macOS):

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/karlrobeck/bantay/releases/latest/download/bantay-installer.sh | sh
```

Or with the PowerShell installer (Windows):

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/karlrobeck/bantay/releases/latest/download/bantay-installer.ps1 | iex"
```

Archives per target, SHA-256 checksums, and build provenance attestations are attached to every
release.

## Development

bantay requires Rust 1.85 or newer. With `rustup`, `rust-toolchain.toml` adds `rustfmt` and
`clippy` to your active toolchain automatically; CI tests against current stable.

```sh
cargo fmt --all
cargo lint
cargo test --workspace --all-features --locked
```

See [CONTRIBUTING.md](CONTRIBUTING.md) for the full check list, branch flow
(`feat/* → preview → main`), and release process.

## Contributing

Pull requests are welcome. Read [CONTRIBUTING.md](CONTRIBUTING.md) before opening one.

## Security

Report vulnerabilities privately as described in [SECURITY.md](SECURITY.md).

## License

Licensed under the [MIT License](LICENSE.md).
