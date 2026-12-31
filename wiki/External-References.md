# External references

This page collects the specifications, language references, tooling documentation, and prior art that
ground the bantay v0.1.0 language specification. Links were collected and verified during the
documentation accuracy, dependency-analysis, and rule-testing reviews.

## JSON, JSONPath, and JSON Schema

- [RFC 8259: The JavaScript Object Notation (JSON) Data Interchange Format](https://www.rfc-editor.org/rfc/rfc8259.html)
- [RFC 6901: JavaScript Object Notation (JSON) Pointer](https://www.rfc-editor.org/rfc/rfc6901.html)
- [RFC 9535: JSONPath: Query Expressions for JSON](https://www.rfc-editor.org/rfc/rfc9535.html)
- [RFC 9485: I-Regexp: An Interoperable Regular Expression Format](https://www.rfc-editor.org/rfc/rfc9485.html)
- [JSONPath Plus](https://github.com/JSONPath-Plus/JSONPath)
- [JSON Schema specification](https://json-schema.org/specification)
- [JSON Schema: Dialect and vocabulary declaration](https://json-schema.org/understanding-json-schema/reference/schema)
- [JSON Schema 2020-12 Validation](https://json-schema.org/draft/2020-12/json-schema-validation)
- [JSON Schema specification links](https://json-schema.org/specification-links)

## YAML

- [YAML 1.2.2 specification](https://yaml.org/spec/1.2.2/)
- [YAML 1.1 Merge Key Language-Independent Type](https://yaml.org/type/merge.html)
- [YAML 1.1 Timestamp Language-Independent Type](https://yaml.org/type/timestamp.html)

## TOML

- [TOML v1.0.0](https://toml.io/en/v1.0.0)
- [Taplo](https://taplo.tamasfe.dev/)
- [Taplo validation docs](https://github.com/tamasfe/taplo/blob/08f343be02ce1b20296470396a42f0fa47820449/site/site/cli/usage/validation.md)

## XML, XPath, and HTML

- [XML 1.0 Fifth Edition](https://www.w3.org/TR/xml/)
- [Namespaces in XML 1.0](https://www.w3.org/TR/xml-names/)
- [XPath 1.0](https://www.w3.org/TR/1999/REC-xpath-19991116/)
- [ISO Schematron](https://schematron.com/document/2760.html)
- [WHATWG HTML Living Standard: Syntax](https://html.spec.whatwg.org/multipage/syntax.html)
- [WHATWG HTML Living Standard: Parsing](https://html.spec.whatwg.org/multipage/parsing.html)
- [WHATWG HTML: Interactions with XPath and XSLT](https://html.spec.whatwg.org/multipage/infrastructure.html#xpath-1.0-processors)
- [WHATWG: HTML vs. XHTML](https://wiki.whatwg.org/wiki/HTML_vs._XHTML)

## Rust

- [Rust Reference: Keywords](https://doc.rust-lang.org/stable/reference/keywords.html)
- [Rust Reference: Functions](https://doc.rust-lang.org/stable/reference/items/functions.html)
- [Rust Reference: External blocks](https://doc.rust-lang.org/stable/reference/items/external-blocks.html)
- [Rust Reference: Syntax index](https://doc.rust-lang.org/stable/reference/syntax-index.html)
- [Rust Reference: Grammar summary](https://doc.rust-lang.org/stable/reference/grammar.html)

## TypeScript and JavaScript

- [TypeScript Handbook: Everyday Types](https://www.typescriptlang.org/docs/handbook/2/everyday-types.html)
- [TypeScript Handbook: Decorators](https://www.typescriptlang.org/docs/handbook/decorators.html)
- [TypeScript 5.0 Release Notes: Decorators](https://www.typescriptlang.org/docs/handbook/release-notes/typescript-5-0.html)
- [MDN: Expressions and operators](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators)
- [MDN: Optional chaining](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/Optional_chaining)
- [MDN: yield*](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/yield*)
- [MDN: await using](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements/await_using)
- [ECMAScript 2024: Expressions](https://tc39.es/ecma262/2024/multipage/ecmascript-language-expressions.html)

## OpenAPI, Compose, Kubernetes, and SchemaStore

- [OpenAPI Specification v3.0.4](https://spec.openapis.org/oas/v3.0.4.html)
- [OpenAPI Specification v3.1.2](https://spec.openapis.org/oas/v3.1.2.html)
- [OpenAPI Specification v3.2.0](https://spec.openapis.org/oas/v3.2.0.html)
- [OpenAPI schema iterations index](https://spec.openapis.org/oas/)
- [OpenAPI 3.0 schema (draft-04)](https://spec.openapis.org/oas/3.0/schema/2024-10-18)
- [OpenAPI 3.1 schema-base](https://spec.openapis.org/oas/3.1/schema-base/2026-08-03.html)
- [OpenAPI-Specification issue #2049](https://github.com/OAI/OpenAPI-Specification/issues/2049)
- [OpenAPI-Specification issue #4147](https://github.com/OAI/OpenAPI-Specification/issues/4147)
- [Announcing OpenAPI v3.2](https://www.openapis.org/blog/2025/09/23/announcing-openapi-v3-2)
- [OpenAPI 3.0 schema.yaml](https://github.com/OAI/OpenAPI-Specification/blob/4e9d2b3ec859beef08309c414f895c73a793b958/schemas/v3.0/schema.yaml)
- [Upgrading from OpenAPI 3.0 to 3.1](https://learn.openapis.org/upgrading/v3.0-to-v3.1)
- [Compose specification repository](https://github.com/compose-spec/compose-spec)
- [Compose specification schema](https://github.com/compose-spec/compose-spec/blob/main/schema/compose-spec.json)
- [Docker Compose application model](https://docs.docker.com/compose/intro/compose-application-model/)
- [Docker Compose merge files](https://docs.docker.com/compose/how-tos/multiple-compose-files/merge/)
- [Docker Compose CLI reference](https://docs.docker.com/reference/cli/docker/compose/)
- [go-wasmcontainers/compose package docs](https://pkg.go.dev/github.com/go-wasmcontainers/compose@v0.3.0)
- [kubeconform](https://github.com/yannh/kubeconform)
- [Kubernetes API concepts: Collections](https://kubernetes.io/docs/reference/using-api/api-concepts/#collections)
- [SchemaStore catalog](https://github.com/SchemaStore/schemastore/blob/master/src/api/json/catalog.json)
- [SchemaStore PR #5631](https://github.com/SchemaStore/schemastore/pull/5631)
- [SchemaStore PR #5724](https://github.com/SchemaStore/schemastore/pull/5724)
- [validate-pyproject PR #241](https://github.com/abravalheri/validate-pyproject/pull/241)
- [validate-pyproject PR #306](https://github.com/abravalheri/validate-pyproject/pull/306)

## GritQL, Biome, and prior art

- [GritQL overview](https://docs.grit.io/language/overview)
- [GritQL syntax reference](https://docs.grit.io/language/syntax)
- [GritQL conditions](https://docs.grit.io/language/conditions)
- [GritQL pattern modifiers](https://docs.grit.io/language/modifiers)
- [GritQL patterns](https://docs.grit.io/language/patterns)
- [GritQL target languages](https://docs.grit.io/language/target-languages)
- [GritQL configuration](https://docs.grit.io/guides/config)
- [Biome GritQL plugin guide](https://biomejs.dev/guides/plugins/)
- [Biome GritQL reference](https://biomejs.dev/reference/gritql/)
- [Biome GritQL repository](https://github.com/biomejs/gritql)
- [JetBrains UAST](https://plugins.jetbrains.com/docs/intellij/uast.html)
- [Semgrep writing rules](https://docs.semgrep.dev/writing-rules/overview)
- [ast-grep rule configuration](https://ast-grep.github.io/guide/rule-config.html)
- [Tree-sitter](https://tree-sitter.github.io/tree-sitter/)
- [Spectral rules](https://github.com/stoplightio/spectral/blob/develop/docs/guides/4a-rules.md)
- [Redocly configurable rules](https://redocly.com/docs/cli/rules/configurable-rules)

## Dependency analysis

- [dependency-cruiser rules reference](https://github.com/sverweij/dependency-cruiser/blob/main/doc/rules-reference.md)
- [ESLint `no-restricted-imports`](https://eslint.org/docs/latest/rules/no-restricted-imports)
- [import-linter contract types](https://import-linter.readthedocs.io/en/stable/contract_types.html)
- [Nx enforce module boundaries](https://nx.dev/docs/core-features/code-organization/enforce-module-boundaries)
- [TypeScript Handbook: Modules Reference](https://www.typescriptlang.org/docs/handbook/modules/reference.html)
- [TypeScript Handbook: Modules Theory](https://www.typescriptlang.org/docs/handbook/modules/theory.html)
- [Rust Reference: Modules](https://doc.rust-lang.org/reference/items/modules.html)
- [Rust Reference: Use declarations](https://doc.rust-lang.org/reference/items/use-declarations.html)
- [Rust Reference: Paths](https://doc.rust-lang.org/reference/paths.html)
- [Rust Edition Guide: Path and module system changes](https://doc.rust-lang.org/edition-guide/rust-2018/path-changes.html)

## Rule testing

- [Semgrep: Test rules](https://docs.semgrep.dev/writing-rules/testing-rules)
- [ast-grep: Test your rule](https://ast-grep.github.io/guide/test-rule.html)
- [GritQL: Testing GritQL](https://docs.grit.io/guides/testing)
- [ESLint RuleTester](https://eslint.org/docs/latest/integrate/nodejs-api#ruletester)
- [Oxlint: Writing JS plugins / RuleTester](https://oxc.rs/docs/guide/usage/linter/writing-js-plugins)
- [Biome analyzer contributing / rule tests](https://github.com/biomejs/biome/blob/main/crates/biome_analyze/CONTRIBUTING.md)
- [Tree-sitter: Writing tests](https://tree-sitter.github.io/tree-sitter/creating-parsers/5-writing-tests.html)
- [rustc-dev-guide: Compiletest directives](https://rustc-dev-guide.rust-lang.org/tests/directives.html)
- [Go Wiki: Table-driven tests](https://go.dev/wiki/TableDrivenTests)
- [pytest: How to parametrize fixtures and test functions](https://docs.pytest.org/en/stable/how-to/parametrize.html)

## GitHub documentation

- [Adding or editing wiki pages (GitHub Enterprise Server 3.23)](https://docs.github.com/en/enterprise-server@3.23/communities/documenting-your-project-with-wikis/adding-or-editing-wiki-pages)
- [Adding or editing wiki pages (GitHub Enterprise Server 3.22)](https://docs.github.com/en/enterprise-server@3.22/communities/documenting-your-project-with-wikis/adding-or-editing-wiki-pages)
- [About issue and pull request templates](https://docs.github.com/en/communities/using-templates-to-encourage-useful-issues-and-pull-requests/about-issue-and-pull-request-templates?apiVersion=2022-11-28)
- [Configuring issue templates](https://docs.github.com/en/enterprise-server@3.18/communities/using-templates-to-encourage-useful-issues-and-pull-requests/configuring-issue-templates-for-your-repository)
- [Privately reporting a security vulnerability](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/report-privately)
- [Configuring private vulnerability reporting](https://docs.github.com/en/code-security/how-tos/report-and-fix-vulnerabilities/configure-vulnerability-reporting/configure-for-a-repository?learn=security_advisories&learnProduct=code-security)
- [REST API endpoints for repository security advisories](https://docs.github.com/en/rest/security-advisories/repository-advisories?apiVersion=2022-11-28)
