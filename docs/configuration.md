# Configuration Reference

`guardrail-rs` is configured via a single TOML file (default:
`guardrail.toml`). See [`guardrail.example.toml`](../guardrail.example.toml)
for a complete, annotated example. This document is the field-by-field
reference, matching `crates/guardrail-config/src/schema.rs` exactly.

Unknown keys are an error, at every level: `guardrail validate`, startup and
a SIGHUP reload all refuse a file with a key this reference doesn't list,
and name the key and its line. A refused reload leaves the running
configuration in place.

**Reserved names.** These are not implemented, and like any unknown key
they are refused today. They are kept free for per-route and per-tenant
configuration, so that adding them later won't change the meaning of an
existing file:

- `[[routes]]`: per-route pipelines and policy.
- `[tenants.<name>]`: per-tenant settings.
- `auth.keys` entries as tables, `{ name = "…", key = "…", tenant = "…" }`,
  accepted next to the plain strings used today.
- `when.route` and `when.tenant` conditions in `[[policy.rules]]`. Like the
  other conditions they will combine with AND. The tenant will come from
  the authenticated API key, never from a header the client sets.

## `[server]`

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `host` | string | `"127.0.0.1"` | Bind host. |
| `port` | integer | `8080` | Bind port. |
| `workers` | integer | `0` | Number of Tokio worker threads for `guardrail run`. `0` = one per logical CPU. Read once at startup; a SIGHUP reload doesn't change it. |
| `max_body_size_bytes` | integer | `10485760` (10 MiB) | Maximum accepted client request body size. Larger bodies receive `413 Payload Too Large`. Requests with images or documents inline (base64) need room for them. Enforced while reading: the proxy stops reading at the limit, and rejects a `Content-Length` over it without reading at all. |

