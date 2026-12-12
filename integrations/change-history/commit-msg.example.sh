#!/bin/sh
# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT
# Optional local hook; select an immutable trusted producer explicitly.

if [ "$#" -ne 1 ]; then
  printf 'Expected one commit-message file.\n' >&2
  exit 2
fi
case "${EGOLINT_SOURCE_ROOT:-}" in
/*) ;;
*)
  printf 'Set EGOLINT_SOURCE_ROOT to the absolute trusted producer checkout.\n' >&2
  exit 2
  ;;
esac
exec node "$EGOLINT_SOURCE_ROOT/scripts/change-history.mjs" check --message-file "$1" --mode observe
