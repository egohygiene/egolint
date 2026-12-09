# Build a local engine for a source trial

Use a trusted, reviewed EgoLint Git checkout. Python 3.11+, Git and Docker are required for this
explicit developer build. Native `egolint validate` does not need this image.

```sh
python3 scripts/build_trial_image.py
```

The default only prints a JSON plan. It resolves the committed producer revision and the two
reviewed full-engine base-image digests in `.config/release/base-images.v1.json`. It neither pulls
nor builds an image. Inspect the source revision, base pins, platform and tag.

To actually download the bases/dependencies and build:

```sh
python3 scripts/build_trial_image.py --build --tag egolint-full:trial
```

The build requires clean tracked source. It uses a bounded temporary archive of the selected commit,
excluding untracked files (including local caches), `.git` and sibling consumer repositories. It
rejects links, traversal and mismatched pin/Dockerfile inputs, then removes its owned temporary
context. Git export attributes apply; an omitted required input fails rather than being replaced
from the working copy. Docker's build status is preserved. No registry push, release, pruning or
consumer source change is performed. Ordinary Docker build caches and the successful local image
remain.

The full engine is qualified for `linux/amd64` only. An ARM Mac may need explicitly configured
Docker emulation; this helper does not qualify native ARM64 support. The upstream full engine is
large. This batch has not built or executed it; controller/argument/archive tests do not establish
engine qualification.

## Run it against another checkout

Install the native CLI from the same clean checkout into a revision-specific prefix, so a prior
alpha with the same package version cannot silently stand in for this source:

```sh
set -e
trial_revision="$(git rev-parse --verify HEAD)"
trial_prefix="${XDG_DATA_HOME:-$HOME/.local/share}/egolint/$trial_revision"
cargo install --locked --path . --bin egolint --root "$trial_prefix"

# Replace this with your consumer checkout; keep it separate from EgoLint's source.
consumer_repo="/absolute/path/to/your/repository"
"$trial_prefix/bin/egolint" --workspace "$consumer_repo" validate --profile fast

# The explicit build must succeed before this engine check is attempted.
python3 scripts/build_trial_image.py --build --tag egolint-full:trial
"$trial_prefix/bin/egolint" --workspace "$consumer_repo" lint \
  --profile fast --image egolint-full:trial --pull-policy never --network none
```

`validate` checks the native repository policies. `lint` additionally runs the selected MegaLinter
engine; a successful image build alone is not a lint result. Both keep source read-only and write
evidence under the consumer's `.reports/egolint/`. Findings can fail the command;
execution/configuration/unavailable checks remain distinct. A zero exit can still retain advisories,
including an absent release declaration on a new consumer.

Start with `fast`. Broader profiles may need explicit pinned host analyzers or cached vulnerability
data; keep missing-tool/data outcomes visible. See [Cargo Machete setup](cargo-machete.md) for the
Rust dependency-usage prerequisite. No updater, fixer or network credential verification is enabled
by this trial. See [consumer integrations](../integrations/README.md) for output/privacy boundaries.
