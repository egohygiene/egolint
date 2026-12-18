# Governed validation examples

All records, claims, hashes, revisions and clocks here describe authored synthetic fixtures. They
are not execution receipts or support claims about EgoLint. Run from the producer checkout root with
the explicitly provisioned optional Python environment:

```sh
egolint governed diagnosis --declaration examples/governed/diagnosis-capability.json \
  --index examples/governed/diagnosis-index.json --as-of 2026-11-14T00:00:00Z \
  --source-revision aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa --python /path/to/venv/bin/python \
  --write-report
egolint governed claims --declaration examples/governed/claim-selection.json \
  --as-of 2026-11-14T00:00:00Z --source-revision aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa \
  --python /path/to/venv/bin/python --write-report
```

The diagnosis index binds exact record bytes, represented revision and declared index clock. The
claim selection binds a public evidence copy to its owner-defined evidence ID and a marked
documentation section to its declared state/hash. The example HTTPS reference is never fetched;
matching a local copy does not authenticate its remote source.

<!-- egolint:claim:compatibility:start -->

| Synthetic fixture    | Declared state | Scope                            |
| -------------------- | -------------- | -------------------------------- |
| Linux/Python example | verified       | Authored provenance fixture only |

<!-- egolint:claim:compatibility:end -->

Both commands return observations in observe mode. Inspect the private report's status and findings:
process exit zero includes non-conformance and absence of records. The dated claim becomes stale
after its fixed validity window; changing the evaluation clock never renews it. Adapt the
declarations, selected paths, IDs and evidence in your own repository after review.
