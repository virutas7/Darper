# Security

Darper is published as-is and is probably not maintained, so there is no security response process
and no guarantee that a report will be read.

- If you find a vulnerability, report it privately through GitHub (Security, then "Report a
  vulnerability") rather than in a public issue, and do not post exploit details publicly.
- **Only trust binaries you build yourself** from source you have read, or binaries attached to a
  release of this repository by its owner. Never run a `darper.exe` from a random download, a repack
  or a chat link.
- Darper downloads third-party runtimes only when asked (`darper get-dlss`, `darper get-fsr`, or the
  first-start offer): NVIDIA's files are checked for NVIDIA's Authenticode signature and AMD's against
  fixed SHA-256 hashes (`apps/darper/scripts/`).
