#!/usr/bin/env bash

# Copyright 2026 Ego Hygiene
# SPDX-License-Identifier: MIT

set -o errexit
set -o nounset
set -o pipefail

readonly REPORT_ROOT=".reports/egolint"
MATCHER_INSTALLED="false"
COMMANDS_STOPPED="false"
COMMAND_TOKEN=""

fail() {
  printf "egolint-action: %s\n" "$1" >&2
  exit 2
}

remove_matcher() {
  if [[ ${MATCHER_INSTALLED} == "true" ]]; then
    printf "::remove-matcher owner=egolint::\n"
  fi
}

stop_workflow_commands() {
  IFS= read -r COMMAND_TOKEN <"/proc/sys/kernel/random/uuid" ||
    fail "could not allocate a workflow-command guard"
  [[ ${COMMAND_TOKEN} =~ ^[0-9a-f-]{36}$ ]] ||
    fail "workflow-command guard was malformed"
  printf "::stop-commands::%s\n" "${COMMAND_TOKEN}"
  COMMANDS_STOPPED="true"
}

resume_workflow_commands() {
  if [[ ${COMMANDS_STOPPED} == "true" ]]; then
    printf "::%s::\n" "${COMMAND_TOKEN}"
    COMMANDS_STOPPED="false"
  fi
}

cleanup() {
  resume_workflow_commands
  remove_matcher
}

require_choice() {
  local name="$1"
  local value="$2"
  shift 2
  local allowed=""
  for allowed in "$@"; do
    [[ ${value} == "${allowed}" ]] && return 0
  done
  fail "invalid ${name}; use a documented choice"
}

require_boolean() {
  require_choice "$1" "$2" "true" "false"
}

reject_controls() {
  local name="$1"
  local value="$2"
  if [[ ${value} =~ [[:cntrl:]] ]]; then
    fail "${name} may not contain control characters"
  fi
}

workspace_input="${INPUT_WORKSPACE:-.}"
check_command="${INPUT_COMMAND:-lint}"
profile="${INPUT_PROFILE:-fast}"
config="${INPUT_CONFIG:-}"
enforcement="${INPUT_ENFORCEMENT:-}"
image="${INPUT_IMAGE:-}"
allow_unpinned="${INPUT_ALLOW_UNPINNED_IMAGE:-false}"
pull_policy="${INPUT_PULL_POLICY:-always}"
network="${INPUT_NETWORK:-none}"
megalinter_config="${INPUT_MEGALINTER_CONFIG:-}"
repository_contract="${INPUT_REPOSITORY_CONTRACT:-}"
repository_continuity="${INPUT_REPOSITORY_CONTINUITY:-}"
continuity_base="${INPUT_CONTINUITY_BASE:-}"
continuity_head="${INPUT_CONTINUITY_HEAD:-}"
continuity_disposition="${INPUT_CONTINUITY_DISPOSITION:-}"
continuity_transition="${INPUT_CONTINUITY_TRANSITION:-pull-request}"
continuity_live_verification="${INPUT_CONTINUITY_LIVE_VERIFICATION:-unavailable}"
continuity_live_evidence="${INPUT_CONTINUITY_LIVE_EVIDENCE:-}"
continuity_parallel_heads="${INPUT_CONTINUITY_PARALLEL_HEADS:-}"
repository_intelligence="${INPUT_REPOSITORY_INTELLIGENCE:-}"
repository_presentation="${INPUT_REPOSITORY_PRESENTATION:-}"
release_adoption_state="${INPUT_RELEASE_ADOPTION_STATE:-}"
represented_commit="${INPUT_REPRESENTED_COMMIT:-}"
suppression="${INPUT_SUPPRESSION:-}"
evaluation_date="${INPUT_EVALUATION_DATE:-}"
changed_only="${INPUT_CHANGED_ONLY:-true}"
governed_declaration="${INPUT_GOVERNED_DECLARATION:-}"
governed_as_of="${INPUT_GOVERNED_AS_OF:-}"
governed_source_revision="${INPUT_GOVERNED_SOURCE_REVISION:-}"
governed_index="${INPUT_GOVERNED_INDEX:-}"
governed_python="${INPUT_GOVERNED_PYTHON:-}"
governed=false
case "${check_command}" in diagnosis | claims) governed=true ;; *) ;; esac

