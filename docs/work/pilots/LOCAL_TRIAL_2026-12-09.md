# Local and manual-Action trial qualification

The prior five EgoLint drafts are merged at main `c80a322608b90916160bca95e36afcfa02d50756`. No PR
remained open at the beginning of this pilot. This batch prepares three reviewable source changes
under issues #5 and #126; it does not complete their release or comprehensive audit scope.

## Source interfaces

- Native Action source: `9b1309e546919be051ffe00bdf1fc7432341e99a` (#139).
- Engine planner/controller and selected installed CLI producer:
  `266aac27620fc87f64c10cd83fc1af997e70bdc9` (#140).
- The manual workflow pins that complete producer checkout and keeps it separate from the consumer.
  The remaining changes are manual workflow/docs/contract packaging; the installed producer's
  compiled Rust, lockfile and embedded runtime inputs are unchanged.

`command: validate` calls existing native checks with no engine image. The default `command: lint`
retains its image boundary. Neither enables fixes. Eight build-controller tests exercise actual Git
archives and source preservation; Docker execution is explicitly a command double.

## Actual installed native executable

A fresh owned prefix received an actual offline `cargo install --locked --path` from the exact
selected detached producer, using Rust1.85.1's optimized release profile. This was not a copied
executable, network Git acquisition, downloaded release, signature or native Mac qualification.

Binary SHA-256: `6945f5fbee939ff958ad00f98708d4c9087f5f0ce4203aead794039ff5a4e956`. Host: Linux
x86_64. The exact installed executable then ran native fast validation on two separate real-source
worktrees plus authored positive/negative controls. All tracked source bytes/modes and Git index
bytes stayed unchanged. Each invocation produced canonical JSON and SARIF.

| Consumer           | Source                                   | Exit | Findings | Tracked source/index preserved |
| ------------------ | ---------------------------------------- | ---- | -------- | ------------------------------ |
| egohygiene/egolint | c80a322608b90916160bca95e36afcfa02d50756 | 0    | 0        | Yes                            |
| egohygiene/mantle  | 4888ff58c563e295718cde5f002afb9aa999e3fa | 1    | 222      | Yes                            |
| authored/clean     | authored disposable fixture              | 0    | 1        | Yes                            |
| authored/findings  | authored disposable fixture              | 1    | 2        | Yes                            |

The new clean fixture retains one non-blocking missing-release-declaration advisory. The negative
fixture retains its real portability error. Mantle reports 222 findings (188 errors / 34 warnings),
not a clean repository or an accepted linter migration. No suppressions, chmod, policy edits or
consumer-source repairs were made to manufacture a pass. Main EgoLint's native fast check is clean;
this does not establish full-engine cleanliness.

## Combined source checks

- Rust 1.85.1 fmt and all-target/all-feature Clippy with denied warnings pass.
- Full offline Rust suite: **362 tests**, zero failures/ignored, including the five new actual
  Action-entrypoint/native-CLI cases. Only Cargo provisioning is doubled in those Action cases.
- Python: **207 tests**, zero skips, with actual formatters, Betterleaks, diagrams and EPUB
  prerequisites required. Includes eight build-controller tests and five manual-workflow controls.
- JavaScript: **160 tests**, zero skips.
- actionlint 1.7.7 validates both identical manual workflow files; its prebuilt release download
  checksum is verified. The Bash preflight runs for all valid selections and rejects invalid API
  choices. Shellcheck/pyflakes integrations are disabled in that actionlint run; configured
  formatting/Ruff and actual entrypoint/preflight tests provide the named source checks.
- Existing 12 integration-distribution/package controls and deterministic bundle checks pass.
- Canonical formatting, policy inventory and pinned exact-parent continuity are verified before the
  draft is published. Final clean archive/source-closure proof is recorded in the final PR.

## Actual trial versus remaining qualification

The trial workflow is manual-only, with native/fast defaults and read-only repository permission.
Canonical report retention is an explicit choice, excludes configuration-failure fallback and
uploads only the two named canonical files for three days. It never uploads raw engine payloads.

No hosted workflow or `act` job was executed. No full MegaLinter image was built or run in this
batch; controller/manifest/workflow source checks do not qualify that image. The engine route is an
explicit source build using reviewed upstream base digests and Linux AMD64 only. Broader profiles
retain required host-provider/data availability checks. Native Mac/Windows, ARM64 full engine,
signed publication and released-consumer adoption remain separately owned qualifications.

User review of the drafts precedes installing the workflow on default branches or choosing an actual
hosted trial. Existing lint tools stay selected until their replacement has an accepted consumer
baseline. The quickstart is an alpha source trial, not a claim that a new package/image release has
been published.
