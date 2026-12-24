# Architecture

## Overview

`guardrail-rs` is a reverse proxy structured as a six-crate Cargo workspace
(five publishable library/binary crates plus `guardrail-test-suite`, an
internal, unpublished crate for cross-crate integration tests and
benchmarks). Requests flow through a single in-process **request
pipeline** of **stages** before being forwarded upstream. For
non-streaming responses, an optional **response redaction pass** runs
before the response is returned to the caller.

```text
                        ┌──────────────────────────────────────────────────┐
                        │                 guardrail-proxy                    │
                        │                                                     │
  Client ── HTTP ──────▶│ 1. Read & size-limit body                          │
                        │ 2. translate::parse_request → GuardrailRequest     │
                        │ 3. pipeline.run(req)  ◀──────── guardrail-core     │
                        │ 4a. Block  → JSON 403, audit event, return early   │
                        │ 4b. Allow/Redact → forward::forward_request        │
                        │ 5. [non-streaming] response::redact_response_body  │
                        │ 6. Return (possibly redacted) response to client   │
                        └──────────────────────────────────────────────────┘
```

## Crate responsibilities

### `guardrail-core`

The dependency-free heart of the system. Contains:

- [`GuardrailRequest`][req] — a normalized, provider-agnostic representation
  of a chat-completion request. Constructed once at ingress; passed by
  reference through the pipeline; mutated copies are produced by `Redact`
  decisions.
- [`Decision`][dec] — the three-way outcome of a stage: `Allow`, `Redact`
  (carries a sanitized request, a human-readable `reason`, and a
  machine-readable `entities: Vec<String>` list of redacted entity types),
  or `Block` (carries a reason and machine-readable `BlockCode`).
  `Pipeline::run` aggregates per-stage decisions: it returns `Block`
  immediately on the first stage that blocks, but if one or more stages
  redact (and none block), it returns `Redact` as the **final** decision —
  joining every redacting stage's reason and de-duplicating their entity
  lists — not `Allow`. Only a run where no stage redacted or blocked
  returns `Allow`.
- [`Stage`][stage] — the trait every classifier and the policy engine
  implement. `async fn evaluate(&self, req: &GuardrailRequest) -> Result<Decision, GuardrailError>`.
- [`Pipeline`][pipeline] / [`PipelineBuilder`][builder] — runs stages in order,
  short-circuiting on the first `Block`.
- [`PolicyEngine`][policy] — a `Stage` implementation that evaluates
  user-defined `PolicyRule`s.

[req]: ../crates/guardrail-core/src/request.rs
[dec]: ../crates/guardrail-core/src/decision.rs
[stage]: ../crates/guardrail-core/src/pipeline.rs
[pipeline]: ../crates/guardrail-core/src/pipeline.rs
[builder]: ../crates/guardrail-core/src/pipeline.rs
[policy]: ../crates/guardrail-core/src/policy.rs

This crate has **no I/O** and **no async runtime dependency** beyond the
`async-trait` macro — `Stage::evaluate` is `async fn` so that ONNX-backed
stages can use `tokio::task::spawn_blocking` internally, but `guardrail-core`
itself never starts a runtime.

### `guardrail-classifiers`

Concrete `Stage` implementations:

- [`RegexInjectionScanner`](../crates/guardrail-classifiers/src/injection.rs) —
  wraps a `regex::RegexSet` over the bundled (or custom) rule file. Tests all
  patterns in one pass; `regex`'s automaton-based engine guarantees
  linear-time matching (no ReDoS).
- [`PiiRedactor`](../crates/guardrail-classifiers/src/pii.rs) — per-entity
  compiled regexes, with Luhn validation for credit card candidates. Returns
  `Redact` with a deep-cloned, sanitized `GuardrailRequest`.
- `OnnxInjectionClassifier` / `ToxicityClassifier` (behind the `onnx` feature)
  — load an ONNX session + HuggingFace tokenizer once at startup; inference
  runs in `spawn_blocking`.

### `guardrail-config`

- [`schema`](../crates/guardrail-config/src/schema.rs) — `serde`-deserializable
  TOML structure mirroring `guardrail.example.toml`.
- [`validate`](../crates/guardrail-config/src/validate.rs) — semantic
  validation beyond what `serde` can express (valid socket addresses, known
  PII entity names, threshold ranges, non-empty policy conditions, etc.).