[[ -n ${GITHUB_WORKSPACE:-} ]] || fail "GITHUB_WORKSPACE is required"
[[ -n ${GITHUB_ACTION_PATH:-} ]] || fail "GITHUB_ACTION_PATH is required"
[[ -n ${RUNNER_TEMP:-} ]] || fail "RUNNER_TEMP is required"
[[ -n ${GITHUB_OUTPUT:-} ]] || fail "GITHUB_OUTPUT is required"
[[ -n ${HOME:-} ]] || fail "HOME is required"
[[ ${RUNNER_OS:-} == "Linux" ]] || fail "this composite action supports Linux runners only"
reject_controls "GITHUB_WORKSPACE" "${GITHUB_WORKSPACE}"
reject_controls "GITHUB_ACTION_PATH" "${GITHUB_ACTION_PATH}"
reject_controls "workspace" "${workspace_input}"
reject_controls "command" "${check_command}"
reject_controls "config" "${config}"
reject_controls "enforcement" "${enforcement}"
reject_controls "megalinter-config" "${megalinter_config}"
reject_controls "repository-contract" "${repository_contract}"
reject_controls "repository-continuity" "${repository_continuity}"
reject_controls "continuity-base" "${continuity_base}"
reject_controls "continuity-head" "${continuity_head}"
reject_controls "continuity-disposition" "${continuity_disposition}"
reject_controls "continuity-transition" "${continuity_transition}"
reject_controls "continuity-live-verification" "${continuity_live_verification}"
reject_controls "continuity-live-evidence" "${continuity_live_evidence}"
reject_controls "continuity-parallel-heads" "${continuity_parallel_heads}"
reject_controls "repository-intelligence" "${repository_intelligence}"
reject_controls "repository-presentation" "${repository_presentation}"
reject_controls "release-adoption-state" "${release_adoption_state}"
reject_controls "represented-commit" "${represented_commit}"
reject_controls "suppression" "${suppression}"
reject_controls "evaluation-date" "${evaluation_date}"
reject_controls "governed-declaration" "${governed_declaration}"
reject_controls "governed-as-of" "${governed_as_of}"
reject_controls "governed-source-revision" "${governed_source_revision}"
reject_controls "governed-index" "${governed_index}"
reject_controls "governed-python" "${governed_python}"
require_choice "command" "${check_command}" "lint" "validate" "diagnosis" "claims"
if [[ ${check_command} == "lint" ]]; then
  [[ -n ${image} ]] || fail "input 'image' is required for command 'lint'"
else
  [[ -z ${image} && -z ${megalinter_config} && ${allow_unpinned} == "false" ]] ||
    fail "native commands do not accept image, megalinter-config, or allow-unpinned-image"
  [[ ${network} == "none" ]] || fail "native commands do not accept engine network access"
fi
require_choice "profile" "${profile}" "fast" "holistic" "security" "dependency-debt"
require_boolean "allow-unpinned-image" "${allow_unpinned}"
require_boolean "changed-only" "${changed_only}"
require_choice "pull-policy" "${pull_policy}" "always" "missing" "never"
require_choice "network" "${network}" "none" "bridge"
if [[ -n ${enforcement} ]]; then
  require_choice "enforcement" "${enforcement}" "manual" "observe" "ratchet" "enforce"
fi
if [[ -n ${release_adoption_state} ]]; then
  require_choice "release-adoption-state" "${release_adoption_state}" \
    "required" "advisory" "exempt" "not-applicable"
fi

case "${workspace_input}" in
"" | /* | ../* | */../* | */..) fail "workspace must be repository-relative and may not traverse upward" ;;
*) ;;
esac

