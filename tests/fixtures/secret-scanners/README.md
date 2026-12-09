# Authored secret-scanner controls

`scripts/qualify_secret_scanners.py` materializes these cases in temporary Git repositories. The
positive value is deterministically invented from an EgoLint fixture label. No credential is fetched,
validated or stored in this directory.

| Case | Purpose |
| --- | --- |
| `positive` | Ordinary provider-format token detection |
| `placeholder` | Explicit runtime-substitution text remains clean |
| `false-positive` | A documented token regex remains clean |
| `lockfile` | Authored lockfiles remain in the selected policy's scope |
| `nested-test` | Authored test files remain in scope |
| `history` | A removed token and sensitive commit message remain detectable, while metadata stays private |

Each real provider runs under a qualification-only inherited Linux x86_64 seccomp network-syscall
denial. `strace` checks denied attempts; source and Git bytes must remain unchanged. Reports retain
counts, hashes and redaction booleans, never raw provider payloads. This harness does not install a
sandbox into the EgoLint product.
