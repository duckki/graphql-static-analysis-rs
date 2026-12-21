# Performance benchmark baseline

This document records the baseline for `MaxResponseSizeEstimator` before the next
engine change. Compare future results using the same benchmark package and machine
conditions; timings from different machines are not directly comparable.

The standalone runner is in [`../benchmarks/`](../benchmarks/). This document is the
canonical guide for running it and recording baselines.

For new comparisons, use the maintained
[capture, comparison, and profiling tools](../benchmarks/README.md#captured-beforeafter-comparisons).
They freeze release artifacts with source/binary hashes before measuring, preserve
the benchmark boundary below, and record alternating process runs. Existing baseline
tables remain historical measurements of their identified binaries; the organizational
refactor and tooling checks do not establish a new performance baseline.

The subsequent [list-shape optimization report](response-size-list-shape-performance.md)
records the comparison against clean organizational revision `87d8e9a`, including
full-axis scaling fits and profiles. It replaces repeated runtime-parent multiplier
lookups with the validated executable field's list shape.

## Benchmark boundary

The benchmark times one reusable `MaxResponseSizeEstimator::estimate` or IBM
`CostEstimator::estimate` call, including the operation-name lookup. Schema and
operation generation, parsing, validation, request-variable construction,
estimator/model construction, and result validation are outside the timed region.

The generated corpus uses 80 overlapping subset interfaces. Each object implements
four consecutive subsets; even inline fragments use `@include` and odd fragments use
`@skip`. The response-size list bound is 10.

The additional `pathological-booleans` stress case uses two disjoint object-type
regions with `K = 1..6` independent Boolean variables per region. It is designed to
distinguish an eager cross-product of unrelated Boolean supports from ExactCase's
factored structural joins. Supplied `true` values are the no-branching control.

The IBM-cost runner also exposes isolated abstract-type-count, possible-type-incidence,
nesting-depth, and response-name-fan-in points. These dimensions are intentionally not
folded into the primary schema/query axes; see `multivariate_campaign.py`.

For each point and configuration, the runner performs two untimed warm-up estimates,
calibrates a power-of-two iteration count to at least 100 ms, records five samples,
and reports every sample plus the median integer nanoseconds per operation. See
[`benchmarks/README.md`](../benchmarks/README.md) for the complete procedure and
reproduction commands.

## Baseline run

- Date: 2026-08-29
- Repository revision: `8ac30c32662c9193201467acb863adee377610cc`
- Repository state: benchmark harness and its `.gitignore` entries were uncommitted;
  no engine source files were modified.
- Rust: `rustc 1.95.0 (59807616e 2026-04-14)`, LLVM 22.1.2
- Cargo: `1.95.0 (f2d3ce0bd 2026-03-21)`
- Host: Apple M3 MacBook Air (8 cores: 4 performance, 4 efficiency), 16 GB memory
- Operating system: macOS 26.6.2 (arm64)
- Build: `cargo build --release --locked` in `benchmarks/`

All points returned the expected result: ExactCase is 21 without variables and 11
with variables; Syntactic is 41 without variables and 21 with variables.

### Schema-size axis

The query has 8 spreads; the schema varies from 1,024 to 10,240 object types.
`p` is the ordinary-least-squares exponent fitted over all ten points.

| Backend | Variables | 1,024 objects | 10,240 objects | `p` |
| --- | --- | ---: | ---: | ---: |
| ExactCase | absent | 99.6 µs | 644.3 µs | 0.801 |
| ExactCase | supplied | 23.3 µs | 178.8 µs | 0.874 |
| Syntactic | absent | 39.0 µs | 287.0 µs | 0.859 |
| Syntactic | supplied | 19.3 µs | 149.7 µs | 1.135 |

### Query-size axis

The schema has 1,024 object types; the query varies from 8 to 80 spreads.

| Backend | Variables | 8 spreads | 80 spreads | `p` |
| --- | --- | ---: | ---: | ---: |
| ExactCase | absent | 101.3 µs | 875.7 µs | 0.925 |
| ExactCase | supplied | 27.8 µs | 177.8 µs | 0.837 |
| Syntactic | absent | 41.9 µs | 375.3 µs | 0.944 |
| Syntactic | supplied | 21.2 µs | 196.7 µs | 0.944 |

## Re-benchmarking after the engine change

Build the updated runner in release mode, execute both axes, and calculate the
exponents. Store transient outputs under `.scratch/` or outside the repository:

```sh
cd benchmarks
cargo build --release --locked
mkdir -p ../.scratch
target/release/graphql-static-analysis-benchmark schema-size > ../.scratch/after-schema.csv
target/release/graphql-static-analysis-benchmark query-size > ../.scratch/after-query.csv
target/release/graphql-static-analysis-benchmark pathological-booleans \
  > ../.scratch/after-pathological-booleans.csv
target/release/graphql-static-analysis-benchmark cost-schema-size \
  > ../.scratch/after-cost-schema.csv
target/release/graphql-static-analysis-benchmark cost-query-size \
  > ../.scratch/after-cost-query.csv
python3 scaling.py ../.scratch/after-schema.csv ../.scratch/after-query.csv \
  ../.scratch/after-cost-schema.csv ../.scratch/after-cost-query.csv
```

For a quick correctness and smoke-performance check, run:

```sh
target/release/graphql-static-analysis-benchmark endpoints
```

Use mains power, avoid sustained concurrent CPU work, and retain the CSV files with
the updated revision and toolchain details. Keep the corpus, response-size assertions,
timed boundary, Rust toolchain, release flags, and hardware fixed. Run baseline and
candidate in alternating order to avoid a systematic thermal or scheduling advantage.
For a decision based on small differences, run each axis in three fresh processes and
use a pointwise median before comparing against this single-process baseline.

## Reusable IBM-cost development campaign after the current optimization

The reusable `CostEstimator` boundary was measured on 2026-08-29 at revision
`c3f92a8c25bf3a0f1356595b74f7c92306cc9b30`. The harness changes were uncommitted;
the engine source was clean. A randomized campaign retained five timed samples from
each of three fresh process replicates per point. Three replicates are a development
check, not the ten-replicate publication target.

| Axis | Backend | Small endpoint | Large endpoint | Empirical `p` | Hierarchical-bootstrap 95% CI | log-log `R²` |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Query size, 8→80 spreads | ExactCase | 29.4 µs | 260.5 µs | 0.950 | [0.831, 1.018] | 1.000 |
| Query size, 8→80 spreads | Syntactic | 28.5 µs | 257.9 µs | 0.968 | [0.852, 1.061] | 0.999 |
| Schema size, 1,024→10,240 objects | ExactCase | 28.3 µs | 239.8 µs | 0.942 | [0.930, 1.115] | 0.999 |
| Schema size, 1,024→10,240 objects | Syntactic | 27.2 µs | 232.8 µs | 0.927 | [0.904, 1.019] | 1.000 |

These exponents are empirical summaries of this topology, not worst-case complexity
bounds. The wide and long campaign files include run order, process replicate, sample
index, iteration count, timestamp, toolchain, platform, Git revision, and dirty state.
The checked-in driver regenerates them with:

```sh
python3 benchmarks/campaign.py --replicates 10 --output-dir OUTPUT_DIRECTORY
```

Archive the Git revision and status, `rustc -Vv`, `cargo -V`, CPU and operating-system
details, CSV files, and profiler artifacts. Report same-host ratios and scaling
exponents rather than absolute timings across machines. Update this document only
with a fully identified run.

## Ten-replicate publication-candidate campaign

The primary campaign was rerun from clean harness revision
`6dbb41c0bec719f8a896777fbd13bd081af0387b` on 2026-08-29. It retains five samples for
each of ten randomized fresh-process replicates per point. The corrected secondary,
generated-corpus, and allocation adapters are committed in this repository at
`ceb34382d0f9bbddf55ad274933b90b59b1d3bd6`; the primary timings retain the earlier
clean-revision provenance above.

| Axis | Backend | Small endpoint | Large endpoint | Empirical `p` | Hierarchical-bootstrap 95% CI | `R²` |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| Query size, 8→80 spreads | ExactCase | 29.0 µs | 257.5 µs | 0.954 | [0.944, 0.960] | 1.000 |
| Query size, 8→80 spreads | Syntactic | 28.4 µs | 254.1 µs | 0.959 | [0.950, 0.968] | 1.000 |
| Schema size, 1,024→10,240 objects | ExactCase | 29.2 µs | 242.3 µs | 0.934 | [0.924, 0.939] | 0.999 |
| Schema size, 1,024→10,240 objects | Syntactic | 28.5 µs | 230.5 µs | 0.910 | [0.901, 0.923] | 1.000 |

The corrected ten-replicate secondary campaign distinguishes abstract partitioning
from unused schema declarations. With the queried memberships fixed, increasing unused
abstract definitions from 8 to 80 is flat (`p = -0.007`, CI `[-0.016, 0.012]`
ExactCase; `p = -0.001`, CI `[-0.017, 0.010]` Syntactic). Redistributing the same
objects over 8→80 partitions reduces possible objects per queried spread and therefore
reduces runtime (`p = -0.782` and `-0.775`). Incidence-density exponents are 0.391 and
0.419; nesting-depth exponents are 0.721 and 0.718; response-fan-in exponents are 0.175
and 0.190.

The separate counting-allocator binary reports 696,432 retained counted bytes for
`CostModel` plus `CostEstimator` at 1,024 objects and 17,896,560 at 10,240 objects on
this topology. Per-estimate allocations are transient (`net_bytes = 0` at return).
Schema/query parsing, allocator metadata, and stack memory are excluded.

The complete primary and secondary CSVs, generated-corpus JSONL, allocation CSV, and
SHA-256 manifest are archived by the companion `graphql-lean` study artifact at
commit `fd4e0ab9b99665ad29a1a95042b7a97a6e498f45` under
`Benchmarks/StaticCostStudy/results/publication-candidate-20260829/`. That squashed
commit is the snapshot selected for tagging and persistent archival.

## Supplied-variable CaseForest comparison (2026-09-13)

This is the historical forest-port measurement, before the later symbolic
parent-transfer alignment fix. See the
[subsequent alignment and profiling report](exact-case-alignment-and-profiling.md)
for measurements of the corrected build. Do not treat this section's after binary as
the final aligned engine.

This comparison ports Lean's `ExactCases.CaseForest` from model revision
`4102b52fef79782145ffef7401c393319edc4f16`. Supplied-variable requests now resolve
all active branches together for each compatibility region, preserve field occurrence
order, and join completed region summaries in the model's right-associated order.
Variable-independent ExactCase and Syntactic retain their existing algorithms.

### Reproduction and measurement conditions

- Before: repository revision `ca85a645cf4e08c91f76a7bddd83d65990c0bef4`, with engine
  source clean. The only build prerequisite was correcting the benchmark lockfile's
  local package entry from stale `0.2.0` to the already-released `0.2.1`.
- After: the same revision plus the uncommitted CaseForest port and regression tests.
  The archived engine patch has SHA-256
  `8437a6046461036fb0c32da5f9afc43055810da629bb35943cee67d8f5a903eb`.
- Rust `1.95.0 (59807616e 2026-04-14)`, Cargo `1.95.0 (f2d3ce0bd 2026-03-21)`,
  LLVM 22.1.2; Apple M3 MacBook Air, 8 cores (4 performance, 4 efficiency), 16 GB;
  macOS 26.6.2 (25G83), on mains power.
- Both binaries were built using `cargo build --release --locked --offline` from
  `benchmarks/`, with identical dependencies and benchmark source. Compilation,
  tests, coverage, and fuzzing finished before the recorded timing campaign.
- Each axis ran in three fresh processes per variant, serially in alternating
  before/after order. The existing two warm-ups, at-least-100-ms calibration, five
  samples, generated inputs, four mode/variable configurations, response assertions,
  and reusable-estimator timing boundary were preserved.
- Each reported point is the median of the three process medians. Scaling exponents
  are OLS fits of log(time) against log(size) across all ten points on each primary
  axis. The preliminary smoke timings are excluded.

Raw per-process CSVs, the two binaries, original source archive, engine patch,
SHA-256 manifest, toolchain/host details, and process timestamps are retained locally
under `.scratch/exact-case-forest/`. The saved `compare.py` runs the binaries directly;
`summarize.py` produces pointwise medians in `comparison.csv` and fitted exponents in
`summary.txt`. These transient artifacts remain outside Git.

### Primary response-size results

All times below are microseconds per estimate. Arrows show before → after.

| Axis | Backend | Variables | Small endpoint (µs) | Large endpoint (µs) | Scaling `p` |
| --- | --- | --- | ---: | ---: | ---: |
| Schema, 1,024→10,240 types | ExactCase | absent | 68.99 → 67.52 | 720.93 → 377.20 | 1.028 → 0.762 |
| Schema, 1,024→10,240 types | ExactCase | supplied | 18.42 → 17.86 | 118.20 → 110.99 | 0.815 → 0.796 |
| Schema, 1,024→10,240 types | Syntactic | absent | 38.14 → 37.47 | 256.78 → 253.45 | 0.842 → 0.840 |
| Schema, 1,024→10,240 types | Syntactic | supplied | 19.07 → 18.84 | 129.91 → 129.24 | 0.845 → 0.844 |
| Query, 8→80 spreads | ExactCase | absent | 69.49 → 67.42 | 679.05 → 663.74 | 0.996 → 0.998 |
| Query, 8→80 spreads | ExactCase | supplied | 18.63 → 17.81 | 161.75 → 161.34 | 0.939 → 0.957 |
| Query, 8→80 spreads | Syntactic | absent | 38.02 → 37.73 | 359.82 → 357.60 | 0.976 → 0.977 |
| Query, 8→80 spreads | Syntactic | supplied | 19.14 → 18.86 | 176.74 → 175.50 | 0.961 → 0.966 |

For supplied-variable ExactCase, schema-size timings fall by 3.0% at 1,024 types
and 6.1% at 10,240 types; the median time reduction across all ten schema points
is 7.1%. Query-size timings fall by 4.4% at 8 spreads and 0.3% at 80 spreads;
the median reduction across that axis is 1.2%. The large-query change is too
small to call an improvement given the shifts in the unchanged controls.

The symbolic schema-size path also becomes substantially faster in these binaries,
although its traversal source is unchanged. This experiment does not isolate the
cause of that effect, so it should not be attributed to the supplied-variable
scheduler. Syntactic control medians shift by roughly 1–2% on the schema axis
and less than 1% on the query axis. These are whole-binary measurements on this
host and corpus, not isolated scheduler timings or worst-case complexity bounds.

### Boolean stress and IBM cost

The Boolean stress corpus retains two disjoint regions with `K = 1..6` independent
variables per region. All four configurations returned `K + 1` as expected.

| Backend | Variables | `K = 1` (µs), before → after | `K = 6` (µs), before → after |
| --- | --- | ---: | ---: |
| ExactCase | absent | 5.51 → 5.41 | 139.13 → 137.09 |
| ExactCase | supplied | 4.10 → 4.05 | 12.43 → 12.58 |
| Syntactic | absent | 4.21 → 4.06 | 13.00 → 13.13 |
| Syntactic | supplied | 4.06 → 3.99 | 12.91 → 12.99 |

Supplied-variable ExactCase is 1.2% slower at `K = 6` and 1.1% faster at `K = 1`;
its median change across the six points is 1.0% slower. This is broadly neutral
at the observed control variation, rather than a Boolean-stress speedup.

The supplementary IBM-cost endpoints use supplied variables and the same reusable
estimator boundary. Every type/field-cost assertion passed.

| Types | Spreads | Backend | Before (µs) | After (µs) | Time reduction |
| ---: | ---: | --- | ---: | ---: | ---: |
| 1024 | 8 | ExactCase | 25.95 | 24.40 | 6.0% |
| 1024 | 8 | Syntactic | 29.11 | 28.10 | 3.5% |
| 10240 | 8 | ExactCase | 191.20 | 181.15 | 5.3% |
| 10240 | 8 | Syntactic | 231.99 | 230.15 | 0.8% |
| 1024 | 80 | ExactCase | 211.72 | 209.80 | 0.9% |
| 1024 | 80 | Syntactic | 262.41 | 254.67 | 3.0% |

The port gives a modest supplied-variable improvement for this schema-size workload;
it does not establish a general speedup for large queries or independent Boolean
supports. All 24 timed processes completed, covering 660 measured configurations
with the original result assertions. The differential model check, both Rust
toolchains, fuzz campaigns, mutation sentinel, and engine coverage gate also
passed; see [the alignment record](fuzzing.md#current-alignment-status).

## Lean cost-model alignment comparison (`a65be53`)

The runtime-type-indexed IBM cost summaries in `a65be53` materially increase
transient request-time allocations relative to its parent. Timing runs observed
substantial slowdowns, but the user confirmed that the computer was busy: latency
ratios and scaling fits below are provisional observations, and a quiet-host rerun
is needed for a reliable timing regression decision. This comparison fixes the
benchmark lockfile without changing dependency versions, generated inputs,
assertions, sampling, or the reusable-estimator timing boundary.

### Reproduction and provenance

- Before: `107bd8bc17eded3a24f58b7a9a62a4404b27942d`.
- After: `a65be533f56adf1d983a0093b644c1c28c1187f2`.
- Both source trees had clean engine source. Their only uncommitted change when
  captured was the identical `benchmarks/Cargo.lock` correction of the local
  `graphql-static-analysis` package from `0.2.1` to its existing version `0.2.2`.
- Rust `1.97.1 (8bab26f4f 2026-07-14)`, Cargo
  `1.97.1 (c980f4866 2026-06-30)`, LLVM 22.1.6; aarch64 Apple M1 Pro, 10 CPU
  cores, 16 GiB memory; macOS 27.2.1 (26B131), on mains power.
- Release artifacts were captured on 2026-12-21 UTC using
  `cargo build --release --locked --offline`. Builds and allocation measurements
  finished before the timing campaign. Parsing, validation, variable creation,
  model/estimator construction, and result assertions remained outside timing.
- Each completed axis ran in three fresh processes per variant, serially alternating before
  and after. Each reported point is the median of the three process medians, with
  the original two warm-ups, calibration to at least 100 ms, and five samples.
- This host had background activity and substantial process-to-process variation.
  Preserve the process ranges in `comparison.csv`; small changes do not establish
  a regression or improvement. Fitted exponents describe this corpus and run,
  rather than worst-case complexity.

Frozen binaries and source snapshots, SHA-256 manifests, allocation CSVs, host/power
details, and timing outputs are retained locally under
`.scratch/lean-alignment-performance/`. Binary SHA-256 hashes:

- Before: `93f14476c4acc8521e9685811a33b30cc32bc31240d185e001a513b8326df395`.
- After: `14b468e657767978923bb2a8a13eee1b3122cae692153396e86315bcee2c095e`.

After capturing each checkout with `artifacts.py`, reproduce the comparison with:

```sh
python3 benchmarks/compare.py \
  --before .scratch/lean-alignment-performance/before \
  --after .scratch/lean-alignment-performance/after \
  --output-dir .scratch/lean-alignment-performance/comparison \
  --axes cost-schema-size cost-query-size schema-size query-size pathological-booleans
```

### IBM cost timing observations and allocation increase

Times below are microseconds per estimate; arrows show before → after. Both
Boolean request variables are supplied as `true`. All observed type/field costs
remain ExactCase `2/2` and Syntactic `2/3`.

| Axis | Backend | Small endpoint (µs) | Large endpoint (µs) | Large ratio | Scaling `p` |
| --- | --- | ---: | ---: | ---: | ---: |
| Schema, 1,024→10,240 objects | ExactCase | 34.22 → 60.05 | 286.40 → 743.74 | 2.60× | 0.924 → 1.142 |
| Schema, 1,024→10,240 objects | Syntactic | 37.85 → 81.44 | 343.13 → 847.80 | 2.47× | 0.981 → 1.070 |
| Query, 8→80 spreads | ExactCase | 33.72 → 55.47 | 293.77 → 1,055.51 | 3.59× | 0.918 → 1.324 |
| Query, 8→80 spreads | Syntactic | 38.99 → 73.12 | 376.29 → 1,348.57 | 3.58× | 0.958 → 1.265 |

The query-size endpoint's process ranges do not overlap in this campaign:
ExactCase before-process medians span 262–533 µs and after medians span
973–1,210 µs; Syntactic spans 335–628 µs before and 1,300–1,365 µs after.
That is evidence of a possible slowdown, supported by increased allocations below,
but concurrent host activity prevents treating these ratios as stable estimates.

The separate release counting-allocator binary provides deterministic supporting
evidence. These are cumulative bytes allocated during one estimate, including
temporary allocations, rather than peak or retained memory:

| Objects | Spreads | Backend | Allocated bytes, before → after | Allocation calls, before → after |
| ---: | ---: | --- | ---: | ---: |
| 1,024 | 8 | ExactCase | 45,044 → 100,524 | 216 → 258 |
| 1,024 | 8 | Syntactic | 46,748 → 136,672 | 199 → 244 |
| 10,240 | 8 | ExactCase | 264,532 → 894,812 | 228 → 288 |
| 10,240 | 8 | Syntactic | 282,820 → 1,165,296 | 211 → 269 |
| 1,024 | 80 | ExactCase | 314,292 → 3,273,184 | 1,842 → 2,294 |
| 1,024 | 80 | Syntactic | 342,308 → 3,807,296 | 1,762 → 2,304 |

All 40 allocation points retain zero net bytes after `estimate` returns; the
`CostModel` and `CostEstimator` construction allocation rows are unchanged.
The new cost implementation constructs a per-runtime-type `HashMap` for each field
summary, clones/merges maps during `combine` and `join`, and evaluates child costs
for each possible output runtime type. The increased work and allocation traffic
are consistent with the observed slowdown. This comparison does not isolate
the timing contribution of each operation. It leaves the corrected cost semantics
and engine implementation unchanged.

### Response-size primary campaign

The main campaign completed all 30 processes and 864 measured configurations.
All response-size assertions remained ExactCase `21`/`11` and Syntactic `41`/`21`
for absent/supplied variables. The Boolean stress cases all returned `K + 1`.

These are the primary campaign's observed process medians, in microseconds, rather
than established performance changes. The response-size engine source did not
change between these commits, and this run contains large, inconsistent timing
shifts across configurations. In particular, the large-schema symbolic ExactCase
candidate spans 413–2,165 µs between processes versus 357–412 µs before. This
motivates the separate endpoint recheck below; the initial 84% median increase
alone is insufficient to attribute a response-size regression to the commit.

| Axis | Backend | Variables | Small endpoint (µs) | Large endpoint (µs) | Scaling `p` |
| --- | --- | --- | ---: | ---: | ---: |
| Schema, 1,024→10,240 objects | ExactCase | absent | 68.41 → 72.16 | 360.59 → 664.04 | 0.731 → 0.818 |
| Schema, 1,024→10,240 objects | ExactCase | supplied | 18.56 → 20.01 | 107.43 → 119.45 | 0.751 → 0.723 |
| Schema, 1,024→10,240 objects | Syntactic | absent | 35.19 → 41.20 | 238.41 → 215.62 | 0.797 → 0.668 |
| Schema, 1,024→10,240 objects | Syntactic | supplied | 18.59 → 18.72 | 116.32 → 106.05 | 0.776 → 0.752 |
| Query, 8→80 spreads | ExactCase | absent | 139.81 → 82.99 | 1,106.49 → 1,603.92 | 1.010 → 1.133 |
| Query, 8→80 spreads | ExactCase | supplied | 30.97 → 28.29 | 268.71 → 267.68 | 0.927 → 0.949 |
| Query, 8→80 spreads | Syntactic | absent | 47.26 → 51.12 | 516.59 → 680.16 | 0.970 → 1.121 |
| Query, 8→80 spreads | Syntactic | supplied | 33.52 → 23.05 | 240.58 → 506.33 | 0.906 → 1.088 |

The Boolean stress endpoint measurements have the same host-variation limitation:

| Backend | Variables | `K = 1` (µs), before → after | `K = 6` (µs), before → after |
| --- | --- | ---: | ---: |
| ExactCase | absent | 15.50 → 10.57 | 362.98 → 398.67 |
| ExactCase | supplied | 13.76 → 16.19 | 42.79 → 43.95 |
| Syntactic | absent | 15.73 → 8.58 | 28.09 → 45.92 |
| Syntactic | supplied | 12.66 → 9.76 | 37.27 → 42.92 |

### Focused response-size endpoint recheck

A further three alternating fresh-process pairs used the same frozen binaries and
the unchanged `endpoints` command. All 72 configurations passed their result
assertions. Outputs are under
`.scratch/lean-alignment-performance/response-endpoints-check/`; reproduce with
the comparison command above, a new output directory, and `--axes endpoints`.

| Objects | Spreads | Backend | Variables | Before → after (µs) | After/before |
| ---: | ---: | --- | --- | ---: | ---: |
| 1,024 | 8 | ExactCase | absent | 199.34 → 129.43 | 0.649× |
| 1,024 | 8 | ExactCase | supplied | 35.85 → 32.41 | 0.904× |
| 1,024 | 8 | Syntactic | absent | 63.02 → 68.11 | 1.081× |
| 1,024 | 8 | Syntactic | supplied | 38.63 → 39.96 | 1.034× |
| 10,240 | 8 | ExactCase | absent | 1,248.56 → 668.91 | 0.536× |
| 10,240 | 8 | ExactCase | supplied | 205.35 → 225.75 | 1.099× |
| 10,240 | 8 | Syntactic | absent | 408.08 → 504.93 | 1.237× |
| 10,240 | 8 | Syntactic | supplied | 245.56 → 259.31 | 1.056× |
| 1,024 | 80 | ExactCase | absent | 1,507.85 → 1,438.91 | 0.954× |
| 1,024 | 80 | ExactCase | supplied | 418.54 → 303.85 | 0.726× |
| 1,024 | 80 | Syntactic | absent | 571.12 → 566.14 | 0.991× |
| 1,024 | 80 | Syntactic | supplied | 400.17 → 259.88 | 0.649× |

The initially flagged large-schema ExactCase slowdown did not repeat: its ratio
changed from 1.84× to 0.54×. All twelve endpoint process ranges overlap between
variants. These results support neither a repeatable response-size regression nor
a speedup. Response-size and Boolean-stress timing conclusions remain inconclusive
on this busy host; the tables and scaling fits are retained as observations.

### Stopped follow-up and quiet-host rerun

An additional `cost-endpoints` comparison was interrupted after the user confirmed
that the computer was busy. Its partial files remain under
`.scratch/lean-alignment-performance/cost-endpoints-check/` and are excluded from
all tables and conclusions above. No timing processes were left running.

The two frozen release snapshots remain available for a quiet-host rerun; no rebuild
is needed. Use the five-axis comparison command above with a new output directory,
such as `.scratch/lean-alignment-performance/quiet-comparison`. Keep the same
toolchain/host, mains power, three alternating process pairs, inputs, and sampling.
The lockfile fix and increased allocation counts are established; the timing
regression decision remains pending that rerun.
