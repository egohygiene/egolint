#!/usr/bin/env sh
# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT
# Explicit event data; one native engine and no policy grammar in this adapter.
set -eu
binary=${EGOLINT_BIN:-egolint}
policy=${EGOLINT_BRANCH_POLICY:-integrations/branch-ref/candidate-policy.json}
observe() {
  if test -n "$2"; then
    "$binary" branch-ref "--policy=$policy" "--context=$1" "--ref=$2"
  else
    "$binary" branch-ref "--policy=$policy" "--context=$1"
  fi
}
case "${GITHUB_EVENT_NAME:-}" in
pull_request | pull_request_target)
  observe pr-head "${GITHUB_HEAD_REF:-}"
  observe pr-base "${GITHUB_BASE_REF:-}"
  ;;
merge_group) observe merge-queue "${GITHUB_REF:-}" ;;
push)
  case "${GITHUB_REF:-}" in
  refs/tags/*) observe tag "$GITHUB_REF" ;;
  *) observe local-push "${GITHUB_REF:-}" ;;
  esac
  ;;
workflow_dispatch) observe "${EGOLINT_REF_CONTEXT:-unsupported}" "${EGOLINT_REF:-}" ;;
*) observe unsupported "" ;;
esac
