#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 || $# -gt 2 ]]; then
  echo "usage: $0 LEAN_PROJECT [OUTPUT]" >&2
  exit 2
fi

lean_project="$(cd "$1" && pwd)"
repo_root="$(cd "$(dirname "$0")/../.." && pwd)"
source_file="$repo_root/fuzz/lean/TreeSummaryOracle.lean"
output="${2:-$repo_root/fuzz/target/tree-summary-lean-oracle}"
if [[ "$output" != /* ]]; then
  output="$(pwd)/$output"
fi
output_dir="$(dirname "$output")"
c_file="$output_dir/TreeSummaryOracle.c"
object_file="$output_dir/TreeSummaryOracle.o"
response_file="$output_dir/tree-summary-oracle.rsp"
benchmark_response="$lean_project/.lake/build/bin/exact-cases-bench.rsp"
# Native dependencies beyond the ExactCases benchmark's import closure.
extra_modules=(
  GraphQL.Theories.TreeSummary.Syntactic
  GraphQL.Theories.ConditionTree.FieldCollection
  GraphQL.Theories.TreeSummary.ExactCasesOptimality
  GraphQL.Theories.TreeSummary.StaticCost
  GraphQL.Theories.QueryInclusion
  GraphQL.Theories.ResponsePath
  GraphQL.Theories.ResponseMeasure
  GraphQL.Theories.ExecutionReadiness
  GraphQL.Algorithms.Common
)
extra_targets=()
for module in "${extra_modules[@]}"; do
  extra_targets+=("$module:c.o")
done

mkdir -p "$output_dir"

if [[ -z "${CPLUS_INCLUDE_PATH:-}" ]] && command -v xcrun >/dev/null 2>&1; then
  sdk_root="$(xcrun --sdk macosx --show-sdk-path)"
  export CPLUS_INCLUDE_PATH="$sdk_root/usr/include/c++/v1"
fi

(
  cd "$lean_project"
  lean_prefix="$(lake env lean --print-prefix)"
  lake build GraphQL exact-cases-bench "${extra_targets[@]}"
  lake env lean --stdin -c "$c_file" < "$source_file"
  "$lean_prefix/bin/leanc" -I "$lean_prefix/include" -c "$c_file" -o "$object_file"
)

if [[ ! -f "$benchmark_response" ]]; then
  echo "missing Lake linker response: $benchmark_response" >&2
  exit 1
fi
sed '/Benchmarks\/ExactCases\.c\.o\.export/d' "$benchmark_response" > "$response_file"
for module in "${extra_modules[@]}"; do
  native_object="$lean_project/.lake/build/ir/${module//.//}.c.o.export"
  if [[ ! -f "$native_object" ]]; then
    echo "missing $module native object: $native_object" >&2
    exit 1
  fi
  if ! grep -Fqx "\"$native_object\"" "$response_file"; then
    printf '"%s"\n' "$native_object" >> "$response_file"
  fi
done

(
  cd "$lean_project"
  lean_prefix="$(lake env lean --print-prefix)"
  "$lean_prefix/bin/leanc" -o "$output" "$object_file" "@$response_file"
)

git -C "$lean_project" rev-parse HEAD > "$output.model-commit"
echo "built $output from Lean commit $(cat "$output.model-commit")"
