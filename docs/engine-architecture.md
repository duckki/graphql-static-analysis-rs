# Engine organization

The engine keeps public configuration separate from runtime-type indexing, request
values, field-group helpers, and the two ExactCase evaluation schedules. These are
internal modules; the crate's public API is unchanged.

```text
src/engine/
├── mod.rs                  public API and backend dispatch
├── field_group.rs          common child outputs, selections, and Boolean context
├── possible_types.rs       indexed sets, regions, partitions, and schema indexes
├── variables.rs            immutable supplied values and operation defaults
├── condition_tree.rs       selection extraction and condition canonicalization
├── scope_cache.rs          reuse of selection-set summaries within one analysis
├── syntactic.rs            Syntactic traversal
├── tests.rs                existing engine behavior and API regressions
└── exact_cases/
    ├── mod.rs              entry point and completed-operation compaction
    ├── cursor.rs           incremental symbolic traversal
    ├── forest.rs           batched supplied-variable traversal
    ├── decision.rs         correlated Boolean decisions and structural joins
    └── context.rs          persistent symbolic case assignments
```

## Correspondence with Lean

The reference is merged Lean revision `8d7bb534fb66e9e56cce7d3ee0c84353b3c4a52a`, in
`GraphQL/Theories/TreeSummary/Core.lean` and `ExactCases.lean`.

| Rust module | Lean definitions / responsibility |
| --- | --- |
| [`exact_cases/mod.rs`](../src/engine/exact_cases/mod.rs) | `summarizeOperation`, `summarizeOperationWithVariables`, and completed-boundary `compact`/`collapse` |
| [`exact_cases/cursor.rs`](../src/engine/exact_cases/cursor.rs) | `CaseCursor`, its Boolean environment, and `summarizeDecisionWithPruning` |
| [`exact_cases/forest.rs`](../src/engine/exact_cases/forest.rs) | `CaseForest`, complete frontier resolution, and direct field/region folds |
| [`exact_cases/decision.rs`](../src/engine/exact_cases/decision.rs) | `Internal.BooleanDecision.map`, `restrict`, `zipWith`, `compact`, and `collapse` |
| [`exact_cases/context.rs`](../src/engine/exact_cases/context.rs) | Persistent assignments used by `Internal.extendBooleanCondition` |
| [`possible_types.rs`](../src/engine/possible_types.rs) | `possibleTypeRegions`, included-before-excluded refinement, and indexed schema runtime types |
| [`field_group.rs`](../src/engine/field_group.rs) | `childParentTypes`, `mergedSelectionSet`, `childInheritedBooleanCondition`, and canonical context extension |
| [`variables.rs`](../src/engine/variables.rs) | Immutable request values after operation defaults, used independently of speculative symbolic assignments |

The cursor maps parent field transfers over each structural child alternative before
the operation entry point compacts decisions. The forest joins completed child
summaries before applying the parent transfer. Sharing helpers must preserve that
difference and the right-associated order of alternative joins.

`CollectedFieldGroup` shares child-selection detection, merged selection slices,
ordered child-output discovery, and inherited Boolean normalization across the
evaluators. Output discovery retains the existing loop over every runtime parent and
field occurrence, followed by ordered deduplication. It is a mechanical extraction;
representative-only lookup and caching belong to a separate performance change.

The IBM cost algebra in `src/analyses/cost/estimator.rs` follows the current
`StaticCost.Summary`: each summary is indexed by inherited direct-child sizing
metadata and parent runtime type. Context-independent costs are cached per type;
list-sensitive summaries retain a sizing function. Both `combine` and `join` act
pointwise. A field transfer combines each possible returned object's weight with
that object's child entry, then takes componentwise maxima and applies the list
cardinality. A group contributes zero outside its possible parent types.

Lean's `Algebra.object` hook closes concrete response objects during soundness
replay; the executable traversals never call it, so it does not add a Rust traversal
callback. Rust continues to require already-coerced request variables. The Lean
oracle materializes operation defaults before calling the generic supplied-variable
entry points, whose inputs are now already coerced as well.

## Reuse of scope summaries

A child scope is the selection-set boundary below one field group: a parent type, an
inherited Boolean condition and the group's merged child selections. The traversals
reach the same child scope more than once. ExactCase summarizes a field's children
again in every type region that keeps the field, and both modes expand a named
fragment again at every spread. Each visit used to repeat the whole subtree. The work
grew with the square of the operation size for a fragment spread under many aliases,
and exponentially with depth for nested type splits.

[`scope_cache.rs`](../src/engine/scope_cache.rs) removes the repeats within one
`analyze` call. The three `summarize_children` functions ask it before they recurse.
Its key holds each input of the scope function: the parent type, the inherited
condition and the child selections in order. A field or an inline fragment is
identified by its node address in the borrowed document, and a fragment spread by its
fragment name and directives. In the symbolic cursor the inherited condition holds
every Boolean value the case has assigned, so the key needs no other record of the
case.

The first visit to a scope records only the key. The second visit stores the summary,
and later visits clone it. An operation that never repeats a scope therefore pays for
keys and for no clones, and a scope that repeats is summarized twice. The stored value
is the term the traversal would build again, so the order of `field`, `combine` and
`join` in a result does not change. `Algebra::field` runs fewer times.

Without supplied variables, the cursor splits into two cases at each Boolean
variable. The scopes first reached inside a case are forgotten when the case returns.
The other case cannot use them, and keeping them would hold the keys of every case
until the analysis ends. A later scope that assigns the same values again summarizes
them again.

Two shapes are not covered. Selection sets that share a fragment but differ in a
sibling selection have different keys, because fields merge by response name across
the whole set. Without supplied variables, ExactCase maps each parent field transfer
over every structural child alternative, as the Lean cursor does, so nested type
splits still cost exponential work in depth there.

## Checks and measurement tools

Run the ordinary Rust test/Clippy/format checks, then both the standard differential
profile and the order-sensitive schedule audit from the [fuzzing guide](fuzzing.md).
The four observation names, `TS2S` scheduling observation, structural decoder, and
deterministic matrix sizes remain stable. The cost observation includes four metadata
profiles, and the fuzzing guide records the current oracle pin and retained seeds.
The coverage script discovers implementation modules recursively so the split remains
inside its gate.

The [benchmark tools](../benchmarks/README.md#captured-beforeafter-comparisons) provide
release snapshot capture, alternating comparisons, and macOS estimate-stack sampling.
They record source and binary hashes and keep artifacts under ignored `.scratch/`
directories or outside the repository. Existing randomized IBM-cost campaigns and
scaling tools remain available for their separately defined study workloads.

The organizational change passes the 75 existing Rust tests on Rust 1.95 and 1.90,
both packages' Clippy checks, documentation/format checks, both Lean comparisons,
and the recursive coverage gate. Six measurement-tool tests pass. End-to-end tooling
checks captured a release snapshot, ran six alternating endpoint processes with
72 result checks, and parsed native samples from supplied and symbolic workloads.
The comparison smoke test deliberately used the same binary on both sides; it is
workflow validation, not a new performance result. Local validation artifacts are
under `.scratch/organization/`.
