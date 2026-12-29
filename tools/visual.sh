#!/usr/bin/env bash
set -euo pipefail

cd "$(dirname "$0")/.."
repository=${GITHUB_REPOSITORY:?}
platforms="macos linux windows"
work=visual
mkdir -p "$work/differences"

baseline=$(gh api "repos/$repository/actions/workflows/ci.yml/runs?branch=main&event=push&status=success&per_page=1" \
  --jq '.workflow_runs[0] | "\(.id) \(.head_sha)"')
read -r run commit <<< "$baseline"
echo "Baseline: run $run of $commit"

git fetch --quiet --depth 1 origin "$commit"
git diff --name-only --diff-filter=d "$commit" HEAD -- screenshots > "$work/expected.txt"

report_only=()
if [ "${GITHUB_REF:-}" = refs/heads/main ]; then
  report_only=(--report-only)
fi

failed=0
for platform in $platforms; do
  before="$work/before/$platform"
  after="$work/after/$platform"
  gh run download "$GITHUB_RUN_ID" --repo "$repository" --name "gallery-$platform" --dir "$after"
  if ! gh run download "$run" --repo "$repository" --name "gallery-$platform" --dir "$before"; then
    echo "::warning::main's run $run has no gallery-$platform artifact: nothing to compare with"
    continue
  fi
  uv run --quiet --no-project --with pillow==12.0.0 python -I tools/visual.py \
    "$before/screenshots" "$after/screenshots" --platform "$platform" --expected "$work/expected.txt" \
    --out "$work/differences/$platform" ${report_only[@]+"${report_only[@]}"} || failed=1
done
exit "$failed"
