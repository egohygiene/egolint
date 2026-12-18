#!/usr/bin/env sh
# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT
# Explicit opt-in example. Install only after reviewing the synthetic policy.
set -eu
binary=${EGOLINT_BIN:-egolint}
policy=${EGOLINT_BRANCH_POLICY:-integrations/branch-ref/candidate-policy.json}
while read -r local_ref local_sha remote_ref remote_sha extra; do
  test -n "$local_ref" && test -n "$local_sha" && test -n "$remote_ref" && test -n "$remote_sha" && test -z "$extra" || exit 2
  test "$local_ref" != '(delete)' || continue
  case "$remote_ref" in
  refs/heads/*) context=local-push ;;
  refs/tags/*) context=tag ;;
  *) context=local-push ;;
  esac
  "$binary" branch-ref "--policy=$policy" "--ref=$remote_ref" "--context=$context"
done
