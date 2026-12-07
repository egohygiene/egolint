# Post-baseline tool-gap and overlap audit

Issue [#54](https://github.com/egohygiene/egolint/issues/54), observed December 7, 2026. The input
is accepted source `cf63700f9e56a014237d1fc5c5bb8688633fbac4`, after formatter PR #127 and corpus PR
#128. This audit recommends two narrowly placed Rust adapters and keeps the existing formatter and
type owners. It adds no runtime provider, changes no default profile and installs nothing during
linting.

The versioned [decision matrix](../evidence/tool-gap-audit/decisions.v1.json) records exact
evaluated versions, immutable upstream sources, ownership, applicability, overlap, costs,
diagnostics, fix authority and follow-up. Its decisions are reviewable audit recommendations, not a
second executable tool registry. Implementations continue through the existing capability, report,
adoption and suppression interfaces. The
[baseline snapshot](../evidence/tool-gap-audit/baseline.v1.json) binds the inspected source files by
SHA-256; later owner changes do not rewrite this dated observation.

## Baseline first

The source inventory contains 124 MegaLinter tools: 90 enabled, 12 conditional and 22 disabled. The
separate complementary catalog has 19 entries. The corpus has 174 assets and 170 classifications,
including 27 removed upstream tools; removed entries are not runnable capabilities. All corpus
records already distinguish declared configuration from executed evidence. Those counts do not prove
the contents or execution of a Docker image.

The selected owners are concrete:

- Ruff 0.16.2 owns Python formatting, import ordering and primary lint. Mypy 1.19.1 is the blocking
  project type checker; Pyright 1.1.411 is supplemental/advisory. Pylint's complementary role is
  separate from formatting. Black/isort/Flake8 remain compatibility choices.
- The delivered [#13 JavaScript package profile](javascript-package-quality.md) assigns semantic
  analysis to Oxlint 1.79.0 and its pinned type-aware companion, package formatting/import assists
  to Biome 2.5.9, and public npm package layout to publint 0.3.24. Biome lint is disabled. Prettier
  3.9.6 covers the remaining supported file classes. This audit consumes that decision and its
  existing provider evidence; it does not repeat the evaluation or widen package scope.
- Shfmt 3.13.1 owns shell formatting and ShellCheck 0.11.0 owns shell diagnostics. Tombi 1.2.10 is
  the declared complementary TOML owner. Cargo-deny 0.20.2 owns dependency license/source/bans
  policy; Clippy owns compiler-aware source lint. Neither is an unused-dependency or public-API
  comparison.
- Existing secret detection remains selected as configured. Betterleaks 1.7.3, Secretlint 13.0.4 and
  TruffleHog 3.96.0 have overlapping surfaces that dedicated
  [#52](https://github.com/egohygiene/egolint/issues/52) must evaluate. Its open research/precision
  and migration acceptance is not completed by their presence in the current catalog.

The baseline snapshot retains exact configuration/profile state alongside these descriptions. Scope
and provider availability still control execution; a pinned declaration is not an installed-tool or
successful-scan claim. Existing actual formatter/native controls belong to PR #127/#128's recorded
source, while the fresh small controls below qualify only their named provider and fixtures.

## Decisions and concrete gaps

| Candidate           | Decision                        | Why and resulting placement                                                                                                                                                                                                                                                                       |
| ------------------- | ------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| cargo-machete       | Adapt                           | Adds heuristic unused Rust dependency evidence, distinct from cargo-deny and Clippy. Explicit pinned host capability for applicable Cargo packages/workspaces in dependency-debt and holistic selection; advisory until precision is qualified. No fast-path expansion. #38 owns implementation.  |
| cargo-semver-checks | Adapt                           | Compares public Rust APIs against an explicit immutable baseline, which static release declaration checks cannot do. A separately qualified host adapter belongs only to a declared publishable-library release comparison. #39 owns implementation.                                              |
| Flynt               | Defer                           | `%`/`.format()` to f-string conversion is semantic modernization. Ruff already covers overlapping modernization rules; neither a large rewrite nor a new default formatter is justified. Any later proposal needs before/after behavior controls and a reviewed preview.                          |
| Shellharden         | Defer                           | Quote/hardening rewrites overlap ShellCheck diagnostics and can change intended splitting. Retain ShellCheck plus shfmt; consider only a separately reviewed modernization experiment with shell/dialect behavior controls.                                                                       |
| shfmt               | Adopt existing                  | Retain the already selected owner and pin. Replacing it adds no demonstrated gap; current formatter/editor/hook routing is already governed by #53. No version upgrade is implied.                                                                                                                |
| Taplo               | Reject as an additional default | Adds a second TOML formatter/language server over the declared Tombi owner without measured unique coverage. Reopen only for a reproducible Tombi gap or an explicit migration comparison.                                                                                                        |
| Tombi               | Adapt existing                  | Retain its exact current TOML lint ownership. Its declared formatting capability is broader than the current host formatter routing; do not advertise unsupported routing merely because the tool can format.                                                                                     |
| dprint              | Reject as an additional default | Its native runner plus independently pinned plugins would duplicate Ruff, Biome, Prettier, shfmt and native formatters. No fixture demonstrates a missing supported class, and a new runner/plugin trust surface would increase policy cost.                                                      |
| ty                  | Defer                           | A different project type checker duplicates the existing Mypy/Pyright evidence surface. Performance or coverage superiority was not measured here. A future isolated corpus comparison needs missing-import, generated stub, typing-version and false-positive controls before changing an owner. |
| basedpyright        | Defer                           | Adds a Pyright-derived checker/editor surface to an existing Pyright advisory and Mypy blocking policy. Additional diagnostics need a measured precision/overlap comparison, not a second default type gate.                                                                                      |
| Biome               | Adopt existing #13 decision     | Preserve package-bound formatting/import assists with lint disabled, complementary to Oxlint and publint.                                                                                                                                                                                         |
| Betterleaks         | Defer changes to #52            | Retain current selection while its dedicated comparison and redaction/no-network proof remain open. No scanner swap, expanded verification or replacement decision is made here.                                                                                                                  |

“Adopt existing” retains a source choice already made. “Adapt” permits only the named bounded
follow-up's implementation under the user's selected issue scope. “Defer” requires the documented
new evidence before reconsideration; it is not a standing recommendation to add the tool later.
“Reject as an additional default” does not deny the provider's utility in another context.

## Rust adapter boundaries handed to #38 and #39

The cargo-machete recommendation uses the official 0.10.1 release and immutable source
`431e75731b681a69a4cfdeb1315b505778bb5c70`. Its normal JSON scan is fast source-pattern analysis and
does not prove a dependency is unused under every feature, macro or generated-code path. Keep that
uncertainty visible, retain specific reviewed exceptions, and normalize package/manifest/dependency
identity. Upstream documents exit 0 for no findings, 1 for findings and 2 for processing errors. Do
not use `--with-metadata`, which upstream warns may modify `Cargo.lock`; never invoke a fix or run a
consumer build as part of this capability. Missing, tampered or failed providers cannot produce a
clean result.

The cargo-semver-checks recommendation uses the official 0.52.0 release and immutable source
`7b38a16f0c5d5b51d2bf1f8b0e84d57359bd78f5`. This version declares build MSRV 1.93 and supports a
specific changing rustdoc JSON format set. EgoLint's own Rust 1.85.1 toolchain is not automatically
a compatible provider tuple. #39 must qualify and record the actual executable, Rust/rustdoc,
feature, target, source and baseline identities; a supported older tuple may instead be deliberately
pinned with its own proof. Do not silently upgrade the caller's toolchain.

Default registry-baseline lookup is prohibited in the proposed adapter. Require a declared
publishable library and an immutable baseline before execution, handle first releases/private crates
truthfully, and isolate any Cargo/rustdoc build work from the consumer checkout. Generating rustdoc
can execute consumer build scripts; an offline environment alone does not make untrusted build code
safe. The implementation must select an explicit trusted-build boundary or prebuilt exact rustdoc
inputs, bound resources, and preserve source/index/lockfile bytes. Incompatible provider data is
unavailable evidence, not API compatibility. The matrix does not pretend one output JSON flag
guarantees complete rule/span normalization; #39 must prove its exact provider output interface.

Both adapters are host placements. No full-engine layer or image size is added by this audit, and no
image increase was measured. The measured official archive and executable sizes are acquisition and
host-disk costs, not compressed image deltas or peak memory estimates. Runtime budgets and platform
support remain qualification questions for the implementation issues.

## Executed evidence and limits

The committed [cargo-machete receipt](../evidence/tool-gap-audit/cargo-machete-probes.v1.json)
records three real-provider controls using small local path dependencies: used returns 0, unused
returns 1, and an explicit ignore returns 0. Every four-file fixture remains byte-identical, no
lockfile is created, and strace observes zero network syscalls. Measured wall times include tracing
overhead and are not a scalability benchmark. Observation is distinct from enforced network
isolation.

Replay using an independently provisioned, hash-verified exact provider; the script neither
downloads nor installs it:

```sh
python3 scripts/probe_tool_gap_audit.py \
  --cargo-machete "path/to/cargo-machete" \
  --provider-sha256 "f94495fdff51b1d669c286e60e768ed19df1acb9f6929a6f6b954433e375e9b5"
```

The source evidence and metadata for the other candidates are explicitly recorded as source review.
They were not installed, executed, benchmarked or adopted by this audit. Unmeasured runtime, peak
memory and image impact remain unavailable rather than receiving guessed scores. No Docker build,
hosted Actions, non-Linux, interactive editor, signed release or fleet adoption was performed.
[#5](https://github.com/egohygiene/egolint/issues/5) retains the unrun full-engine and actual
distribution/adoption qualification.

## Follow-up without parallel policy

Three source observations should guide existing owners:

1. **TOML routing:** Tombi is declared canonical, but `.config/formatters/ownership.v1.json` routes
   `.toml` through its lint-only class with `formatter: null`. Retain that limit in the
   [#53 formatter](formatter-ownership.md) contract; an explicit future routing change should
   consume Tombi rather than add Taplo/dprint as competing defaults.
2. **Secret-scanner severity:** scanner ownership calls TruffleHog advisory, while the security
   profile and generated MegaLinter matrix mark it blocking. #52 must reconcile actual ownership and
   precision before claiming a non-overlapping default. This audit does not silently weaken either
   declaration.
3. **Provider setup:** several retained complementary catalog commands use `uvx` or `go run`; a pin
   alone does not establish offline availability. New #38/#39 adapters must require a provisioned
   executable rather than install during validation. The later #126 adoption audit should keep the
   same distinction for older adapters.

The decision matrix supplies selection/placement evidence to #35 and formatter precedence evidence
to #53; those existing source catalogs remain authoritative. #38/#39 are the only new provider
implementations authorized in the selected batch. No extra candidate implementation or issue is
created here. Revisit this dated matrix during comprehensive audit #126 after the implementation
queue, preserving measured evidence, rejected alternatives and unresolved scope.