workspace="$(realpath --canonicalize-existing "${GITHUB_WORKSPACE}/${workspace_input}")"
github_workspace="$(realpath --canonicalize-existing "${GITHUB_WORKSPACE}")"
case "${workspace}" in
"${github_workspace}" | "${github_workspace}"/*) ;;
*) fail "workspace resolves outside GITHUB_WORKSPACE" ;;
esac
[[ -d ${workspace} ]] || fail "workspace is not a directory"

if [[ ${governed} == true ]]; then
  [[ -n ${governed_declaration} && -n ${governed_as_of} && -n ${governed_python} ]] ||
    fail "diagnosis/claims require governed-declaration, governed-as-of and governed-python"
  [[ ${enforcement} == "" || ${enforcement} == observe ]] ||
    fail "the selected governance inputs support observe only"
  [[ ${profile} == fast && -z ${config}${repository_contract}${repository_continuity}${repository_intelligence}${repository_presentation}${suppression}${evaluation_date}${release_adoption_state}${represented_commit}${continuity_base}${continuity_head}${continuity_disposition}${continuity_live_evidence}${continuity_parallel_heads} ]] ||
    fail "diagnosis/claims use their explicit declaration rather than native lint/profile inputs"
  [[ ${governed_as_of} =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}T[0-9]{2}:[0-9]{2}:[0-9]{2}Z$ ]] ||
    fail "governed-as-of must use YYYY-MM-DDTHH:MM:SSZ"
  [[ -z ${governed_source_revision} || ${governed_source_revision} =~ ^[0-9a-f]{40}$ ]] ||
    fail "governed-source-revision must be a full lowercase commit"
  [[ ${check_command} == diagnosis || -z ${governed_index} ]] || fail "claims do not accept governed-index"
  [[ ${governed_python} == /* && -x ${governed_python} ]] || fail "governed-python must name a trusted absolute executable"
  governed_python_resolved="$(realpath --canonicalize-existing "${governed_python}" 2>/dev/null)" || fail "governed-python is unavailable"
  governed_python_parent="$(realpath --canonicalize-existing "${governed_python%/*}" 2>/dev/null)" || fail "governed-python parent is unavailable"
  for python_location in "${governed_python}" "${governed_python_resolved}" "${governed_python_parent}"; do
    case "${python_location}" in
    "${workspace}" | "${workspace}"/*) fail "governed-python must be outside the inspected consumer" ;;
    *) ;;
    esac
  done
elif [[ -n ${governed_declaration}${governed_as_of}${governed_source_revision}${governed_index}${governed_python} ]]; then
  fail "governed inputs require command diagnosis or claims"
fi

for policy_path in "${config}" "${megalinter_config}" "${repository_contract}" "${repository_continuity}" "${repository_intelligence}" "${repository_presentation}" "${suppression}" "${governed_declaration}" "${governed_index}"; do
  if [[ -n ${policy_path} ]]; then
    case "${policy_path}" in
    /* | ../* | */../* | */..) fail "policy inputs must be workspace-relative and may not traverse upward" ;;
    *) ;;
    esac
  fi
