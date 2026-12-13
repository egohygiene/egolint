#!/usr/bin/env sh
# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT
# Explicit opt-in example. Install only after reviewing the synthetic policy.
set -eu
while read -r local_ref local_sha remote_ref remote_sha; do
	test -n "$local_sha" && test -n "$remote_ref" && test -n "$remote_sha"
	case "$local_ref" in
	refs/heads/*)
		egolint branch-ref --policy integrations/branch-ref/candidate-policy.json \
			--ref "$local_ref" --context local-push
		;;
	*) : ;;
	esac
done
