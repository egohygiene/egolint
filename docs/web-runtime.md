# Explicit managed-loopback web quality runs

Use one declaration for a manually configured web repository or a generated Vite consumer. EgoLint
does not guess package scripts, discover ports or launch a browser in ordinary linting. This is an
opt-in host adapter in observe mode.

```sh
egolint --workspace /path/to/web-repo web-runtime \
  --manifest egolint.web-runtime.json --python /path/to/venv/bin/python
# Add --execute to run the reviewed build, owned server and quality provider.
```

Missing declarations report `skipped`. Planning reads and validates only source; it does not probe
executables or start processes. The [closed schema](../.config/web/runtime.v1.schema.json) requires:

- An explicit full represented source revision and trusted literal build/serve argv arrays,
  interpreted without a shell.
- A literal HTTP loopback readiness URL on a non-reserved unprivileged port, plus 1–16 same-origin
  route paths. Redirects, credentials, external targets, query/fragment targets and encoded path
  escapes refuse.
- Absolute or repository-relative executables for Pa11y or Lighthouse and its Chromium browser, each
  bound by exact version output and executable SHA-256. The caller supplies already installed tools;
  no download occurs.
- Per-phase and overall deadlines (overall at most 300 seconds), plus selected audit budgets.
  Numeric audit budgets are maxima; `score:AUDIT_ID` budgets are score minima. Pa11y uses
  `pa11y.error`/`pa11y.warning` count budgets.

The managed server must echo its unpredictable `EGOLINT_WEB_RUN_NONCE` as
`{"egolint_run_nonce":"..."}` at the readiness URL. Import the opt-in
[`vite-readiness.mjs`](../integrations/web/vite-readiness.mjs) plugin in a Vite configuration and
select `/.well-known/egolint` for readiness. The plugin handles dev and preview middleware and adds
no production asset. Other servers can implement the same tiny readiness response. An occupied port
or unrelated readiness response never grants authority over that server.

The worker reuses the optional [Python dependencies](../integrations/governed/requirements.txt) and
existing bounded host-capture seam. Build, server and provider run in owned POSIX process groups;
deadlines, bounded private output and cleanup apply to owned descendants. Each route is probed
without redirects before its fixed provider argv executes. Results retain normalized audit IDs,
measurements, units and individual thresholds. Unavailable/manual audits remain partial; there is no
aggregate green score. Exit zero in observe mode can contain findings. Inspect the report;
configuration/runtime unavailability returns two.

The initial target is restricted to managed loopback. A browser network sandbox is **not
established**: page subresources and provider behavior are not claimed to be network isolated.
Execute only trusted build/server/provider code and reviewed pages. Local reports never publish raw
HTML, screenshots, traces, commands or captured process output. No artifact upload is selected.

Current controls run an actual disposable HTTP server with synthetic provider processes. They cover
readiness ownership, cleanup, occupied ports, redirect refusal, changed tool identity,
build/deadline failures, score/count budgets and unavailable audit states. They do not qualify a
real Pa11y/Lighthouse/Chromium run, browser isolation or a real Holon-generated consumer. Holon's
current blueprint has no canonical runtime declaration to adopt. Those remaining consumer/runtime
checkpoints stay in #40 and the foundation roadmap.

ADR not required: this uses the existing explicit optional host adapter and capture boundary. It
adds no default browser execution or upstream declaration authority.
