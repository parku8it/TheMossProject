# Security Policy

Moss is early alpha software, but it parses and mounts file data, so security reports are taken seriously.

## Supported versions

| Version | Supported |
|---|---|
| 0.2.x (latest `main`) | ✅ |
| < 0.2 | ❌ |

## Reporting a vulnerability

**Please do not open a public issue for security problems.**

Report vulnerabilities privately through GitHub's [private vulnerability reporting](https://github.com/parku8it/TheMossProject/security/advisories/new) (Security tab → "Report a vulnerability"). Include:

- A description of the issue and its impact
- Steps to reproduce, or a minimal malicious `.moss` file if relevant
- Affected platform(s) and commit/version

You can expect an initial response as soon as possible, and we will coordinate disclosure with you before any public write-up.

## Threat model notes

- `.moss` files are untrusted input. The parser validates magic numbers, lengths, index pointers, and payload bounds, but it has **not been fuzzed yet** (see the fuzzing task in `docs/GOOD_FIRST_ISSUES.md`).
- Moss does **not** encrypt or authenticate archive contents today. Anyone who can modify a `.moss` file can change the files it exposes.
- Mounting exposes the archive to the OS filesystem layer; path handling in the drivers (`fuse_driver.rs`, `windows_driver.rs`) is security-relevant.

Fuzzing reports, integer-overflow findings, path-traversal issues, and crashes on malformed archives are all in scope.