| `passthrough_paths` | array of strings | `["GET /v1/models", "GET /v1/models/*"]` | Routes forwarded upstream **without scanning**, as `"METHOD /path"`; a path ending in `/*` also matches everything under it. Their responses still go through response redaction. Only list routes whose request bodies don't need checking. |
| `max_concurrent_requests` | integer | `16` | Most scanned and passthrough requests handled at once (`/healthz` and `/metrics` don't count). Over the limit, a request is answered `503` with code `overloaded` and `Retry-After: 1` before its body is read, so the limit also bounds the memory held by request bodies. A request holds its place until its response starts: a streamed response goes on after that without one. `0` means no limit. Counted in `guardrail_overload_rejections_total{limit="proxy"}` and recorded in the audit log. The effective limit is logged at startup. Read once at startup; a SIGHUP reload doesn't change it. See [sizing the limits](#sizing-the-limits). |

### Sizing the limits

Measured on 2 CPUs ([benchmarks](benchmarks.md#memory-per-request-in-flight)),
each request in flight holds about 4.2 times its body at the first peak.
Over repeated waves the peak reaches 5–5.5 times its body within about 5
waves, and from wave 5 to wave 30 still rose by 0.4–4 MiB per wave
(least-squares slope; freed memory stays with the allocator). A rough size
for the limit:

```text
max_concurrent_requests ≈ (RAM − idle memory) / (6 × max_body_size_bytes)
```

Idle memory is about 20–40 MiB with the default stages and about 1.66 GB
with both ONNX stages loaded (one session each). For a 2 GB machine with
the default stages:

| `max_body_size_bytes` | `max_concurrent_requests` |
|---:|---:|
| 10 MiB (default) | 25 |
| 4 MiB | 64 |
| 2 MiB | 128 |
| 1 MiB | 256 |

The default, 16, sits under the 10 MiB row: in the measurement, 16 at once
reached 0.92 GB after 30 waves. A lower body cap allows a higher limit, but
refuses larger requests: at 4 MiB, an inline (base64) image over about 3 MB
doesn't fit. With both ONNX stages on a 2 GB machine, set
`max_concurrent_requests = 4` (measured peak about 1.88 GB). Requests with
small bodies hold little memory (about 45 KiB each while they wait on the
upstream), but each holds a place for the whole upstream call, so a slow
upstream reaches the limit sooner.

`server.host` and `server.port` are combined into a socket address via
`ServerConfig::listen_addr()` (`"<host>:<port>"`).

### Routes

| Route | Handling |
|-------|----------|
| `POST /v1/chat/completions` | Scanned (OpenAI chat completions). |
| `POST /v1/messages` | Scanned (Anthropic messages, including the top-level `system`). |
| `POST /v1/responses` | Scanned (OpenAI Responses API: `instructions` and `input`). With response redaction on, streamed (`stream: true`) output is redacted as it flows, like the other routes. |
| `POST /openai/deployments/{deployment}/chat/completions` | Scanned (Azure OpenAI). The body needs no `model`; the deployment name stands in for it. |
| `GET /healthz`, `GET /metrics` | Served by the proxy. |
| `server.passthrough_paths` | Forwarded without scanning. |
| anything else | `404 not_found`. A scanned path with another method gets `405 method_not_allowed`. |

The query string is forwarded unchanged on every route (Azure needs
`?api-version=`).

## `[upstream]`

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `url` | string | `"https://api.openai.com"` | Base URL of the upstream provider. Must start with `http://` or `https://`. Left unset (and without `GUARDRAIL_UPSTREAM`), `guardrail validate` and startup warn that requests go to the default. |
| `timeout_secs` | integer | `120` | Per-request timeout to the upstream. |
| `connect_timeout_secs` | integer | `10` | TCP connection timeout, in seconds. The old name `connect_timeout` is still read, with a warning from `guardrail validate` and at startup. |

## `[auth]`

Optional caller authentication, separate from the upstream provider's
`Authorization` header (which is always forwarded opaquely and never
inspected by guardrail-rs).

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `require_key` | bool | `false` | If `true`, every proxy request must present a matching key in `X-Guardrail-Key`. `/healthz` and `/metrics` are exempt. |
| `keys` | array of strings | `[]` | Accepted keys. If `require_key = true` and this is empty, **all** requests are rejected — validation will flag this as an error. |

The `X-Guardrail-Key` header is stripped before forwarding upstream; the LLM
provider never sees it. See [`docs/threat-model.md`](threat-model.md#6-unauthorized-callers-optional-auth)
for the security properties and residual risk of this mechanism.

```toml
[auth]
require_key = true
keys = ["grk-your-generated-key-here"]
```

## `[pipeline]`

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `request_stages` | array of strings | `["regex_injection", "onnx_injection", "pii_redactor", "toxicity", "policy"]` | Ordered list of stage IDs to run on the request side. Removing an ID disables that stage regardless of its own `enabled` flag. Order is significant. |
| `response_stages` | array of strings | `["output_pii_redactor"]` | The order of response-side stages. `output_pii_redactor` is the only one today. The switch for response redaction is `stages.pii_redactor.redact_responses`; with it on, removing `output_pii_redactor` from this list also turns response redaction off. |
| `on_error` | `"allow"` \| `"block"` | `"allow"` | What to do when a stage errors instead of returning a decision (e.g. ONNX inference fails). `"allow"` skips that stage's check and continues (fail-open); `"block"` rejects the request with `403` and code `stage_error` (fail-closed). Applies to every request stage that doesn't set its own `on_error`. When the key is absent, `guardrail validate` prints a warning and `guardrail run` logs one at startup; set it to either value to record the choice. |
| `stage_timeout_ms` | integer | `0` (no limit) | Longest any stage may take on one request. A stage that runs over is handled like a stage error, i.e. by its `on_error`. **On a fail-open ONNX stage this lets slow requests skip the check** (long inputs are slow), so set `on_error = "block"` on the ONNX stages when you set a timeout; the proxy logs a warning at load if you don't. A request that runs over scores no further windows, but the window already being scored runs to its end in the background; see [long input](threat-model.md#long-input-to-the-onnx-stages). |

Valid request stage IDs: `regex_injection`, `onnx_injection`, `pii_redactor`,
`toxicity`, `policy`. Valid response stage IDs: `output_pii_redactor`.
Unknown IDs are rejected by validation.

## `[stages.regex_injection]`

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `enabled` | bool | `true` | Enable/disable this stage. |
| `rules_file` | string | `""` | Path to a custom rule file (one regex per line; `#` for comments). Empty string = use the bundled rule set. A rule the regex crate can't search with its DFA is refused at startup, on reload and by `guardrail validate`, because it makes the whole rule set scan any text that contains a non-ASCII character about 100 times slower (about 0.2 s per MiB). In practice that is a Unicode word boundary: write `\b` as `(?-u:\b)`. |
| `extra_rules` | array of strings | `[]` | Additional regex patterns appended to whichever rule set is active (bundled or `rules_file`). Checked the same way as `rules_file`. |
| `action` | `"block"` \| `"log_only"` | `"block"` | What to do on a match. `"log_only"` logs via `tracing::warn!` but allows the request — use this to dry-run new rules. `"redact"` is accepted for backward compatibility but behaves like `"block"`, with a warning at load. |

Rules, bundled or your own, are matched against the request text as sent
and, when the text has non-ASCII characters, against a normalized copy:
full-width and other compatibility forms become plain letters, accents and
invisible characters (zero-width spaces, soft hyphens, bidirectional
controls) are removed, and Cyrillic or Greek letters drawn like Latin ones
become Latin letters in words that contain Latin letters. A rule that
matches either one counts. Write rules for plain text; a rule with
non-ASCII characters in it still matches the text as sent. Details and
limits: [threat model](threat-model.md#1-prompt-injection-request-side).

## `[stages.pii_redactor]`

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `enabled` | bool | `true` | Enable/disable this stage. |
| `entities` | array of strings | all seven types (see below) | Which entity types to detect and redact. |
| `action` | `"block"` \| `"redact"` \| `"log_only"` | `"redact"` | Action when PII is found in a request. `"redact"` replaces it and forwards the request. `"block"` rejects the request with `403` and code `pii_detected`; the reason names entity types only, never the values. `"log_only"` logs the entity types and forwards the request unchanged. Response redaction (`redact_responses`) always redacts, whatever this is set to. |
| `validate_luhn` | bool | `true` | Apply Luhn checksum validation to 13–19 digit sequences before treating them as credit card numbers. |
| `replacements` | table | see below | Custom replacement tokens per entity type. Used for both request and response redaction. |
| `redact_responses` | bool | `false` | Also scan and redact PII in LLM **responses** before returning them to the caller: complete JSON responses, and streamed (`stream: true`) responses incrementally as they flow. See [Streaming responses](architecture.md#streaming-responses). The proxy decodes compressed upstream bodies (gzip, brotli, deflate, zstd) before scanning them. With this on, a response in any other `content-encoding` is refused with `502 response_unredactable`. Responses that are forwarded without being inspected (body not valid JSON, unknown content type) are counted in `guardrail_response_redaction_skipped_total{reason}` and logged at `warn`. |
| `streaming_responses` | `"redact"` \| `"reject"` | `"redact"` | With `redact_responses = true`, what to do with `stream: true` requests. `"redact"` streams the response and redacts text deltas as they flow. `"reject"` answers `400 streaming_not_allowed` before contacting the upstream, for deployments that only accept redaction of complete responses. No effect when `redact_responses = false`. |

> **Note:** `[stages.pii_redaction]` (old name) is still accepted as a TOML
> alias for `[stages.pii_redactor]` for backward compatibility, but new
> configs should use `pii_redactor`.

### Valid entity types and default replacements (`[stages.pii_redactor.replacements]`)

| Entity type | Default replacement | Notes |
|-------------|---------------------|-------|
| `email` | `[EMAIL]` | RFC 5321-style pattern. |
| `phone` | `[PHONE]` | North American formats (`+1-555-867-5309`, `(555) 867-5309`, `555.867.5309`, `5558675309`); international numbers with a country code (`+7 495 728-5438`, `+33 3 21 45 72 89`); national numbers with a leading 0 (`0161 457 8932`, `(030) 12345678`, `015112345678`). The last two need 9–15 digits. Also eleven digits together as Russian and Brazilian mobile numbers are written (`89161234567`, `21987654321`). An extension (`x42`, `ext42`) is replaced with the number. Digits inside a longer number or a hex string are left alone, and so are ten digits together that start with 1, such as a Unix timestamp. |
| `credit_card` | `[CARD]` | 13–19 digit sequences; subject to `validate_luhn`. Always matched before `phone`, whatever the order of `entities`. A card number is also found next to other digits, such as an expiry date or a reference; a short number right before or after it can be replaced with it. Rows of four-digit numbers can contain a valid card number by chance. |
| `ssn` | `[SSN]` | `123-45-6789` or `123 45 6789`. |
| `ip_address` | `[IP_ADDRESS]` | IPv4 and simplified IPv6. Clock times such as `18:22:45` are not matched. |
| `api_key` | `[API_KEY]` | OpenAI (`sk-...`), Anthropic (`sk-ant-...`), GitHub (`ghp_`/`gho_`/`ghs_`), and `Bearer <token>`; also a token of 16+ characters mixing letters and digits right after a phrase naming a key or secret (`API key`, `api_key=`, `access token:`, `client secret is`), where only the token is replaced. |
| `aws_key` | `[AWS_KEY]` | AWS access key IDs (`AKIA...`). |

Override any of these:

```toml
[stages.pii_redactor.replacements]
email = "<redacted-email>"
credit_card = "<redacted-card>"
```

## `[stages.onnx_injection]` and `[stages.toxicity]`

Both require building with `cargo build --features onnx` (or
`cargo build -p guardrail-cli --features onnx`, Rust 1.92 or later) and providing model files —
see [`docs/onnx-models.md`](onnx-models.md).

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `enabled` | bool | `false` | Enable/disable this stage. |
| `model_path` | string | `""` | Path to the `.onnx` model file. **Required if `enabled = true`.** |
| `tokenizer_path` | string | `""` | Path to the HuggingFace `tokenizer.json`. **Required if `enabled = true`.** |
| `threshold` | float | `0.85` (injection) / `0.90` (toxicity) | Decision threshold in `[0.0, 1.0]`. Scores at or above this value result in the configured `action`. |
| `action` | `"block"` \| `"log_only"` | `"block"` | What to do on a positive classification. `"log_only"` logs the score via `tracing::warn!` and allows the request (dry-run). `"redact"` behaves like `"block"`, with a warning at load. |
| `on_error` | `"allow"` \| `"block"` | unset (uses `pipeline.on_error`) | What to do if inference fails on a request. Overrides `pipeline.on_error` for this stage only. A model that fails to *load* is a startup error, not an inference error: the proxy refuses to start (or a reload is rejected) regardless of this setting. |
| `max_windows` | integer ≥ 1 | `16` | Most windows of 512 tokens (overlapping by 128) scored per request; 16 covers 6,272 tokens. Each window is one inference, so this bounds the cost of one request: for the DeBERTa injection model, 16 windows take about 12 s of one session with `intra_threads = 2` (21 s with 1), and longer when other requests are running. Windows are scored one at a time, and other requests are scored in between. Lowering it doesn't make a stall harder to cause, because the cost is per window, and it refuses longer legitimate input; see [long input](threat-model.md#long-input-to-the-onnx-stages). |
| `on_oversize` | `"block"` \| `"allow"` | `"block"` | What to do with input longer than `max_windows`. `"block"` answers `403` with code `input_too_long_for_classifier`. `"allow"` forwards it without this stage's check (logged at `warn`). Both are counted in `guardrail_stage_oversize_total{stage, outcome, reason}`. Input longer than the stage tokenizes (32 bytes per token the limit covers) is oversize even when that part fits, with `reason="unmeasured"`. Separate from `on_error`. See [Long input](onnx-models.md). |
| `max_queued_requests` | integer | `4` | Most requests waiting for a free session in this stage at once; `0` means no limit. Input longer than one window gives its session up between windows and counts as waiting until it gets the next one. A request that finds the queue full is handled by `on_error`: with `"allow"` (the default) **the stage is skipped for that request**, which goes on without its check; with `"block"` it is answered `503` with code `overloaded` and `Retry-After: 1`. Both are counted in `guardrail_stage_queue_full_total{stage, outcome}` (`"skipped"` or `"rejected"`), rejections also in `guardrail_overload_rejections_total{limit="<stage>"}`, and the audit record says which stages were skipped. The extra wait is at most about this many times the time one request takes in the model on your hardware: on 2 CPUs with both stages, about 0.45 s for a short request, so about 1.8 s at the default. Faster machines can raise it. Logged at startup and on reload. |

`[stages.toxicity]` additionally supports:

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `scan_roles` | array of strings | `["user"]` | Which message roles to score: any of `"system"`, `"user"`, `"assistant"`, `"tool"`. The text of matching messages is joined in order and scored together. An unknown role or an empty list is a validation error. (`onnx_injection` always scores user messages.) |

## `[onnx]`

How the ONNX stages run their models. Each enabled ONNX stage gets its own
pool of sessions; a session scores one request at a time, so `sessions` is
how many requests a stage scores in parallel. Requests beyond that wait
their turn without holding a thread.

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `sessions` | integer | `0` (auto) | Sessions per stage. `0` means the available CPUs (hardware threads) divided by `intra_threads` and by the number of enabled ONNX stages, capped at 4 per stage: with both stages on 8 CPUs and `intra_threads = 2`, 2 sessions each. See [tuning](#tuning-sessions-and-intra_threads). **Each session holds its own copy of the model:** about 0.85 GB of RAM for `deberta-v3-base-prompt-injection-v2` and 0.6 GB for `unbiased-toxic-roberta` (fp32), so budget `sessions × model size` per enabled stage. |
| `intra_threads` | integer ≥ 1 | `2` | Threads ONNX Runtime uses inside one inference. Raising it lowers the latency of one request; raising `sessions` raises how many run at once. A stage keeps up to `sessions × intra_threads` threads busy. |

### Tuning `sessions` and `intra_threads`

From [measurements on an 8-core machine](benchmarks.md#onnx-on-8-cores-pool-size-long-input-both-stages):

- **Count threads across all enabled ONNX stages.** A stage keeps up to
  `sessions × intra_threads` threads busy, and `[onnx]` applies to every
  enabled ONNX stage, so the total is that times the number of stages. The
  automatic size keeps the total at about the CPUs available.
- **On an SMT host with both ONNX stages, set `sessions` yourself.** The
  automatic size counts hardware threads, which with SMT is twice the
  physical cores, and fully loaded that is too many: on 8 cores × 2 threads
  the automatic 4 × 2 per stage (16 threads) fell from 6.9 to 6.1
  requests/s once both pools were full, while 2 × 2 per stage (8 threads)
  held 6.6–6.7 with half the memory (about 3 GB against 6). Set
  `sessions = physical cores / (intra_threads × 2)`, at least 1; see the
  example below. (Sizing by physical cores automatically is on the
  [roadmap](roadmap.md).)
- **Throughput levels off at a ceiling the cores share.** One stage peaked
  at about 12.5–13 requests/s for `onnx_injection` at 1 KB and 16 for
  `toxicity`, with 8 busy threads. Throughput grew less than the compute
  available, consistent with memory bandwidth as the limit (not proven).
  Past it, more sessions only cost memory: 16 sessions of `onnx_injection`
  took 13 GiB and were slower than 8.
- **For a given thread count, 2 intra threads per session is the best
  split** on a large machine. With 8 threads for one stage on 8 cores,
  4 × 2 had the most throughput (12.9 requests/s), half the latency of 8 × 1
  under full load (310 against 656 ms), and half its memory. A second thread cuts the latency of a 1 KB
  request by 40% (296 → 176 ms); more than 4 threads per session gained
  nothing.
- **Long input** costs about 1 s per full window per stage with one thread
  (1.2–1.3 s in `onnx_injection`, 0.9 s in `toxicity`).
  More intra threads shorten it (16 windows: 21 s with 1 thread, 9.5 s with
  4), but see `max_windows` and [long input](threat-model.md#denial-of-service-resource-exhaustion)
  for bounding it.
- **On 2 to 8 cores** (one thread each), with the automatic pool size,
  `intra_threads = 2` cut the latency of one request by about 40% and, on
  2 and 4 cores, memory by 40–48%. Throughput at concurrency 8 stayed
  within 9% (it rose by 33% for one stage on 8 cores); see
  [smaller machines](benchmarks.md#smaller-machines). That is why the
  default is 2. Where throughput matters more than latency and memory on a
  small machine, `intra_threads = 1` gets up to 9% more.
- **On a 2-vCPU cloud instance** (likely one core with SMT, not confirmed),
  the second thread cut the latency of one request by only about 7%, and
  throughput at concurrency 8 was 7–13% lower than with `intra_threads = 1`;
  memory was 40% lower (one session instead of two). If memory allows,
  `intra_threads = 1` is the better choice there; see
  [a 2-vCPU cloud instance](benchmarks.md#a-2-vcpu-cloud-instance).
- **Both ONNX stages on 2 vCPUs:** the automatic size gives each stage one
  session whatever `intra_threads` is (2 CPUs / (1 × 2 stages) = 1, and
  2 / (2 × 2) rounds up to the minimum of 1). So `intra_threads = 2` saves
  no memory there, and with both stages busy it runs 4 inference threads on
  2 vCPUs; `intra_threads = 1` runs 2. Measured through the proxy on 2
  cores (one thread each, not an SMT pair), `intra_threads = 2` cut the
  latency of one request by 27% and cost about 6% of throughput at
  concurrency 4, at the same memory; see
  [both stages on 2 cores](benchmarks.md#both-stages-on-2-cores).

```toml
# SMT host, 8 cores × 2 threads, both ONNX stages: 8 / (2 × 2) = 2 sessions
# of 2 threads per stage, 8 threads in all.
# Measured 6.6–6.7 requests/s and about 3 GB, against 6.9 falling to 6.1
# requests/s at full load and about 6 GB for the automatic 4 × 2 per stage
# (16 threads) on the same machine.
[onnx]
sessions = 2
intra_threads = 2
```

Read at startup and on reload (a reload loads new sessions). Graph
optimizations are set to ONNX Runtime's highest level (`Level3`)
explicitly.

## `[[policy.rules]]`

An array of tables, evaluated **in order**. The first **enabled** rule whose
`when` conditions all match determines the outcome; if no rule matches, the
request is allowed. Each rule has a `when` table (the condition) and a `then`
table (the action) — this nested shape lets a rule read naturally as
"when X, then Y".

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `name` | string | *(required, non-empty)* | Human-readable identifier, used in log lines and in the default block message (`Policy rule '<name>' matched.`). |
| `enabled` | bool | `true` | Whether this rule is active. |
| `when` | table | *(required)* | Condition — see below. |
| `then.action` | `"allow"` \| `"block"` \| `"log_only"` | `"block"` | Action taken when `when` matches. `"log_only"` writes an info log line naming the rule and allows the request; the audit record shows an allowed request. `"redact"` is refused at load: a policy rule can't redact (use `[stages.pii_redactor]`). |
| `then.message` | string | absent | Custom message returned in the `403` body when `then.action = "block"`. |

### `when` condition fields

Set one or more. When a rule sets several, **all of them must match** (AND);
the keywords inside `content_contains` are alternatives (any one matches).
For "this or that", write two rules. `always = true` can't be combined with
another condition. `guardrail validate` prints each rule in words.

#### `content_contains`

```toml
[[policy.rules]]
name = "block-competitor-mentions"
[policy.rules.when]
content_contains = ["competitor-x", "competitor-y"]
[policy.rules.then]
action = "block"
message = "Mentions of named competitors are not permitted."
```

Matches if any keyword appears (case-insensitive) anywhere in the request's
message content (system + user + assistant + tool messages).

#### `system_prompt_absent`

```toml
[[policy.rules]]
name = "require-system-prompt"
[policy.rules.when]
system_prompt_absent = true
[policy.rules.then]
action = "block"
message = "Requests must include a system prompt."
```

Matches if the request contains no message with `role = "system"`.

#### `token_count_exceeds`

```toml
[[policy.rules]]
name = "enforce-token-budget"
[policy.rules.when]
token_count_exceeds = 8000
[policy.rules.then]
action = "block"
message = "Request exceeds the configured token budget."
```

Matches if the approximate token count (`word_count * 1.3`, rounded down)
across all messages exceeds the given value. This is a fast heuristic, not an
exact tokenizer count — pad your limit accordingly if you need precision.

#### `always`

```toml
[[policy.rules]]
name = "default-deny"
[policy.rules.when]
always = true
[policy.rules.then]
action = "block"
```

Always matches. Useful as a final catch-all rule.

## `[observability]`

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `log_level` | `"trace"` \| `"debug"` \| `"info"` \| `"warn"` \| `"error"` | `"info"` | Log verbosity, passed to `tracing_subscriber::EnvFilter`. The reason for a block is logged at `info`; above that, only the audit log has it. |
| `log_format` | `"pretty"` \| `"json"` | `"pretty"` | Log output format. `"json"` is recommended for production log aggregation (Datadog, Splunk, Loki). |
| `metrics_port` | integer | `0` | Reserved for serving `/metrics` on a separate port, which is not implemented: `/metrics` is served on `server.listen_addr()` alongside the proxy endpoints. `0` means no separate port. |
| `otlp_endpoint` | string | `""` | OpenTelemetry OTLP gRPC endpoint, e.g. `"http://localhost:4317"`. Empty disables OTLP export. Must start with `http://`, `https://`, or `grpc://` if set. Each scanned request exports a `guardrail.request` span (`request_id`, `model`, `provider`, `decision`, `http.status_code`, `entities_found`) with a child `guardrail.stage.<stage>` span per stage (`decision`, `entities_found`) and a `guardrail.upstream.forward` span (`upstream_url`, `http.status_code`). Resource `service.name` is `guardrail-rs`. Read at startup only. |
| `audit_log` | table | *(see below)* | Structured NDJSON audit log settings. |

### `[observability.audit_log]`

| Field | Type | Default | Description |
|-------|------|---------|-------------|
| `enabled` | bool | `false` | Whether the NDJSON audit log file is enabled. |
| `path` | string | `"./guardrail-audit.ndjson"` | File path to write audit records to. Parent directory is created automatically. |
| `max_size_mb` | integer | `100` | Size threshold for rotation, in MiB (1,048,576 bytes). When the file would exceed this size, it is renamed to `<path>.<unix_timestamp>` and a fresh file is opened at `path`. Checked before each write, so the file never grows meaningfully past this limit. |

**NDJSON record shape** (see also [`docs/architecture.md`](architecture.md)
and [`docs/threat-model.md`](threat-model.md)):

```json
{
  "timestamp": "2026-06-13T10:00:00.123Z",
  "request_id": "01J9XK...",
  "decision": "block",
  "stage": "onnx_injection",
  "reason": "ONNX injection classifier score 0.97 >= threshold 0.85",
  "code": "prompt_injection",
  "score": 0.97,
  "model": "gpt-4o",
  "provider": "openai",
  "message_count": 2,
  "pii_entities_found": [],
  "latency_pipeline_ms": 4.8,
  "latency_total_ms": 4.9
}
```

When a stage errored and failed open (`on_error = "allow"`), the record also
has `"failed_open_stages": ["toxicity"]`: the request went upstream without
that stage's check. The field is omitted when every stage ran normally. See
also the `guardrail_pipeline_errors_total` metric.

When an ONNX stage's wait queue was full and the stage fails open, the record
has `"skipped_queue_full_stages": ["toxicity"]` (omitted when empty; see
`guardrail_stage_queue_full_total`). A request turned away with `503
overloaded` gets a record with `"decision": "reject"` and `"code":
"overloaded"`: by a fail-closed stage's full queue, the full record above
with `"stage"` naming it; by `server.max_concurrent_requests`, before its
body is read, a short one with only `timestamp`, `request_id`, `decision`,
`code` and `"limit": "proxy"`.

## Validation errors

`guardrail validate --config guardrail.toml` (and `ConfigHandle::load`) run
the checks in
[`guardrail-config/src/validate.rs`](../crates/guardrail-config/src/validate.rs),
including:

- `server.host`/`server.port` combined must parse as a `SocketAddr`.
- `server.max_body_size_bytes` must be `> 0`.
- `upstream.url` must start with `http://` or `https://`.
- `upstream.timeout_secs` must be `> 0`.
- `auth.require_key = true` requires a non-empty `auth.keys` list; each key must be non-blank.
- `pipeline.request_stages` / `response_stages` entries must be recognized stage IDs.
- `stages.pii_redactor.entities` must be non-empty (if enabled) and contain only recognized entity names.
- `stages.onnx_injection` / `stages.toxicity`, if enabled: `model_path` (if set) must exist on disk, and `threshold` must be in `[0.0, 1.0]`.
- `stages.toxicity.scan_roles`, if the stage is enabled, must be non-empty and contain only `system`, `user`, `assistant` or `tool`.
- Each `policy.rules[i].name` must be non-empty.
- Each policy rule's `when` table must set at least one condition field, and
  `always = true` can't be combined with another condition.
- No policy rule may set `then.action = "redact"` (not implemented).
- `observability.log_level` must be one of the five valid levels.
- `observability.log_format` must be `"pretty"` or `"json"`.
- `observability.otlp_endpoint`, if non-empty, must start with `http://`, `https://`, or `grpc://`.
- `observability.audit_log`, if enabled, requires a non-empty `path` and `max_size_mb > 0`.

All errors are collected and reported together (not just the first one).

## Environment variable overrides

Applied after the TOML file is parsed, before validation:

| Variable | Overrides |
|----------|-----------|
| `GUARDRAIL_UPSTREAM` | `upstream.url` |
| `GUARDRAIL_PORT` | `server.port` |
| `GUARDRAIL_LOG_LEVEL` | `observability.log_level` |
| `GUARDRAIL_OTLP_ENDPOINT` | `observability.otlp_endpoint` |

Empty or unparseable values are silently ignored (the TOML value is kept).

## Hot reload

Send `SIGHUP` to the running process (Unix only) to reload the configuration
file without dropping connections — see [`docs/architecture.md`](architecture.md#hot-reload).

A reload applies everything except these, which are read once at startup:
`server.host`, `server.port`, `server.workers`,
`server.max_concurrent_requests`, `upstream.connect_timeout_secs` and every
key under `[observability]`. If any of them changed, the reload logs a
warning naming them; restart to apply them.

**ONNX models on reload.** A reload keeps an ONNX stage's loaded model when
its `model_path`, `tokenizer_path` and the `[onnx]` pool settings are
unchanged: changing a threshold, `action`, `max_windows`, `on_oversize`,
`max_queued_requests` or `on_error` costs no extra memory. Changing any of
the others loads the model again while the old copy still serves requests
in flight, so memory briefly holds both. Measured on 2 CPUs with both
stages and one session each ([benchmarks](benchmarks.md#memory-during-a-reload)):
1.64 GB before, 4.53 GB at the peak when `sessions` went from 1 to 2.
Leave room for that, or restart instead.

### Several instances

Each instance is independent; nothing is shared between them.
`server.max_concurrent_requests`, the ONNX queues (`max_queued_requests`),
`/metrics` and `SIGHUP` reloads all apply per instance, so the limits for a
deployment are the per-instance values times the number of instances.
Give each instance its own `observability.audit_log.path`: two processes
rotating the same file lose records.