done
if [[ -n ${config} ]]; then
  resolved_config="$(realpath --canonicalize-existing "${workspace}/${config}")" ||
    fail "config must name an existing workspace file"
  case "${resolved_config}" in
  "${workspace}"/*) ;;
  *) fail "config resolves outside the inspected workspace" ;;
  esac
  [[ -f ${resolved_config} ]] || fail "config must name a regular file"
fi
if [[ -n ${suppression} && -z ${evaluation_date} ]]; then
  fail "suppression requires evaluation-date"
fi
if [[ -n ${evaluation_date} ]]; then
  [[ ${evaluation_date} =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}$ ]] ||
    fail "evaluation-date must use YYYY-MM-DD"
fi
if [[ -n ${repository_continuity} ]]; then
  [[ -n ${continuity_base} && -n ${continuity_head} && -n ${continuity_disposition} ]] ||
    fail "repository-continuity requires continuity-base, continuity-head, and continuity-disposition"
  [[ -n ${evaluation_date} ]] || fail "repository-continuity requires evaluation-date"
  [[ ${continuity_base} == "unborn" || ${continuity_base} =~ ^[0-9a-f]{40}$ ]] ||
    fail "continuity-base must be a full lowercase Git SHA or unborn"
  [[ ${continuity_head} == "working-tree" || ${continuity_head} =~ ^[0-9a-f]{40}$ ]] ||
    fail "continuity-head must be a full lowercase Git SHA or working-tree"
  require_choice "continuity-disposition" "${continuity_disposition}" \
    "updated" "reviewed-no-change" "exception"
  require_choice "continuity-transition" "${continuity_transition}" \
    "pull-request" "post-merge"
  require_choice "continuity-live-verification" "${continuity_live_verification}" \
    "unavailable" "verified"
  if [[ ${continuity_live_verification} == "verified" ]]; then
    [[ -n ${continuity_live_evidence} ]] ||
      fail "verified continuity live state requires continuity-live-evidence"
  elif [[ -n ${continuity_live_evidence} ]]; then
    fail "continuity-live-evidence requires verified continuity live state"
  fi
elif [[ -n ${continuity_base} || -n ${continuity_head} || -n ${continuity_disposition} || -n ${continuity_live_evidence} || -n ${continuity_parallel_heads} ]]; then
  fail "continuity comparison inputs require repository-continuity"
fi
if [[ -n ${repository_intelligence} || -n ${repository_presentation} ]]; then
  represented_commit="${represented_commit:-${GITHUB_SHA:-}}"
  [[ -n ${represented_commit} ]] ||
    fail "represented-commit or GITHUB_SHA is required with semantic repository validation"
  if [[ ${represented_commit} != "unknown" && ${represented_commit} != "not-applicable" ]]; then
    [[ ${represented_commit} =~ ^[0-9a-f]{40}$ ]] ||
      fail "represented-commit must be a full lowercase Git SHA, unknown, or not-applicable"
  fi
elif [[ -n ${represented_commit} ]]; then
  fail "represented-commit requires repository-intelligence or repository-presentation"
fi

if [[ ${check_command} == "lint" && ${allow_unpinned} != "true" && ! ${image} =~ ^[A-Za-z0-9][A-Za-z0-9._/:@+-]*@sha256:[0-9a-f]{64}$ ]]; then
  fail "image must be pinned by sha256 digest"
fi
if [[ ${allow_unpinned} == "true" ]]; then
  if [[ ! ${image} =~ ^[A-Za-z0-9][A-Za-z0-9._-]*(:[A-Za-z0-9_][A-Za-z0-9_.-]*)?$ ]]; then
    fail "an unpinned smoke-test image must be a local name without a registry or digest"
  fi
  [[ ${pull_policy} == "never" ]] ||
    fail "an unpinned smoke-test image requires pull-policy 'never'"
fi

relative_workspace="${workspace#"${github_workspace}"/}"
[[ ${workspace} == "${github_workspace}" ]] && relative_workspace="."
reject_controls "resolved workspace" "${relative_workspace}"
report_prefix="${relative_workspace%/}/${REPORT_ROOT}"
[[ ${relative_workspace} == "." ]] && report_prefix="${REPORT_ROOT}"

if [[ ${governed} != true ]]; then
  {
    printf "run-report=%s/run.json\n" "${report_prefix}"
    printf "sarif-report=%s/egolint.sarif\n" "${report_prefix}"
    printf "repository-continuity-report=%s/repository-continuity.json\n" "${report_prefix}"
    printf "repository-intelligence-report=%s/repository-intelligence.json\n" "${report_prefix}"
    printf "repository-presentation-report=%s/repository-presentation.json\n" "${report_prefix}"
    printf "repository-release-report=%s/repository-release.json\n" "${report_prefix}"
    printf "debt-json=%s/debt.json\n" "${report_prefix}"
    printf "debt-markdown=%s/debt.md\n" "${report_prefix}"
    if [[ ${check_command} == "lint" ]]; then
      printf "raw-megalinter-json=%s/mega-linter-report.json\n" "${report_prefix}"
      printf "raw-megalinter-sarif=%s/mega-linter-report.sarif\n" "${report_prefix}"
    fi
  } >>"${GITHUB_OUTPUT}"
fi

target_directory="${RUNNER_TEMP}/egolint-action-target"
printf "::add-matcher::%s\n" \
  "${GITHUB_ACTION_PATH}/integrations/github/egolint-problem-matcher.json"
MATCHER_INSTALLED="true"
trap cleanup EXIT
cargo_environment=(
  "env" "-i"
  "CI=true"
  "HOME=${HOME}"
  "PATH=${PATH}"
  "CARGO_HOME=${RUNNER_TEMP}/egolint-action-cargo-home"
)
[[ -z ${RUSTUP_HOME:-} ]] || cargo_environment+=("RUSTUP_HOME=${RUSTUP_HOME}")
stop_workflow_commands
(
  cd "${GITHUB_ACTION_PATH}"
  "${cargo_environment[@]}" cargo build --locked --release \
    --manifest-path "${GITHUB_ACTION_PATH}/Cargo.toml" \
    --target-dir "${target_directory}" \
    --bin "egolint"
)
resume_workflow_commands

command=(
  "${target_directory}/release/egolint"
  "--workspace" "${workspace}"
  "${check_command}"
  "--profile" "${profile}"
)
if [[ ${governed} == true ]]; then
  command=("${target_directory}/release/egolint" "--workspace" "${workspace}"
    governed "${check_command}" "--declaration=${governed_declaration}"
    "--as-of=${governed_as_of}" "--python=${governed_python}" --write-report)
  [[ -z ${governed_source_revision} ]] || command+=("--source-revision=${governed_source_revision}")
  [[ -z ${governed_index} ]] || command+=("--index=${governed_index}")
else
  [[ -z ${config} ]] || command+=("--config" "${config}")
  [[ -z ${enforcement} ]] || command+=("--enforcement" "${enforcement}")
  [[ -z ${evaluation_date} ]] || command+=("--evaluation-date" "${evaluation_date}")
  if [[ ${check_command} == "lint" ]]; then
    command+=(
      "--runtime" "docker"
      "--image" "${image}"
      "--pull-policy" "${pull_policy}"
      "--network" "${network}"
    )
  fi
  [[ ${changed_only} == "true" ]] && command+=("--changed-only")
  [[ -z ${megalinter_config} ]] || command+=("--megalinter-config" "${megalinter_config}")
  [[ -z ${repository_contract} ]] || command+=("--repository-contract" "${repository_contract}")
  if [[ -n ${repository_continuity} ]]; then
    command+=(
      "--repository-continuity" "${repository_continuity}"
      "--continuity-base" "${continuity_base}"
      "--continuity-head" "${continuity_head}"
      "--continuity-disposition" "${continuity_disposition}"
      "--continuity-transition" "${continuity_transition}"
      "--continuity-live-verification" "${continuity_live_verification}"
      "--continuity-evaluation-date" "${evaluation_date}"
    )
    if [[ -n ${continuity_live_evidence} ]]; then
      IFS=',' read -r -a continuity_evidence_values <<<"${continuity_live_evidence}"
      for value in "${continuity_evidence_values[@]}"; do
        [[ -n ${value} ]] || fail "continuity-live-evidence contains an empty value"
        command+=("--continuity-live-evidence" "${value}")
      done
    fi
    if [[ -n ${continuity_parallel_heads} ]]; then
      IFS=',' read -r -a continuity_parallel_values <<<"${continuity_parallel_heads}"
      for value in "${continuity_parallel_values[@]}"; do
        [[ ${value} =~ ^[0-9a-f]{40}$ ]] ||
          fail "continuity-parallel-heads must contain full lowercase Git SHAs"
        command+=("--continuity-parallel-head" "${value}")
      done
    fi
  fi
  if [[ -n ${repository_intelligence} ]]; then
    command+=("--repository-intelligence" "${repository_intelligence}")
  fi
  if [[ -n ${repository_presentation} ]]; then
    command+=("--repository-presentation" "${repository_presentation}")
  fi
  if [[ -n ${release_adoption_state} ]]; then
    command+=("--release-adoption-state" "${release_adoption_state}")
  fi
  [[ -z ${repository_intelligence} && -z ${repository_presentation} ]] ||
    command+=("--represented-commit" "${represented_commit}")
  if [[ -n ${suppression} ]]; then
    command+=("--suppression" "${suppression}")
  fi
fi

runtime_environment=("env" "-i" "CI=true" "HOME=${HOME}" "PATH=${PATH}")
# Retain only the authenticated caller event name. The CLI owns its typed
# invocation semantics; missing or unsupported CI context remains automatic.
case "${GITHUB_EVENT_NAME:-}" in
workflow_dispatch | pull_request | pull_request_target | push | schedule | release)
  runtime_environment+=("GITHUB_EVENT_NAME=${GITHUB_EVENT_NAME}")
  ;;
*) ;;
esac
if [[ ${check_command} == "lint" ]]; then
  for variable in DOCKER_API_VERSION DOCKER_CERT_PATH DOCKER_CONFIG DOCKER_CONTEXT DOCKER_HOST DOCKER_TLS_VERIFY; do
    [[ -z ${!variable:-} ]] || runtime_environment+=("${variable}=${!variable}")
  done
fi

set +o errexit
"${runtime_environment[@]}" "${command[@]}"
status=$?
set -o errexit
printf "exit-code=%s\n" "${status}" >>"${GITHUB_OUTPUT}"
if [[ ${governed} == true && ${status} == 0 && -f ${workspace}/${REPORT_ROOT}/governed-${check_command}.json && ! -L ${workspace}/${REPORT_ROOT}/governed-${check_command}.json ]]; then
  printf "governed-report=%s/governed-%s.json\n" "${report_prefix}" "${check_command}" >>"${GITHUB_OUTPUT}"
fi
exit "${status}"
