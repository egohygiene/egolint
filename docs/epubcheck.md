# Offline EPUB artifact validation

EPUBCheck is optional and runs only for repeated, explicit `--epub` paths. It
validates already-built EPUBs, including fixed-layout packages. Paths need not be
Git tracked; ignored build artifacts are supported. EgoLint never builds,
publishes, approves rights, rewrites, or extracts a publication into its source
repository. Repositories without `--epub` never start Java.

The first supported execution route is Linux x86_64 with Python 3.11+, OpenJDK
**21**, `/usr/bin/bwrap` (bubblewrap supporting `--unshare-all`, `--size`, and
`--die-with-parent`), and `/usr/bin/prlimit` (util-linux). User/network/PID
namespaces must be permitted. macOS, Windows, other architectures, blocked
namespaces, or missing dependencies are reported unavailable; no unisolated
fallback is used. This is a host adapter and needs no Docker image. A GitHub
consumer should pin its EgoLint action/reusable workflow to a reviewed full
commit SHA; installing the action alone does not install these optional host
prerequisites.

## Explicit setup

The owner pin is [epubcheck.v1.json](../.config/toolchain/epubcheck.v1.json).
EPUBCheck 5.4.0 is sourced from W3C's official release at immutable source revision
`a51f751b986ac424488586aae75c43d047bbdc53`. The distribution SHA-256 is
`33350c61038e71dfb3d45a76aed04bf5481e6d5500cb780f6e98db8bbd15a28c`.
All 49 shipped files, including all 40 JARs, their complete transitive bundled
classpath, license texts, and `THIRD-PARTY.txt`, have individual size and SHA-256
pins. Dependency license declarations follow upstream's notice and do not claim
an independent legal sufficiency review. The upstream Java floor is 8 (POM and
base classfile verification); the narrower adapter floor/major is 21. The shipped
upstream README's old Java 7 statement is not used as the runtime contract.

Install host prerequisites through your platform's package management before
checking, then choose one explicit provider setup:

```sh
# Offline setup from the exact official distribution, with no network request:
python3 scripts/install_epubcheck.py \
  --archive /path/to/epubcheck-5.4.0.zip \
  --destination "$HOME/.cache/egolint/epubcheck/5.4.0"

# Or explicitly allow this setup command to fetch the one pinned release:
python3 scripts/install_epubcheck.py --download \
  --destination "$HOME/.cache/egolint/epubcheck/5.4.0"

export EGOLINT_EPUBCHECK_HOME="$HOME/.cache/egolint/epubcheck/5.4.0"
egolint --workspace . validate --epub build/book.epub
# Repeat --epub for multiple already-built artifacts.
```

The destination must not exist; setup never overwrites a prior install. Hashes
are checked before decoding the ZIP, and every member is checked before
installation. Checking never invokes setup or downloads tools. An explicit
`--epub` conflicts with a disabled `EPUBCHECK` capability. A bare configuration
`declarations=['EPUBCHECK']` is insufficient: supply actual `--epub` paths.

## Isolation and limits

Before Java starts, EgoLint verifies the exact provider inventory and hashes,
then copies the provider and each declared artifact into a private directory.
Symlink artifacts and ancestor symlinks, special files, duplicate paths, absolute
paths, traversal, Git/report paths, and non-EPUB extensions are rejected. Opens
use directory descriptors and `O_NOFOLLOW` to reject replaced path components.
The original workspace is absent from the sandbox. Java and system libraries,
provider JARs, and the private input are mounted read-only; only private work and
64 MiB temporary mounts are writable. Bubblewrap creates fresh user, network,
and PID namespaces, removes inherited environment variables and proxies, and
kills its namespace if the supervisor dies. A failed namespace setup is an
unavailable result, never a clean pass.

One selection permits at most eight EPUBs, 25 MiB each and 64 MiB total. The
shared deadline is 120 seconds including provider preparation; use
`--epub-timeout-ms` to lower it (1–120000). Java has a 256 MiB heap, 1 MiB thread stacks, 128 MiB metaspace/class space,
64 MiB code cache, serial GC, and two active processors. `prlimit` enforces a
2 GiB per-process address-space ceiling, 16 MiB process stack and 256 open-file
limits, CPU time, and 2 MiB output file size. Combined process output (2 MiB),
report parsing, a shared 4096 normalized-diagnostic budget, and supervisor capture are bounded. These process limits do not
claim a machine-wide/cgroup memory quota. Raw
provider reports and stderr stay in the private temporary directory and are
removed. Source hashes are checked again after execution; concurrent changes
make the result an execution error. EgoLint does not restore concurrent edits.

## Results and verification

`run.json` and `egolint.sarif` use the existing normalized contracts. The focused
`.reports/egolint/epubcheck.json` has schema version 1 (export it with
`egolint schema epubcheck-report`; checked in as
[`epubcheck-report.schema.json`](../schemas/epubcheck-report.schema.json)), the distribution/source/pin identity,
checked artifact hashes, runtime launcher/tool hashes, and upstream diagnostic
codes and severity. Runtime hashes identify the observed launchers, not every
JVM library. Internal ZIP member locations are retained only if safe and relative;
SARIF points to the declared EPUB without pretending member line numbers are ZIP
file line numbers. Publication titles, raw diagnostic text/context, and absolute
host paths are excluded from public reports. Inspect the artifact with the
upstream diagnostic code to investigate a finding.

A pass is exit 0, blocking findings exit 1, invalid selection/configuration exit
2, and execution/missing dependency/timeout exit 3. Observe mode cannot waive
execution failure. Missing provider, unsupported route or Java major, tampered
provider, invalid report, timeout, and findings remain distinct states/reasons.
The focused report participates in normal stale-report cleanup. Run without
`--epub` to leave the capability not applicable and avoid Java entirely.

The synthetic fixture recipe in `tests/fixtures/epubcheck/build.py` is test data,
not a publication-generation feature. It creates a valid fixed-layout EPUB,
a missing package, and a broken internal reference. Offline qualification:

```sh
python3 -m unittest discover -s tests -p test_epubcheck.py -v
EGOLINT_EPUBCHECK_QUALIFY_HOME="$EGOLINT_EPUBCHECK_HOME" \
  python3 -m unittest discover -s tests -p test_epubcheck.py -v
EGOLINT_EPUBCHECK_QUALIFY_HOME="$EGOLINT_EPUBCHECK_HOME" \
  cargo test --locked --test epubcheck_pipeline -- --include-ignored
```

The opt-in suite uses the actual pinned provider, checks unchanged source bytes,
valid/invalid EPUBs, JSON/SARIF, missing provider, tampering, and an actual short
timeout. A separate probe using the exact same sandbox mounts/namespaces proves
that host-local network access, host-private files, and input writes fail. Source
mutation and malformed provider output have deterministic unit controls.
