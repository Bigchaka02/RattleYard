#!/usr/bin/env bash
# For pull requests: writes the index to compare with to <out>. That is the published one or, while none is published,
# the one committed here. A build that publishes never takes the committed one: nothing in it was ever scanned.
#
# usage: previous-index.sh <out>
set -euo pipefail

out=$1
if gh release view registry > /dev/null 2>&1; then
  exec bash .github/registry-file.sh index.json "$out"
fi
echo "::notice::No published index was found, so this compares with the committed registry/index.json."
cp registry/index.json "$out"
