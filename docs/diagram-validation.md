<!-- Copyright 2026 Ego Hygiene -->
<!-- SPDX-License-Identifier: MIT -->

# Offline diagram syntax capability

Issue #74 supplies an explicit host adapter and a versioned contract for a separate Relay profile
upgrade. Run the immutable source checkout against explicit relative source paths:

```sh
python3 scripts/diagram_validation.py --workspace /path/to/consumer -- \
  docs/architecture.md diagrams/services.mmd
```

The command writes sanitized JSON to stdout and preserves sources. It never installs tools, loads
consumer configuration, mounts a consumer repository into the parser, or renders a diagram. No CLI,
workflow, image, required-policy or fleet activation is added automatically. The contract is
[capability.v1.json](../.config/diagrams/capability.v1.json); the report schema is
[report.v1.schema.json](../.config/diagrams/report.v1.schema.json).

## Format owners and qualified scope

| Format      | Immutable upstream review                                                                                                                           | Disposition                                                                                                                                                                                                          |
| ----------- | --------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Mermaid     | [`@mermaid-js/parser` 2.0.1](https://github.com/mermaid-js/mermaid/blob/21f72f07ea22c0af48a3149c550654e80d8e40cb/packages/parser/src/parse.ts), MIT | Qualified upstream syntax parsing for `info`, `pie`, `packet`/`packet-beta`, `architecture-beta`, and `gitGraph`.                                                                                                    |
| Mermaid CLI | [12.2.0](https://github.com/mermaid-js/mermaid-cli/blob/a5372aa93ff4effdc7fe9d91c3371f980c15346e/src/index.js)                                      | Not adopted: Puppeteer rendering and caller configuration are unnecessary for this AST parser scope.                                                                                                                 |
| PlantUML    | [1.2026.10](https://github.com/plantuml/plantuml/blob/a00eddaf700c0681a642ddd11c4f95e0ade8cdc9/src/main/java/net/sourceforge/plantuml/Run.java)     | Unavailable: check/pipe entrypoints include preprocessing; no standalone pure grammar entrypoint, JVM profile, imports/includes or preprocessor execution is qualified here. Java is never launched by this adapter. |
| Excalidraw  | [0.18.1](https://github.com/excalidraw/excalidraw/blob/a2ec2889babf7d2295469c6d90ebe77fae57df84/packages/excalidraw/data/json.ts), MIT              | Unavailable: the owner import guard checks the envelope, while restore/import can normalize or drop data. It is not a strict validator for file versions and every element.                                          |

The upstream Mermaid function throws on lexer/parser errors. That establishes syntax acceptance for
this exact subset. It does not run Langium semantic validators, resolve graph references, check
layout, load icons or assets, or establish whole-language Mermaid validity. Legacy flowcharts and
every other unqualified kind remain `unknown`; there is no handwritten grammar or renderer fallback.
Successful discovery or rendering is never validation evidence.

PlantUML includes, imports and remote resources are not interpreted. Excalidraw embedded images,
scripts, application state and unsupported versions are not decoded or restored; even a plausible
version-2 envelope remains unavailable. Mermaid initialization/front matter, callback declarations,
includes/imports and script declarations are boundary exclusions, reported unavailable. Other text
and URI-like labels are inert parser input: they are not fetched or rendered, and their assets are
not validated. There is no consumer callback, plugin, CSS, browser, Graphviz or renderer
configuration surface.

## Acquisition and actual OS boundary

Provision tools separately before checking. The provider has an isolated frozen lockfile; do not let
pnpm select the root workspace instead:

```sh
pnpm --ignore-workspace --dir integrations/diagram-validation \
  install --frozen-lockfile --ignore-scripts
```

This acquisition step may use the network. The checker has no acquisition path.
`provider-inventory.json` hashes each approved published package file; the lockfile pins all nine
packages with integrity hashes. Markdown extraction uses the upstream `markdown-it` 15.0.3
CommonMark preset without plugins or caller options. Dependencies retain their upstream license
files and authority.

The controller requires Python 3.12 or newer. The qualified Linux x86_64 tuple is Node 24.19.0,
bubblewrap 0.12.0, the pinned `prlimit` executable and the exact shared-library hashes in
`runtime.json`. Different bytes, absent packages, unavailable namespaces or another platform produce
unavailable evidence. Matching version prose alone does not suffice. No unsupported tuple falls back
to host parsing. A future runtime refresh needs a new reviewed pin and replay of the actual
qualification controls.

The trusted controller first copies and hashes approved runtime/provider files into a private
temporary snapshot. It reads only explicitly selected source files through no-follow descriptors.
Runtime libraries and provisioned packages are trusted acquisition inputs, not consumer inputs. The
Node child sees only read-only copies of those approved files, its worker, private proc/dev views
and an 8-MiB ephemeral tmpfs. It receives source bytes on stdin; no consumer root, home directory,
host configuration or inherited environment is exposed.

Bubblewrap creates user, mount, PID, IPC, UTS, cgroup and network namespaces, drops capabilities and
uses parent-death handling. The separate network namespace has no host interface. `prlimit` applies
a three-second CPU limit, one-GiB address-space limit, zero file-size/core limits and 64
descriptors. Node also caps its old heap at 128 MiB, disables native addons and dynamic code
generation, and uses jitless execution. The parent supervises nonblocking pipes, enforces an
eight-second deadline and a 32-KiB combined stdout/stderr budget, then kills the process group on
failure. Parsing failure, resource failure and missing isolation cannot become syntax acceptance.

This is an OS boundary for the child parser. It is not an OS sandbox for the trusted
acquisition/controller itself or protection against a hostile kernel or toolchain installer. No host
writable mount is provided; writes to an ephemeral namespace do not mutate host files. Raw provider
prose and stack traces are discarded.

## Inputs, regions and failure semantics

Select at most 16 unique files, each at most 128 KiB, with normalized relative paths. Traversal,
symlinks, Git metadata, non-regular files, binary UTF-8 errors and mutation during reading are
unavailable. There is no recursive scan. Standalone extensions are `.mmd`, `.mermaid`, `.puml`,
`.plantuml` and `.excalidraw`; `.md` and `.markdown` use upstream CommonMark fence tokens.

Recognized top-level fence labels are `mermaid`, `plantuml`, `puml` and `excalidraw`; backticks,
tildes and zero to three spaces of indentation are supported. Nested blockquote/list embeddings are
explicitly unavailable. Unclosed diagram fences are `truncated`, despite CommonMark permitting a
fence to end at EOF. More than 32 diagram fences yields truncated evidence before any of them is
accepted. Other code fences are ignored; a document with no diagram sources is unknown. The final
report is limited to 256 KiB.

`valid`, `invalid`, `unknown`, `unavailable`, `empty` and `truncated` remain separate states.
`complete` describes execution within the declared syntax scope; an invalid syntax result can be
complete. Exit 0 requires every selected source to be accepted in that scope. Exit 1 reports
complete syntax rejection. Exit 3 preserves every incomplete or failed capability/input state.

Diagnostics contain closed rule IDs, static remediation, relative paths, SHA-256 identities and
positive source regions. Lines and UTF-16 columns are one-based; Markdown indentation offsets are
restored. EOF errors use the selected region's end. The outer digest covers exact source bytes;
per-fence digests cover CommonMark-extracted content. Labels, source fragments, ASTs, environment
values, raw errors and host paths are not retained. Invalid paths are suppressed rather than echoed.

## Qualification and Relay handoff

```sh
EGOLINT_REQUIRE_DIAGRAM_PROVIDER=1 python3 -m unittest discover \
  -s tests -p test_diagram_validation.py -v
```

Required mode fails when the actual provider tuple is absent; it does not silently skip
qualification. Source-only environments can run envelope tests and receive an explicit
optional-provider skip. The retained evidence states the exact passes and limitations.

The real provider controls cover five upstream grammar kinds, syntax errors, standalone/Markdown
extraction, hostile declarations, unsupported formats, unknown/empty/truncated evidence, stable
sanitized regions and source/mode preservation. Separate trusted probe workers test OS mechanisms,
not diagram semantics: an unmapped host canary cannot be read, a read-only provider file cannot be
changed, the child network namespace differs, and an active host loopback listener receives no
connection. Actual flood, CPU-loop and watchdog processes exercise resource enforcement; malformed
protocol cannot become clean.

The immutable handoff pins the producer revision and every consumed artifact by SHA-256. Relay must
verify both, provision the exact runtime separately, preserve this syntax-only scope and every
incomplete state, and upgrade its profile/adapter in a separate change. Existing Relay discovery
completeness does not change. Required enforcement, release and fleet rollout remain separate
decisions.
