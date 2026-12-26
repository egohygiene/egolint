---
schema: aether.diagnosis-record/v1
id: diag-20261113-synthetic-probe
title: Synthetic unverified probe
status: open
created: "2026-11-13T00:00:00Z"
updated: "2026-11-13T00:00:00Z"
authors: [fixture-author]
scope: [governed-validation-example]
context:
  repository: example/public-fixture
  environment: local
  component: fixture
  artifact_version: unknown
  correlation_ids: []
symptom_summary: Authored synthetic symptom for demonstrating record validation.
reproduction: { status: not-attempted }
root_cause: { status: unknown, hypothesis_id: null }
remediation: { status: not-authorized }
validation: { status: not-run }
sensitivity: public
redactions: none
related: []
supersedes: []
superseded_by: []
---

# Synthetic diagnosis fixture

## 1. Fault Symptom

A synthetic probe is reported to stop early. This authored example records no real incident.

## 2. Environment and Scope

Only the example fixture is represented. No reproduction, remediation or publication is authorized.

## 3. Evidence Register

| Evidence ID | Timestamp | Classification | Source           | Statement            | Integrity and limitations |
| ----------- | --------- | -------------- | ---------------- | -------------------- | ------------------------- |
| E-001       | unknown   | reported       | authored fixture | Synthetic early exit | No actual execution       |

## 4. Investigation Trail

| Step | Timestamp | Action                      | Evidence | Result                |
| ---- | --------- | --------------------------- | -------- | --------------------- |
| 1    | unknown   | Record the synthetic report | E-001    | Awaiting reproduction |

## 5. Hypotheses

| Hypothesis ID | State    | Claim                                | Supporting evidence | Contradicting evidence | Disposition rationale |
| ------------- | -------- | ------------------------------------ | ------------------- | ---------------------- | --------------------- |
| H-001         | proposed | A synthetic input may be unavailable | E-001               | None observed          | Untested              |

## 6. Root Cause

Unknown. The proposed hypothesis is unconfirmed.

## 7. Remediation

Not authorized. No changes or rollback have run.

## 8. Validation

| Evidence ID | Timestamp | Check        | Represented artifact and environment | Outcome | Scope and limitations |
| ----------- | --------- | ------------ | ------------------------------------ | ------- | --------------------- |
| E-002       | unknown   | Reproduction | Authored fixture                     | not-run | No actual execution   |

## 9. Residual Risk and Unknowns

Reproduction, cause, remediation and verification remain unknown or unrun.

## 10. Related Artifacts

The adjacent synthetic declaration and index demonstrate structure only.
