# Authored header-workflow fixtures

These files are synthetic test data for issue #47. Embedded holder names and historical years do
not assert actual ownership of a repository or contribution. The `.fixture` suffix keeps negative
source examples outside the first-party insertion gate. The qualification utility materializes
these exact bytes under the paths in `cases.json` inside a disposable directory.

`cases.json` supplies an explicit synthetic holder, year range and license. Cases cover authored
source, a shebang, historical/multiple owners, unusual filenames, binary/JSON/CRLF sidecars,
unsupported syntax, and generated/vendor/fixture/lock exclusions. Explicit `REUSE.toml` side metadata
in the disposable project covers the deliberately excluded or unsupported files; exclusion from
header insertion never means exclusion from licensing coverage.

The utility proves both negative and positive actual REUSE lint outcomes, idempotent annotation,
retained notices after copy/rename, refusal of absent rights declarations and symlinks, and recovery
with a reverse Git patch plus captured POSIX modes. Git alone does not preserve every permission
under a restrictive umask. It also demonstrates Copywrite's plan/default-write distinction against
a separate synthetic Git history. No current project source is annotated.

See [the operating guide](../../../docs/header-workflows.md) and
[the exact receipt](../../../evidence/header-workflows/qualification.v1.json). Actual execution covers
Linux x86_64 only; CRLF and portable/unusual path data do not establish Windows or macOS execution.
