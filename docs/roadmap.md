# Roadmap

Open work, grouped by what it needs to run. Measurements go in
[`benchmarks.md`](benchmarks.md) when they are done; remove the item here.

## Needs a GPU (A100 or H100, for example in Colab)

- [ ] **Make `onnx-cuda` actually use the GPU.** The feature builds ONNX
  Runtime with CUDA support, but the stages never register the CUDA
  execution provider, so they still run on the CPU. Register it when the
  sessions are built (`SessionPool::load` in
  `crates/guardrail-classifiers/src/onnx.rs`), log which provider is in use,
  and decide whether a missing GPU is a startup error or a CPU fallback.
- [ ] **Verify on a GPU.** Build with `--features guardrail-cli/onnx-cuda`,
  run `onnx_real_models` and confirm the CUDA provider is used.
- [ ] **GPU benchmarks.** `onnx_concurrency` on the GPU for both models:
  single-request latency (64 B, 1 KB, a full 512-token window), throughput by
  pool size, and GPU memory per session. Fill in "With ONNX classifiers
  (CUDA): not measured" in [`benchmarks.md`](benchmarks.md#throughput-model).
- [ ] **Batching windows.** On a GPU, scoring all windows of a long input in
  one batched inference should be far cheaper than one inference per
  window. Prototype it and measure against the 16-window case.

## Planned changes (any machine)

- [ ] Size the automatic ONNX pools by physical cores on SMT machines. The
  automatic size divides the hardware threads between the enabled stages,
  so on 8 cores × 2 threads both stages get 4 × 2 (16 threads), which lost
  throughput at full load (6.9 → 6.1 requests/s) where 2 × 2 per stage held
  6.6–6.7 with half the memory (see
  [benchmarks](benchmarks.md#through-the-proxy-both-stages)). Needs a
  reliable physical core count, and a check on a machine whose SMT pairs
  are real.
- [ ] Weight each ONNX stage's queue by window count. `max_queued_requests`
  counts requests, so a few 16-window requests still hold back everyone
  behind them (see
  [long input](threat-model.md#long-input-to-the-onnx-stages)). With
  permits weighted by window count, one 16-window request would take as
  much of the pool as 16 short ones.
- [ ] Read `auth.keys` from a file or an environment variable
  (`auth.keys_file`, `GUARDRAIL_AUTH_KEYS`), so keys can come from a
  secret store instead of the configuration file.
- [ ] A limit on request body bytes in flight, as a finer bound than
  `server.max_concurrent_requests` (which counts requests, whatever their
  size).
- [ ] Redact card numbers, SSNs and IP addresses written in non-ASCII
  digits again (`١٢٣-٤٥-٦٧٨٩`, full-width digits), without Unicode `\b`.
  0.4.0 made those patterns ASCII-only, because a Unicode word boundary
  makes the regex crate scan non-ASCII text about 100 times slower (see
  [non-ASCII text](threat-model.md#non-ascii-text-in-the-regex-stages)).
  One way: map other scripts' decimal digits to ASCII before matching,
  keeping a map back to the original byte offsets (the digits are 2–4
  bytes in UTF-8), or add patterns with explicit digit classes and check
  the boundaries in code. Must keep the lazy-DFA test passing.
- [ ] Edition 2024 and `resolver = "3"` (the env-override tests no longer
  call `set_var`, so the migration has nothing left to break), and update
  `.rustfmt.toml`'s `edition`.
- [ ] `[workspace.lints]` (`missing_docs = "deny"`, `unsafe_code = "forbid"`)
  with `[lints] workspace = true` in each crate, replacing the per-crate
  `#![deny(missing_docs)]`.
- [ ] Repo artifacts: delete `.github/NEXT_PUSH_ISSUE.md`; rewrite the
  "the spec" / "§N" references in `CHANGELOG.md`, `audit.rs`,
  `audit_log.rs`, `error.rs`, `schema.rs`, `benches/pipeline.rs`, `justfile`
  and `guardrail-core/Cargo.toml` as plain rationale; remove machine details
  from `README.md`, `docs/benchmarks.md` and `docs/architecture.md`.
- [ ] Release 0.4.0 (version bump, CHANGELOG date, tag) once the above is in.
- [ ] Dependency upgrades: `prometheus` 0.14, `criterion` 0.8, `toml` 1.x,
  `rstest` 0.28; evaluate `reqwest` 0.13 separately (its TLS
  defaults change).
- [ ] Detection quality: the bundled injection rules catch 43% of
  jackhhao's jailbreak templates but 2.3% of deepset/prompt-injections and
  none of its held-out test split ([`eval/`](../eval/README.md)): deepset's
  short task hijacks and German prompts need more than phrase rules. Next:
  normalize text before matching (NFKC, remove zero-width and bidi
  characters, map common look-alike characters), with an offset map so PII
  redaction still lands on the original text. The evaluation test records
  each change.

## Direction (after 1.0, not planned)

Not part of the 1.0 scope in the [README](../README.md). This section
describes when guardrail-rs could be described as suited to larger
deployments. Each step is a measurement or a test, and none is scheduled.

- **Detection quality on held-out data.** The injection detection rate on
  the held-out deepset test split, and the false-alarm rate on benign
  text, recorded by `detection_eval` with 95% intervals. The threshold is
  set before the measurement is made.
- **Proxy overhead at stated request rates.** Added latency (p50 and p99)
  over a mock upstream at fixed request rates, with the default stages and
  with both ONNX stages, on stated hardware, recorded in
  [`benchmarks.md`](benchmarks.md).
- **Stateless multi-instance behaviour.** An end-to-end test that runs two
  or more proxy instances behind one address and shows that their decisions,
  audit records and metrics don't depend on which instance served a
  request, and that no request needs state held by another instance.

The 1.0 config review found no key that prevents per-route or per-tenant
policy or multi-instance use later, and reserved the names those would use
([configuration](configuration.md#configuration-reference)): `[[routes]]`,
`[tenants.<name>]`, table entries in `auth.keys`, and `when.route` /
`when.tenant` policy conditions. None of them is implemented.
