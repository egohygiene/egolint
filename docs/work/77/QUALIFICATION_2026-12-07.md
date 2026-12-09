# EPUBCheck qualification — 2026-12-07

Candidate branch: `codex/77-epubcheck-dec7`, based on `6e881def7abb9924fe259cbda6ff483f43087ce1`.
This records local source and host qualification for issue #77; it is not evidence of hosted CI, a
published release, or support for another operating system.

## Reviewed route and provider

The optional artifact-only host adapter requires Linux x86_64, Python 3.11+, OpenJDK 21, bubblewrap
with user/network/PID namespaces, and util-linux `prlimit`. Observed here: Debian OpenJDK
`21.0.12.1+1-1-deb13u1-Debian`, bubblewrap `0.12.0`. The actual provider was W3C EPUBCheck 5.4.0,
official release ZIP size 33,093,170 bytes and SHA-256
`33350c61038e71dfb3d45a76aed04bf5481e6d5500cb780f6e98db8bbd15a28c`. The immutable upstream source
revision is `a51f751b986ac424488586aae75c43d047bbdc53` (annotated tag object
`0181b4b661be264a258a8524e5f13e8ebb9d70d9`).

The exact owner pin covers 49 files and 40 JARs. The 39 `Class-Path` entries in the main JAR
manifest equal the pinned dependency JAR set. Base classfiles in all JARs have a maximum major
version of 52, excluding module descriptors and multi-release entries; the upstream POM also
declares Java 8. Upstream's shipped README Java 7 statement is stale. License identifiers follow the
pinned `THIRD-PARTY.txt`, with complete shipped license/notice files also hashed; this is not a
separate legal sufficiency opinion or build provenance attestation.

The committed installer successfully installed the official ZIP using explicit `--archive` setup.
Runtime checking did not download tools. Provider install checks are separate from the checking
sandbox. The native adapter verifies and privately copies every provider byte and artifact before
Java, and uses the same sandbox for the Java-major probe and checks.

## Validation

- `cargo check --locked --offline`: passed.
- `cargo test --locked --offline --lib --bin egolint`: 215 passed, one existing ignored provider
  qualification test.
- `cargo test --locked --offline --test capability_selection_pipeline --test report_lifecycle_pipeline --test policy_corpus_pipeline`:
  28 passed.
- `cargo clippy --locked --offline --all-targets -- -D warnings`: passed.
- `EGOLINT_EPUBCHECK_QUALIFY_HOME=<verified-install> python3 -m unittest discover -s tests -p test_epubcheck.py -v`:
  15 passed, zero skips.
- `EGOLINT_EPUBCHECK_QUALIFY_HOME=<verified-install> cargo test --locked --offline --test epubcheck_pipeline -- --include-ignored`:
  five passed, zero ignored.
- Ruff check/format for the four owned Python files, `cargo fmt --all --check`, Prettier for the new
  pin/docs/schema and README, and `git diff --check`: passed.
- `cargo package --locked --offline --list --allow-dirty`: all nine required EPUBCheck
  source/config/schema/fixture files present; fixture bytecode excluded.
- Independent read-only review of setup, source copying, namespaces, resource limits, normalization
  and main report lifecycle passed. Its one concrete expansion concern was resolved by the shared
  4,096-diagnostic cap and a boundary regression. The reviewer did not independently rerun
  builds/providers.

The actual Java run passes the deterministic synthetic fixed-layout EPUB with zero warnings/errors.
A missing package fails with upstream diagnostics; a broken navigation reference emits `RSC-007`,
normalized into `run.json` and SARIF with the artifact hash and code. The declared ZIP is the SARIF
artifact location; member coordinates are recorded only in the focused report. Source bytes remain
unchanged across real passing/failing/timeout runs. Public output omits raw publication titles,
contexts, diagnostic text, and absolute host paths.

Actual controls also cover a tampered official JAR, missing provider and a real 1 ms deadline. A
separate probe uses the identical sandbox builder, mounts and namespaces: connecting to a listening
host-loopback socket fails, an unmounted host-private file is absent, and writing `/input/book.epub`
fails. Source mutation has a deterministic guard regression that overrides an otherwise passing
provider result. Malformed/nonfinite/duplicate JSON, unsafe locations, symlink ancestors, special
inputs, installer traversal/duplicates and no-clobber behavior have focused controls.

The final route enforces a 2 GiB address-space ceiling, 16 MiB process stack, 256 open files, CPU
time, 2 MiB per-file/provider-output limits and the shared 120-second deadline (callers may lower
it). Java uses a 256 MiB heap, 128 MiB metaspace/class space, 64 MiB code cache, serial GC and two
active processors. These limits qualified against the real provider. No machine-wide/cgroup memory
quota, general hostile-code execution boundary, EPUB generation, publishing, rights approval, full
JVM-library attestation, macOS/Windows qualification, hosted GitHub Actions or container-image
qualification is claimed.

## Build and schema integration follow-up

The CLI Docker builder now copies the pinned provider manifest and embedded Python supervisor. A
local staging check of builder `COPY` inputs resolves all 41 production literal Rust embedded-file
references, including both new files; no image was built. The schema is named
`epubcheck-report.schema.json` to match the existing generic release loop and CLI kind, registered
in Task write/check and the explicit CI schema loop, and documented in the schema/contract guides.
The exported CLI schema is byte-identical to the renamed checked-in file, and the package inventory
includes that name and excludes the former `.v1` name. All four new Python entry points have
shebangs and executable Git modes. Direct execution of the fixture recipe produces the exact
previously qualified valid EPUB SHA-256. Scoped Ruff/format and diff checks pass. This follow-up
changes packaging, schema registration and script metadata; native behavior is unchanged.
