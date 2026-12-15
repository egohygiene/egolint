# Try EgoLint in another repository

Start with native checks. They use the same public CLI locally and in the manual GitHub Action,
without Docker or a published image. Native checks cover repository policy; MegaLinter's source
linters run only in the explicit engine route below. This is a source-pinned alpha trial.

## Local native check

From the root of the repository you want to check, with Git and Rust 1.85+ installed:

```sh
trial_revision="ea893fc1e87d0c507d4319a7ffa6b35ec919aa10"
trial_prefix="${XDG_DATA_HOME:-$HOME/.local/share}/egolint/$trial_revision"
consumer_repo="$(git rev-parse --show-toplevel)"

cargo install --locked --git https://github.com/egohygiene/egolint.git \
  --rev "$trial_revision" --bin egolint --root "$trial_prefix" &&
  "$trial_prefix/bin/egolint" --workspace "$consumer_repo" validate --profile fast --enforcement observe
```

The prefix includes the full source revision, so another alpha with the same package version cannot
silently stand in for this trial. No shell startup file or consumer configuration is rewritten. Use
the printed full executable path again; adding it to PATH is optional.

This matches the manual workflows' native/fast/observe starting point. Observe retains findings
without blocking on them; configuration and execution failures still fail. To make findings
blocking, repeat the command with `--enforcement enforce`. For a repository-owned default, adapt the
[image-free native starter](../examples/egolint.native.toml) as `egolint.toml`, preserving any
existing configuration. No configuration file is required for this trial.

Inspect `.reports/egolint/run.json` and `.reports/egolint/egolint.sarif` in the consumer. Exit 0
means the selected adoption result passed and may include findings in observe mode. Exit 1 means
blocking findings, 2 means an invocation/configuration error, 3 means incomplete execution, and 4
means a filesystem/serialization/internal failure. For example, a new repository without a release
declaration can have a visible advisory without blocking the first native trial. Keep missing or
unavailable evidence visible rather than changing policy just for a green result.

Native checks run against the selected whole workspace. Broader profiles can select pinned host
providers; see [Cargo Machete setup](cargo-machete.md). Start with `fast` and inspect its output.

## Minimal manually triggered GitHub Action

Copy [native.example.yml](../integrations/github/native.example.yml) to
`.github/workflows/egolint.yml` in the consumer and merge that caller onto its default branch.
Select **Actions → EgoLint native check → Run workflow**. It checks the selected whole repository
with `fast`/`observe`, reads normal repository configuration, retains the findings and enables no
automatic runs or artifact uploads. It uses an immutable source pin and `contents: read`, with
checkout credentials disabled. The Action builds the CLI with Rust; it needs no Docker or engine
image. Existing lint workflows can stay in place throughout the trial.

Review the run log and the canonical reports in its runner workspace. If you want downloadable
canonical reports, use one of the configurable workflows below and select retention explicitly.
Hosted execution uses the account's runner allowance; installing a manual caller does not itself
dispatch a run.

## Configurable manual workflows

For the thin shared Relay caller with explicit adoption controls, use the
[shared workflow guide](shared-workflow.md). The direct example below additionally offers the opt-in
source-built engine route.

Copy [manual.example.yml](../integrations/github/manual.example.yml) into your repository as
`.github/workflows/egolint.yml` and merge that workflow onto the default branch. Then select
**Actions → EgoLint manual trial → Run workflow**:

1. Leave `execution` as `native`, `profile` as `fast` and `enforcement` as `observe` for the first
   run.
2. Optionally supply a consumer-relative `config` path, including paths with spaces. Empty uses
   normal discovery. The chosen workflow profile and enforcement explicitly override the file.
   `ratchet` also needs reviewed baseline configuration and an explicit `evaluation_date`; the
   workflow never creates or accepts a baseline for you.
3. Choose whether to retain canonical reports. Retention is off by default; selected reports are
   available to repository readers for three days. Raw MegaLinter reports/logs are never uploaded by
   this example.
4. Read the result and annotations. Enforce/manual/ratchet can block on findings according to their
   mode. Observe keeps those findings visible. Invocation and runtime failures stay failures.

The workflow runs only through `workflow_dispatch`; copying it enables no push, PR or scheduled
runs. It grants only `contents: read`, persists no checkout credentials and separates the consumer
checkout from the immutable EgoLint source checkout. The reviewed source pin is included; it is not
a claimed published release. Change it only after reviewing another full source revision.

Ubuntu 24.04 supplies the Bash/Git/Rust/Python tools used here. Broader profiles explicitly
provision the checksum-pinned Rust dependency analyzer when selected. The native Action is currently
Linux-only; native CLI validation is the local route on other hosts, with actual platform
qualification recorded separately.

The same workflow is installed in EgoLint as **EgoLint manual trial**, so it can be tested directly
after this workflow lands. This change does not dispatch a hosted run. GitHub-hosted execution uses
your account's applicable runner allowance/billing; trigger it only when intended.

## Source-built engine trial

Select `execution: engine` in the same manual workflow to explicitly build the existing full engine
from the pinned source and reviewed base digests, then call the same Action with `command: lint`.
Its local trial image uses `pull-policy: never` and container network `none`; a failed image build
stops the lint step. The source build downloads bases/dependencies and can be large/slow. No
published EgoLint GHCR image is required, and no image is pushed.

For local engine use, follow [the local engine guide](local-engine.md). Build from a separate clean
EgoLint source checkout, then run the installed CLI against the consumer. The full engine remains
Linux AMD64; ARM emulation is not native ARM64 qualification. Actual full-image and hosted/`act`
execution are separate from the source/controller tests recorded for this batch.

## What to send back from a trial

Record the producer revision, local OS/architecture or workflow URL, command/profile, exit code and
the relevant canonical diagnostic. Keep raw source excerpts, credentials, private logs and
consumer-specific telemetry private. Review the source/dependency applicability before changing
configuration. Leave existing lint tools in place until the trial has an accepted baseline.
