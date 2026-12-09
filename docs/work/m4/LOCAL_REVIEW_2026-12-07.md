# M4 local review receipt

The authorized earlier PRs #129, #130, #131, #132 and #125 are merged. Main remains
`89b5e586d02a522289144a3f02fbf0841314541c`. The five new drafts remain for review, in order #133
(headers), #134 (CSpell), #135 (diagrams), #136 (EPUB) and #137 (secrets). This receipt records
local source qualification, not release or fleet acceptance.

## Combined source checks

The clean source checkpoint `db9d432b96f1dd7683839589c899c02851ed1eb8` passed:

- Rust 1.85.1: **357 tests**, zero failed/ignored, including provisioned provider controls.
- Clippy for all targets/features with warnings denied, and Rustfmt.
- Python: **190 tests**, zero skips, with actual formatters, Betterleaks, diagrams and EPUB
  prerequisites required.
- JavaScript: **160 tests**, zero skips, including native CSpell and ESLint controls.
- **31** generated native schema identities and **280** paired continuity/schema-format cases.
- Canonical checks across **132 changed source files**, policy projection and the asset inventory.

The aggregate suites overlap the individual capability controls. The full JavaScript command used
pnpm's selected Node runtime; separate native CSpell controls and the diagram tuple use Node
24.19.0. The final change extends only the Python scanner boundary, its owned pins/tests and
documentation; the compiled Rust implementation, its test sources, and the JavaScript source/test
closure are unchanged from this checkpoint. The final Python suite passed **194 tests**, zero skips,
with adapter/pin/test byte identities stable throughout. The focused Rust scanner replay passed **3
tests**, zero ignored. Independent review passed **14 actual-provider probes**, zero skips.

## Exact source archive

`cargo package --locked --offline` compiled the clean checkpoint archive: **457 files**, with **101
owned asset byte/executable identities** verified. Archive SHA-256:
`77fdccf131f616179196d2f0b1adbf515be2c09ae3893a9f40e994b6da1258d8`. Its Cargo VCS record binds the
checkpoint above and is clean. No generated dependencies or bytecode are selected. The immutable
diagram producer `6a8676df08b3a3f4f6c885e31479ee6676358a3b` remains reachable and all 29 artifact
digests match.

The safely extracted archive passed frozen offline root and nested parser installs, then:

- **35 Rust integration tests**, zero ignored: Machete, source observation, SemVer, shell roles,
  EPUB and secrets.
- **21 CSpell/ESLint controls**, **18 diagram controls**, **15 EPUB Python controls**, and **16
  scanner controls**, zero skips.
- **22 actual header-provider controls**, including source preservation and reverse-patch/mode
  recovery.

The final exact-public-source follow-up adds its own tests, receipt and the baseline replay input.
The final archive is checked separately for clean VCS binding and all retained/new owned identities;
its immutable source/SHA and focused extracted scanner results are recorded in draft #137. The two
longstanding omitted archive test targets (portability topology and workflow matrix) remain covered
by the full source suite; they are not counted as extracted tests.

## Default-scanner self-consumer follow-up

A further directory scan of all 1,014 tracked source files at the checkpoint found 25
`generic-api-key` matches: 24 stored digest records in `.secrets.baseline` and one
provider-inventory `api.d.ts` digest. The initial exit 1 proof is retained; it is not rewritten into
a clean result.

The follow-up recognizes only four reviewed rule/path/full-file-digest pairs: the two detector
sources for the Bedrock literal, and the exact baseline/provider-inventory sources for the generic
rule. Pre/post directory identity or the matched historical Git blob must equal the owned pin.
Changed bytes, relocated paths and other rules remain findings; restoring current bytes cannot
launder a changed historical blob. There is no blanket baseline, fixture, vendor or rule exemption.

**20 actual scanner controls** pass, including the four added public-digest controls and the
signature-verifier/promisor-transport regressions. The corrected copied-source observation covers
1,015 files (tracked source plus the new test): exit 0, zero findings, **27 explicit known-public
matches**, with copied and original source identities unchanged. The source-specific receipt
`evidence/secret-scanners/tracked-source.v1.json` distinguishes both observations and notes its own
post-scan creation. A final clean tracked-source replay is recorded in draft #137.

## Limits and remaining work

Actual execution covers the pinned Linux x86_64 routes; EPUB uses Java 21. Mermaid coverage is
syntax-only for five named grammar kinds. Other Mermaid kinds remain unknown; PlantUML and
Excalidraw remain unavailable. Header and scanner ADRs remain proposed. Recognition by a spelling
dictionary does not establish domain-language correctness. No live registry sync, online credential
validation, unrestricted-history scan, full image build/delta, hosted Actions, release, signing or
fleet rollout is claimed. All pushes use `[skip ci]`.

Issues #29, #38 and #5 retain their distinct historical qualification/publication gates. Issue #126
remains the future comprehensive polish, refactor, cleanup and usability audit.
