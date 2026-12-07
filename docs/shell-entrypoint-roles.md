# Sourced shell entrypoints and executable-mode review

The applicability decision for [#124](https://github.com/egohygiene/egolint/issues/124) uses the
existing version-1 suppression contract. It does not add a role registry, role inference, a new
contract field, a filename exemption or an automatic `chmod` operation. The default
`EGO-PORT-EXEC-001` policy, severity, message and fingerprint remain unchanged.

A shebang selects an interpreter when a file is executed. It does not establish that direct
execution is the intended interface. A shell file can deliberately be sourced into the current
session to define functions, aliases or state. A child process cannot make those changes in its
caller.

## Evidence and decision

The original native inspection used EgoLint `7387cd7a2b034a24373fbf24faa0a177a2f64204` against
Mantle `dc6a6985e0da23cd026fb0b651372fe0e5116dd5`. The
[accepted receipt](repository-release-acceptance.md#current-mantle-source-consumer-receipt) records
`.shellrc` as Git mode `100644` with an interpreter shebang. That historical overall run exited 1
with 222 mixed-severity findings; its seven focused release checks separately passed.

The following immutable public sources were inspected for this decision:

| Source                                                                                                                                                                         | Observed role evidence                                                                                                                                                    |
| ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [Mantle README](https://github.com/egohygiene/mantle/blob/dc6a6985e0da23cd026fb0b651372fe0e5116dd5/README.md#quick-start), Git blob `14110dbd9cf44723e89181b20557aaa0838e1716` | Quick start explicitly runs `source "./.shellrc"`; Fish has a different sourced entrypoint.                                                                               |
| [Mantle `.shellrc`](https://github.com/egohygiene/mantle/blob/dc6a6985e0da23cd026fb0b651372fe0e5116dd5/.shellrc), Git blob `82be36529581568b05f732b067ce9ed08d2ccf58`          | Its comments describe a source entrypoint; its Bash direct-execution guard exits 64; it sources the initializer and returns shell-local state.                            |
| [EgoLint portability policy](../.config/rules/portability.toml)                                                                                                                | The existing rule checks an absolute interpreter shebang and Git index mode, without call-graph or invocation-role inference.                                             |
| [Repository-contract envelope](repository-contracts.md)                                                                                                                        | An explicitly selected pinned owner requirement can already require `executable = true`. Absence or `false` means no executable requirement, not proof of a sourced role. |
| [Suppression v1](../schemas/suppression.schema.json)                                                                                                                           | An explicit exact rule/path/fingerprint, accountable owner, justification, evidence and finite expiry already represent a reviewed exception.                             |

The README and guard are evidence for an owner's review. They do not authorize EgoLint to
reinterpret arbitrary source code or to waive findings automatically. The current decision is:

| Reviewed situation                                  | Default check and permitted disposition                                                                                                                            |
| --------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| Direct command, interpreter shebang, Git `100644`   | Keep the blocking finding. A maintainer can intentionally install Git `100755`; filesystem permission changes alone are not the Git-mode evidence.                 |
| Deliberately sourced shell entrypoint, Git `100644` | Keep the default finding until a maintainer explicitly selects a narrow, reviewed Suppression v1 exception. Do not add executable mode merely to satisfy the rule. |
| Unknown, mixed or ambiguous invocation role         | Keep the conservative default finding. A basename, `.sh` extension, `source` string, comment or lexical guard alone does not establish an exemption.               |
| Direct entrypoint required by an owner contract     | Its independent `executable = true` requirement remains blocking even if a portability finding is suppressed.                                                      |
| Rust `#![...]` attribute                            | Remains outside interpreter-shebang detection.                                                                                                                     |

No maintained Mantle configuration or mode is changed here. No example exception is selected for
Mantle here, and its repository has not been requalified with new operator policy. The original
receipt and its remaining findings retain their exact historical meaning.

## Conditional adoption with the existing contract

First select the actual consumer checkout and run the normal native command:

```sh
egolint --workspace "/path/to/reviewed-consumer" validate
```

Inspect `.reports/egolint/run.json`, the source file, actual call sites, the Git index mode and any
selected owner contract. Decide the role before preparing an exception. A filename or successful
process invocation is insufficient.

Use the published `egolint schema suppression` surface. The
[synthetic example](../tests/fixtures/shell-entrypoints/source-only.suppression.v1.json) is a real
version-1 configuration used by the regression controls; it is not Mantle policy and its fingerprint
must not be copied into a different consumer. For a real exception:

1. Select tool `EGOLINT_PORTABILITY` and rule `EGO-PORT-EXEC-001`.
2. Record both the exact workspace-relative path and that finding's current fingerprint. Do not use
   a rule-only or fingerprint-free blanket exception.
3. Name the maintaining owner and explain the sourced interface, reviewed call sites and why
   executable mode would misdescribe the interface.
4. Record local reviewed evidence, its source SHA-256 and immutable public references where
   applicable. Preserve the actual source/consumer commit in the review record.
5. Set a finite calendar `expires_on` date, review the complete JSON, and select it explicitly with
   an auditable evaluation date:

```sh
egolint --workspace "/path/to/reviewed-consumer" validate \
  --suppression "reviewed-source-only.json" \
  --evaluation-date "2026-12-07"
```

Installing the JSON file does not select it. Applied exceptions retain the original error-level
finding and fingerprint in the run report, record `suppressed_by` and an `applied` suppression
state, and appear as accepted external suppressions in SARIF. Exit 0 means the selected enforcement
accepted that exception; it does not establish an automatically validated source role. Other
command, unknown-role, release and repository-contract findings remain independently enforceable.

A wrong path, fingerprint or valid-but-different suppressible rule leaves the executable finding
blocking and records an unmatched-suppression warning. An unknown or non-suppressible rule is
invalid configuration. Expiry restores blocking behavior and adds `EGO-SUPPRESSION-EXPIRED`. Missing
ownership/evidence or a broad selector is invalid configuration. Stale configuration is visible
rather than silently discarded.

## Source-drift limit and re-review

The existing executable-rule fingerprint identifies the rule, path, position and diagnostic
including Git mode. It is **not a source-content hash**. A same-path, same-mode source edit can
retain that fingerprint. Suppression v1 validates an evidence digest's shape but does not
automatically compare that digest with the current file bytes or authenticate an upstream review.

Recompute and compare the recorded SHA-256 before adopting or renewing the exception, and re-review
after changes to the file, its callers, packaging or intended role. From the selected consumer root,
a reviewed SHA-256 can be checked without executing the shell file:

```sh
python3 - <<'PY'
from hashlib import sha256
from pathlib import Path

source = Path(".shellrc")
reviewed = "replace-with-the-reviewed-64-character-lowercase-sha256"
if sha256(source.read_bytes()).hexdigest() != reviewed:
    raise SystemExit("Source changed: re-review before selecting the exception")
PY
```

This is a review preflight, not a new EgoLint verifier. A source-bound dynamic waiver would require
a separately designed policy change. The regression suite deliberately demonstrates that current
same-path/mode edits retain the legacy fingerprint and can still match an old exception; it must not
be cited as automatic source-drift enforcement.

## Qualification boundary

The synthetic, versioned [fixture corpus](../tests/fixtures/shell-entrypoints/cases.v1.json)
exercises the actual native CLI and Git index. It covers source-only, missing-mode command, ready
command, unknown role, non-shell interpreter and Rust attribute controls; explicit versus unselected
exceptions; selectors, expiry and invalid configuration; unchanged source/tree and legacy
fingerprint behavior; and an independent owner executable requirement. An actual Bash control
demonstrates successful sourcing, rejected direct source-entrypoint execution and a genuine
command's executable permission requirement.

The same suite composes the existing Rust release fixture. It verifies seven passed focused release
slots before and after the exact source exception, agreement with run/SARIF exit behavior, and a
still-blocking release-workflow failure when the exception is active. It does not execute release
Tasks, hosted Actions, network publication or Mantle initialization. These local controls do not
establish macOS/Windows runtime qualification or consumer adoption.
