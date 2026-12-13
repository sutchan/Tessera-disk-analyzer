# Security Policy

## Reporting a vulnerability

Please do not open a public issue for a security vulnerability.

Use GitHub's private vulnerability reporting:

https://github.com/sutchan/tessera-disk-analyzer/security/advisories/new

Include the affected version, a short reproduction, and the impact. You can expect an initial response within seven days.

## Scope

Tessera reads local files and directories and writes reports only where requested. Security-sensitive areas include path handling, snapshot parsing, HTML/JSON/CSV export, and the bundled CLI.

## Supported versions

Security fixes are shipped from `main` and included in the next release. The latest published release is the supported binary distribution.
