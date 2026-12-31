# Security Policy

## Supported versions

bantay is pre-1.0. Security fixes land on `main` and ship in the latest GitHub release; older
releases are not maintained.

## Reporting a vulnerability

Report suspected vulnerabilities privately through GitHub's private vulnerability reporting:

<https://github.com/karlrobeck/bantay/security/advisories/new>

Do not open a public issue, discussion, or pull request for a vulnerability.

Please include:

- the affected version or commit and the platform;
- steps to reproduce and the observed impact;
- any suggested remediation;
- whether the issue is already being exploited.

Use synthetic examples when sharing bantay rule files or repository contents; do not include
secrets, tokens, or personal data.

## Scope

In scope: source code, CI workflows, release artifacts and installers, and the release
configuration in this repository.

Out of scope: vulnerabilities in third-party dependencies without an exploitable path through
bantay (report those upstream), and the security of developer machines or GitHub accounts.

## Expectations

Maintainers acknowledge reports privately, investigate, and coordinate a fix and advisory. Please
allow time for a fix before public disclosure.