- [`loader`](../crates/guardrail-config/src/loader.rs) —
  - `load_config()`: read + parse + validate.
  - `build_pipeline()`: construct a `Pipeline` from a validated `Config`, in
    the fixed stage order documented below.
  - `ConfigHandle`: wraps both `Config` and `Pipeline` in `ArcSwap` for
    lock-free reads on the hot path and atomic hot-reload.

### `guardrail-proxy`

Decomposed into single-responsibility modules — each one is independently
testable, and the split keeps any one file from becoming an
everything-in-one-place dumping ground as the proxy grows:

- [`server`](../crates/guardrail-proxy/src/server.rs) — the listener
  lifecycle only: bind, accept loop, graceful shutdown via
  [`ServerHandle`]. Hands every accepted connection to `handler::handle_request`.
- [`handler`](../crates/guardrail-proxy/src/handler.rs) — the route table
  (scanned routes, `server.passthrough_paths`, `404` for everything else;
  see [Routes](configuration.md#routes)) and the core proxy flow
  (`proxy_request`): authenticate → strip/forward headers → read body
  with a size limit → parse → run the pipeline → forward upstream or
  return a block response. `pub(crate)` — this is an internal
  implementation detail, not part of the crate's public API.
- [`auth`](../crates/guardrail-proxy/src/auth.rs) — caller authentication
  (`[auth]`) as a standalone, pure function (`is_authorized`) with no I/O
  or state beyond what's passed in. Extracted specifically so the
  authorization *decision* is unit-testable without a real TCP listener;
  `server`'s own tests cover the end-to-end HTTP behavior on top of it.
- [`error`](../crates/guardrail-proxy/src/error.rs) — HTTP error-response
  construction (`error_response`, `error_body_response`,
  `internal_error_response`), the size-limited body reader
  (`read_limited_body`), and upstream-error classification
  (`classify_upstream_error`, used for the `upstream_errors_total` metric
  label). Grouped together because they're all "how do we describe a
  failure," reviewable independently of routing/business logic.
- [`state`](../crates/guardrail-proxy/src/state.rs) — `AppState` (crate-internal:
  config handle, HTTP client, metrics registry) and the public
  [`ServerHandle`]. Pure data, no behavior — kept separate so it's obvious
  at a glance what every connection handler has access to.
- [`translate`](../crates/guardrail-proxy/src/translate.rs) — the client's
  JSON body is the source of truth and is never rebuilt. `parse_body` walks
  it and extracts every scannable string together with its JSON pointer:
  message `content` strings, `text` parts and blocks, the Anthropic
  top-level `system`, tool outputs (Anthropic `tool_result` content and
  `search_result` blocks; in the Responses API, the output of function,
  custom, MCP, shell and patch calls), tool-call arguments (OpenAI
  `tool_calls[].function.arguments`, every string in an Anthropic
  `tool_use.input`, and function, custom and MCP call arguments in the
  Responses API), refusals and text documents. The table in the module's
  documentation has the exact fields. Stages see those
  strings as a `GuardrailRequest`, whose public shape is unchanged: one
  `ChatMessage` per message (the Anthropic `system` is a leading `system`
  message), one text part per string. After the pipeline,
  `ScannedBody::apply` writes the final text back at the same pointers.
  Everything else (tool calls, `tool_call_id`, `name`, images, audio,
  `cache_control`, `thinking` blocks, unknown fields and part types) is
  forwarded byte-for-byte as the client sent it, by construction. If a
  stage changed the number of messages or text parts, the request is
  refused with `500` rather than forwarded.
- [`response`](../crates/guardrail-proxy/src/response.rs) — output-side PII
  redaction. `redact_response_body` walks OpenAI `choices[].message.content`
  and Anthropic `content[]` text blocks. Gated by `is_redactable_response`
  (`application/json` bodies). Streamed (`text/event-stream`) responses go
  through [`sse`](../crates/guardrail-proxy/src/sse.rs) instead — see
  [Streaming responses](#streaming-responses).
- [`forward`](../crates/guardrail-proxy/src/forward.rs) — sends the
  (possibly redacted) request upstream via a pooled `reqwest::Client`,
  forwarding the original `Authorization` header. Records
  `upstream_errors_total{error_class}` on failure.
- [`metrics`](../crates/guardrail-proxy/src/metrics.rs) — Prometheus
  collectors: request counts by decision/provider, block counts by code,
  request- and response-side redaction counts, pipeline-only and full-round-trip
  latency histograms (p50/p95/p99 via Grafana), per-stage latency, upstream
  error counts by class, and active connection gauge.
- [`audit`](../crates/guardrail-proxy/src/audit.rs) — structured `tracing`
  events at `target: "guardrail::audit"`. Records carry metadata only
  (request ID, model, decision, reason, entity types); there is no field for
  message content. The test that checks the NDJSON audit log, and what it
  does not cover, are in
  [threat-model.md](threat-model.md#no-raw-content-in-the-audit-log).
- [`audit_log`](../crates/guardrail-proxy/src/audit_log.rs) — true
  size-based rotating NDJSON file writer (`SizeRotatingWriter`, a custom
  `Write` impl — `tracing-appender`'s built-in rolling only supports
  time-based rotation, not the `max_size_mb` threshold this needs).
  `build_layer` returns a `tracing_subscriber::Layer` filtered to
  `target = "guardrail::audit"`. The caller must hold the returned
  `WorkerGuard` alive for the process lifetime.
- [`telemetry`](../crates/guardrail-proxy/src/telemetry.rs) —
  OpenTelemetry: `build_otel_layer` builds the OTLP tracer provider (when
  `observability.otlp_endpoint` is set) and `otel_layer` exports spans
  with target `guardrail::trace` through it. The handler opens
  `guardrail.request` around each scanned request and
  `guardrail.upstream.forward` around the upstream call; the pipeline in
  `guardrail-core` opens `guardrail.stage.<stage>` around each stage, so
  the stage spans nest under the request span.

### `guardrail-cli`

Thin `clap`-based binary (`guardrail`) wrapping `guardrail-config` and
`guardrail-proxy`: `run`, `validate`, `check`. The `run` subcommand installs
a layered tracing subscriber (fmt + optional NDJSON audit-log file layer) and,
on Unix, spawns a SIGHUP listener for automatic configuration hot-reload.

## Stage ordering and rationale

`build_pipeline()` constructs stages in this fixed order:

1. **`regex_injection`** — the cheapest check, so it runs first: a request
   it blocks costs no further work. It catches known phrasings only
   (see [`eval/RESULTS.md`](../eval/RESULTS.md)).
2. **`onnx_injection`** *(optional)* — semantic detection for attacks that
   evade regex. Runs before PII redaction so injection payloads containing
   fake PII don't waste redaction work on requests about to be blocked.
3. **`pii_redactor`** — sanitizes the request *before* the toxicity
   classifier sees it, so PII never appears in classifier logs/traces, and
   before forwarding upstream.
4. **`toxicity`** *(optional)* — slowest classifier; runs last among
   automated stages.
5. **`policy_engine`** — user-defined rules run last, after the request has
   been sanitized, so policy conditions like `content_contains` operate on
   (e.g.) the redacted text rather than raw PII.

## Streaming responses

Responses are forwarded as they arrive. `forward_to_upstream` picks one of
three paths by the upstream response's content type:

| Response | Response redaction | What the proxy does |
|----------|--------------------|---------------------|
| anything | off | Streams the body through unchanged, chunk by chunk (`passthrough_body`). |
| `text/event-stream` | on | Streams it through [`sse::SseRedactor`](../crates/guardrail-proxy/src/sse.rs), which redacts PII in text deltas as they flow. |
| `application/json` | on | Buffers the complete document, redacts it (`response::redact_response_body`), then sends it. |

**Incremental redaction.** `SseRedactor` reassembles server-sent events
regardless of how the bytes are split, and feeds each choice's
(`choices[].delta.content`, OpenAI-compatible), content block's
(`delta.text`, Anthropic) or output text part's (`response.output_text.delta`,
OpenAI Responses API) text through its own
[`StreamingPiiRedactor`](../crates/guardrail-classifiers/src/pii_stream.rs).
That redactor holds back the most recent text, at least 64 bytes and up to
the last word boundary, until it knows no PII value could still be
completing. So `"user@"` followed by `"example.com"` is released as
`[EMAIL]`, never as a partial address. Held-back text is released as more
arrives, or before the choice's `finish_reason`, the block's
`content_block_stop`, the part's `response.output_text.done`, or
`data: [DONE]`. A release that has no upstream event to ride on goes out as
a synthetic delta event of the same kind; for the Responses API it copies
the part's `item_id` and the `done` event's `sequence_number`. The
Responses API also repeats the full text in `response.output_text.done`,
`response.content_part.done`, `response.output_item.done` and the final
`response.completed` (or `incomplete` / `failed`); those copies are
redacted whole. Its guarantee, checked by property
tests over random inputs and random splits: the concatenated output equals
redacting the whole text at once. Every other field and event (tool-call
arguments, usage, pings, comments) passes through unchanged. Tool-call
arguments are not scanned, which matches the non-streamed path. The one
exception to the guarantee: a run of more than 8 KB with no whitespace is
released without waiting for a word boundary.

**Cost.** In one local run (8 cores, Rust 1.99), a 2 KB answer
containing PII, fed as 4-byte deltas, took 180 µs to redact in total. That's
about 0.35 µs per delta, against 11.5 µs to redact the same text in one call;
see `pii_stream` in [`benchmarks.md`](benchmarks.md). The visible latency is
the hold-back: a client sees each word a few words late.

**Rejecting instead.** Deployments that only accept redaction applied to a
complete response can set `stages.pii_redactor.streaming_responses =
"reject"`. With response redaction on, `stream: true` requests are then
answered with `400 streaming_not_allowed` before anything is sent upstream.

**Metrics and audit.** A redacted stream increments
`guardrail_response_redacted_total` and emits the same `response_redact`
audit event as a non-streamed response (with `streamed = true`) once the
stream ends. `guardrail_request_duration_seconds` measures time to the
response headers for streamed responses, not the length of the stream.

### Compressed responses

The proxy never forwards the client's `Accept-Encoding`. Its own HTTP
client asks the upstream for gzip, brotli, deflate or zstd and decodes the
body before anything reads it, so response redaction always sees plain
text. The client gets the decoded body. If response redaction is on and an
upstream response still carries a `content-encoding` (other than
`identity`), the proxy can't read it and answers `502
response_unredactable` instead of passing it through.

Responses that redaction is on for but can't inspect are counted in
`guardrail_response_redaction_skipped_total{reason}` and logged at `warn`:

| `reason` | Response |
|----------|----------|
| `unknown_encoding` | Refused with `502 response_unredactable`. |
| `unparseable_body` | `application/json` body that isn't valid JSON. Forwarded unredacted. |
| `unknown_content_type` | Successful response that is neither JSON nor `text/event-stream`. Forwarded unredacted. |

Hop-by-hop headers (`connection`, `keep-alive`, `te`, `trailer`,
`transfer-encoding`, `upgrade`, `proxy-authorization`,
`proxy-authenticate`, `proxy-connection`, and any header named in
`Connection`) are dropped in both directions.

## Error handling: fail-open vs fail-closed

Each `Stage::evaluate()` returns `Result<Decision, GuardrailError>`. When a
stage returns `Err`, the pipeline applies that stage's `FailMode`:

- `FailMode::Open` (`on_error = "allow"`, the default): log a
  `tracing::warn!`, treat the stage as having allowed, and continue with the
  next stage. The request goes upstream without that stage's check.
- `FailMode::Closed` (`on_error = "block"`): log a `tracing::error!` and stop
  with `Decision::Block`, code `stage_error`. The caller gets a `403`.

`guardrail-config` sets each stage's mode from its own `on_error` (the ONNX
stages) or, if that's unset, from `pipeline.on_error`. The regex, PII and
policy stages always use `pipeline.on_error`.

The proxy counts every stage error in
`guardrail_pipeline_errors_total{stage, outcome}` (`outcome` is `allowed` or
`blocked`) and lists fail-open stages in the audit record's
`failed_open_stages`. It reads both from `Pipeline::run_with_events`.

This only covers errors while handling a request. A model or rule file that
fails to load is a startup error: `guardrail run` exits, and a SIGHUP reload
is rejected and keeps the previous configuration.

## Hot reload

`ConfigHandle` holds three `ArcSwap`s: one for `Config`, one for `Pipeline`,
and one for `Option<PiiRedactor>` (the response-side redactor). `ConfigHandle::reload()`:

1. Re-reads and re-validates the TOML file (errors leave the existing config active).
2. Rebuilds the `Pipeline` and the response `PiiRedactor`. An ONNX stage
   whose model path, tokenizer path and pool settings are unchanged reuses
   the loaded sessions; only its thresholds and limits are rebuilt.
3. Atomically swaps all three `ArcSwap`s, and logs a warning naming any
   changed setting that only takes effect at startup.

On **Unix**, `guardrail run` spawns a task that listens for SIGHUP and calls
`reload()` automatically — no process restart required and no connections are
dropped. The tracing subscriber stack (fmt layer + audit-log layer) is
**not** hot-reloaded; changing `observability.*` settings still requires a
restart.

In-flight requests continue using their snapshot `Arc<Pipeline>` /
`Arc<Option<PiiRedactor>>` to completion; only new requests see the updated
configuration. There is no lock contention on the request hot path.
