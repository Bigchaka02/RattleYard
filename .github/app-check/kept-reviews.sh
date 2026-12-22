#!/usr/bin/env bash
# Fetches the source reviews the newest earlier New app check of a pull request
# kept, so that Claude is not paid to read the same release twice. Without any,
# or when GitHub does not answer, the folder stays empty and Claude reads again.
#
# A pull request can change its own `pull_request` workflows and upload an
# artifact with any name. Only runs of review.yml that used main's workflow
# are trusted: all for `pull_request_target`, and those by hand on main.
#
# usage: kept-reviews.sh <pull request number | by-hand> <out-dir>
set -euo pipefail

name=source-reviews-$1
out=$2
repo=repos/$GITHUB_REPOSITORY
mkdir -p "$out"

if ! artifacts=$(gh api "$repo/actions/artifacts?name=$name&per_page=100"); then
  echo "::warning::Could not list earlier source reviews."
  exit 0
fi
while read -r artifact run; do
  origin=$(gh api "$repo/actions/runs/$run" | jq -r '"\(.event) \(.path | split("@")[0]) \(.head_branch)"') || continue
  case "$origin" in
    "pull_request_target .github/workflows/review.yml "* | "workflow_dispatch .github/workflows/review.yml main") ;;
    *) continue ;;
  esac
  zip=$(mktemp)
  if gh api "$repo/actions/artifacts/$artifact/zip" >"$zip" && unzip -qo "$zip" -d "$out"; then
    echo "Reusing the source reviews of run $run."
    exit 0
  fi
done < <(jq -r '.artifacts | map(select(.expired | not)) | sort_by(.created_at) | reverse | .[] | "\(.id) \(.workflow_run.id)"' <<<"$artifacts")
echo "No earlier source reviews."
