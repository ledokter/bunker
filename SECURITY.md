<p align="center">
  <img alt="BUNKER" src="docs/readme/bunker-banner.png" width="360">
</p>

# Security policy

## Supported versions

Only the latest release gets security fixes. BUNKER updates itself (Settings › About), so the
latest version is one click or one restart away.

| Version | Supported |
|---|---|
| Latest release | Yes |
| Anything older | No: update first |

## Reporting a vulnerability

Please report security problems **privately**, not in a public issue:

- **GitHub:** [Report a vulnerability](https://github.com/ledokter/bunker/security/advisories/new)
  (the repository's private security advisories). This is the preferred way.

Tell us what an attacker can do, on which version, and how to reproduce it (a proof of concept
helps). A file manager touches many things that come from elsewhere: archives, folders from other
users or the network, Git repositories, settings imports, other apps' Open / Save dialogs. Reports about any of them are welcome.

## What happens next

- We confirm the report, usually within a day.
- We fix it on `main` and ship it in the next release, which for a real vulnerability is soon:
  past reports were fixed within one to two days.
- The advisory is published once the fixed release is out, crediting you unless you prefer
  otherwise.

## Scope

In scope: the BUNKER app for Windows, its Open / Save dialog component, the Dock and desktop,
DirectLook, the archive and copy engines, shredding and the free space wipe, the random generator,
the metadata cleaner, the OpenPGP encryption, the hiding of files in pictures, how VeraCrypt is started
(VeraCrypt's own encryption is VeraCrypt's: report it to [VeraCrypt](https://github.com/veracrypt/VeraCrypt/security)),
and the updater. A problem that is also in rustyfiles is best reported to
[gelenmedya/rustyfiles](https://github.com/gelenmedya/rustyfiles/security) as well. Out of scope: problems that need an attacker who already runs code as your user or as an
administrator, and bugs in Windows itself (report those to Microsoft).

