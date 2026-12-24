# Threat Model

`guardrail-rs` addresses threats at the boundary between a **caller**
(your application) and an **upstream LLM provider** (OpenAI, Anthropic, etc.).
This document describes what guardrail-rs is designed to address, its explicit
trust assumptions, and the threats it does **not** address.

guardrail-rs is one extra layer in front of an LLM provider, not a
verified security control. "In scope" below means a threat the project has mitigations for, not
that those mitigations are effective. Prompt-injection detection is measured
on public labelled data (see [`eval/`](../eval/README.md)), and the pattern
rules catch few of those attacks. PII redaction is measured the same way
([`eval/RESULTS-pii.md`](../eval/RESULTS-pii.md)).
Stages also fail open by default (see
[Fail-open by default](#fail-open-by-default-pipelineon_error--allow)).

## Trust boundaries

```text
[Caller / Application]
        │  HTTP (can be untrusted)
        ▼
┌─────────────────────────────┐
│       guardrail-rs           │  ← trust boundary
│                              │
│  regex_injection             │
│  onnx_injection (optional)   │
│  pii_redactor                │
│  toxicity (optional)         │
│  policy_engine               │
└──────────────┬───────────────┘
               │  HTTPS (TLS to upstream)
               ▼
      [Upstream LLM Provider]
```

## In scope: what guardrail-rs is designed to address

### 1. Prompt injection (request side)

**Threat:** An end-user or attacker crafts a message that overrides the
application's system prompt, coercing the model into performing unintended
actions — leaking secrets, bypassing filters, role-playing as an unconstrained
persona.

**Mitigations:**

- `RegexInjectionScanner` (on by default) — single-pass `RegexSet` over 37
  bundled patterns covering jailbreak templates, system-prompt extraction,
  delimiter-injection, and capability-elicitation attempts. It matches the
  phrasings it was written for and little else. On
  jackhhao/jailbreak-classification, which the template rules were
  developed on, it catches 289 of 666 jailbreaks (43%); on
  [deepset/prompt-injections](https://huggingface.co/datasets/deepset/prompt-injections),
  6 of 263 (2.3%), and none of the 60 in its held-out test split. It flags
  none of either dataset's benign prompts ([results](../eval/RESULTS.md)).
- Text normalization before the rules (`guardrail_classifiers::normalize`).
  Text with non-ASCII characters is also matched after full-width,
  mathematical and other compatibility forms become plain letters, accents
  and invisible characters (zero-width spaces and joiners, soft hyphens,
  bidirectional controls, tag characters) are removed, and Cyrillic or
  Greek look-alike letters become Latin ones. With every injection in the
  evaluation sets disguised in one of those seven ways, the rules catch
  as many as without the disguise; without normalization they caught none
  ([disguised injections](../eval/RESULTS.md#disguised-injections)). It
  does not undo spaces or punctuation between letters, leetspeak,
  misspellings, other languages or paraphrase, and the look-alike table
  covers Cyrillic and Greek only.
- `OnnxInjectionClassifier` (optional, `onnx` feature) — DeBERTa-based
  classifier for paraphrased attempts the patterns miss. On the same
  dataset, at the default threshold, it catches 106 of 263 injections
  (40.3%) and flags 3 of 399 benign prompts (0.8%)
  ([details](benchmarks.md#detection)).
- A caller whose request is blocked is told "Prompt injection detected."
  The rule that matched, or the model's score, is in the log and the audit
  record, under the same request ID. The log has it at `info`: with
  `log_level = "warn"` or `"error"`, turn on
  `[observability.audit_log]` to keep it.

**Residual risk:** Highly novel injection techniques (new jailbreak styles,
obfuscation that normalization doesn't undo, such as spaced letters or
leetspeak, translation, multi-turn attacks across separate requests) may
evade both layers. The ONNX stages see the text as sent, not the normalized
copy. Defense-in-depth at the application layer — careful system
prompt design, output validation, tool sandboxing — remains essential.

### 2. PII leakage (request side)

**Threat:** A user (intentionally or accidentally) pastes personally
identifiable information — email addresses, phone numbers, credit card
numbers, SSNs, API keys — into a prompt. This PII is sent to an external
provider, creating a data-governance and compliance risk.

**Mitigations:**

- `PiiRedactor` (always on by default) — regex-based detection of 7 entity
  types (email, phone, credit_card with Luhn validation, SSN, IP address,
  API key patterns, AWS access key IDs). Replaces matched spans with typed
  placeholders (`[EMAIL]`, `[PHONE]`, etc.) before forwarding.
- `redact_responses = true` (opt-in) — redacts PII the model may have
  echoed back from retrieved documents or training data, in complete JSON
  responses and, incrementally, in streamed (`stream: true`) responses.

**Residual risk:**

- Regex-only approach cannot detect names, addresses, or organization names.
  The `onnx-pii` Cargo feature is reserved for NER-based detection but is
  not implemented and has no effect.
- Measured on a labelled dataset
  ([`eval/RESULTS-pii.md`](../eval/RESULTS-pii.md)): about half of API
  keys get through (48% removed). A key is only recognised by a known
  prefix (`sk-`, `ghp_`, `Bearer`) or a phrase naming it right before it
  ("API key", `api_key=`, "client secret is"); a bare random token, such as
  a UUID, is not, because it can't be told apart from other IDs. About 11%
  of international phone numbers get through too, including 8-digit local
  ones (`6609-3827`), numbers with a country code but no `+`
  (`919876543210`) and ten digits together that start with 1, which look too
  much like other IDs to match safely.
- The phone pattern also replaces other numbers in phone-like formats,
  mostly other identifiers (fax and account numbers), labelled `[PHONE]`.
  On the same dataset 43% of its matches were labelled phone numbers. It
  leaves digits inside a longer number or a hex string alone, and ten
  digits together that start with 1, such as a Unix timestamp. Other
  ten-digit IDs are still replaced, and so are ten decimal places
  (`37.4219983123`). In tool-call arguments that leaves invalid JSON, as the
  placeholder is not in quotes.
- Response redaction is off by default.
- Responses that response redaction can't inspect (body not valid JSON,
  content type other than JSON or SSE) are forwarded unredacted. They are
  counted in `guardrail_response_redaction_skipped_total{reason}`; alert on
  it. Compressed bodies are decoded first, and an encoding the proxy can't
  decode is refused with `502`.
- In streamed responses, only text deltas are scanned, as in complete
  responses: tool-call arguments are not. A run of more than 8 KB without
  whitespace is released without waiting for a word boundary, so a PII value
  straddling that point could be missed. Deployments that need redaction
  applied to complete responses only can set
  `stages.pii_redactor.streaming_responses = "reject"`. See
  [`architecture.md`](architecture.md#streaming-responses).
- Luhn validation reduces false positives for credit card numbers, but cannot
  catch all edge cases of arbitrary numeric strings.
- Card numbers, SSNs and IP addresses are recognized in ASCII digits only,
  not in other scripts' digits (`١٢٣-٤٥-٦٧٨٩`) or full-width ones.
- Redaction is one-way: the original value is not stored and cannot be
  recovered from the audit log (by design, per our privacy model).

### 3. Toxic content (request side)

**Threat:** Users submitting hate speech, harassment, self-harm, or other
harmful content to the LLM, using it as a relay or amplifier.

**Mitigations:**

- `ToxicityClassifier` (optional, `onnx` feature) — unbiased-toxic-roberta
  classifier with configurable threshold (default 0.90). On the wiki_toxic
  test split it flagged 76.5% of toxic comments and 4.6% of non-toxic ones
  ([benchmarks](benchmarks.md#detection)): with `action = "block"`, about
  one ordinary message in 22 of that kind would be refused. Measure it on
  your own traffic, or start with `action = "log_only"`.

**Residual risk:** A higher threshold reduces false positives but increases
false negatives for borderline content. Creative writing, fiction, and academic
discussion of sensitive topics may require a per-deployment threshold tuning.

### 4. Policy violations (configurable rules)

**Threat:** Use-case-specific risks not covered by the generic classifiers —
e.g. competitor mentions in a corporate deployment, requests exceeding token
budgets, or missing required system prompts.

**Mitigations:**

- `PolicyEngine` — user-defined rules evaluated last in the pipeline.
  Conditions: `content_contains`, `system_prompt_absent`,
  `token_count_exceeds`, `always`. See `docs/policy-rules.md`.

### 5. API key exposure in prompts

**Threat:** A developer accidentally embeds an API key or secret token in a
prompt during testing.

**Mitigations:**

- PII redactor covers OpenAI (`sk-*`), Anthropic (`sk-ant-*`), GitHub
  (`ghp_*`, `gho_*`, `ghs_*`), and AWS access keys (`AKIA*`). `Bearer`
  tokens of ≥ 20 characters are also redacted.

**Residual risk:** Custom/proprietary token formats not matching the bundled
patterns are not detected. Add a `custom_rules_path` with targeted regexes for
your environment's secret formats.

---

### 6. Unauthorized callers (optional, `[auth]`)

**Threat:** Any process that can reach the proxy's listen address can send
requests through it (and, if `require_key` is off, on to the upstream
provider using whatever credentials the caller supplies).

**Mitigations:**

- `[auth] require_key = true` + `keys = [...]` — every request to a proxy
  endpoint must present a matching key in the `X-Guardrail-Key` header or is
  rejected with HTTP 401 before the pipeline runs and before the upstream is
  contacted. `/healthz` and `/metrics` are exempt so monitoring keeps working
  without a key. `X-Guardrail-Key` is stripped before forwarding upstream —
  the LLM provider never sees it.

**Residual risk:** this is a simple shared-secret check, not OAuth/JWT/mTLS.
Keys are compared in constant time (`subtle::ConstantTimeEq`, checking every
configured key), so response timing doesn't reveal how much of a guess was
right or which key matched. A key's *length* can still be inferred, so use
long random keys. There is no key
revocation list or expiry; rotating a compromised key requires editing
`auth.keys` and reloading (SIGHUP) or restarting. For internet-facing
deployments, pair this with a proper API gateway or WAF.

## Out of scope: what guardrail-rs does NOT protect against

### Response-side injection / indirect prompt injection

Most tool results and tool-call arguments in the request history are scanned,
because they are the main route for indirect injection: every stage that
scans all messages (regex injection, PII, policy) sees them, and
`onnx_injection` scores user messages and tool results (OpenAI `tool`
messages; Anthropic `tool_result` blocks, which sit in user messages).
The module documentation of
[`translate`](../crates/guardrail-proxy/src/translate.rs) lists every
field that is scanned. Item and block types it doesn't list are forwarded
unscanned: for example Anthropic's `mcp_tool_result` and
`web_fetch_tool_result`, and the Responses API's `file_search_call` and
`code_interpreter_call`. So are numbers in an Anthropic `tool_use` input,
tool definitions (`tools`), `user` and `metadata`.
Content the upstream fetches itself (server-side tools, web search,
retrieval) is not inspected when it is fetched, only if the client sends it
back in one of the scanned fields. The model's output is not inspected
either, apart from PII redaction with `redact_responses = true`. Mitigate with careful tool design and output
validation at the application layer.

### Multi-turn context injection

Guardrail-rs evaluates each HTTP request independently. A multi-turn attack
that spreads across separate requests (each individually appearing benign) is
not detected. Application-level conversation state analysis is required.

### Data exfiltration via model outputs

The model's response may leak data that was present in the system prompt or
retrieved context — guardrail-rs only redacts PII patterns in the structured
response JSON fields it understands. Semantic data exfiltration (the model
paraphrasing a secret rather than quoting it verbatim) is not detected.

### Upstream provider compromise

guardrail-rs trusts the upstream LLM provider (OpenAI, Anthropic, etc.) to
return honest responses. If the provider is compromised or the TLS connection
is intercepted, guardrail-rs provides no protection.

### Denial of service (resource exhaustion)

`server.max_body_size_bytes` (default 10 MiB) is enforced while the body is
read. Reading stops once the limit is passed, and a declared
`Content-Length` over the limit is rejected before anything is read, so a
client can't make the proxy buffer more than that per request.
`upstream.timeout_secs` bounds the wait for the provider. The ONNX stages are
the most expensive part per request (tens to hundreds of ms per inference on
CPU; see [`benchmarks.md`](benchmarks.md#onnx-classifiers-measured-and-far-over-target)).
They score at most `max_windows` windows of 512 tokens (16 by default) and
block longer input with `input_too_long_for_classifier` unless
`on_oversize = "allow"`. These are basic limits: guardrail-rs is not designed to defend against
volumetric DoS, and there is no per-client rate limiting. Each request's
body is held in memory while it is scanned, so memory grows with the number
of requests in flight: each request with a 10 MiB body holds about
41 MiB at the first peak and 5–5.5 times its body over repeated waves
([benchmarks](benchmarks.md#memory-per-request-in-flight)).
`server.max_concurrent_requests` caps the requests in flight (16 by
default, under 1 GB at 10 MiB bodies): over it, a request gets `503` with
`Retry-After` before its body is read, and the rejection is counted and
audited. A reverse proxy or WAF in front of
guardrail-rs is still recommended in public deployments, for per-client
limits.

#### Long input to the ONNX stages

The most expensive request a client can send is one just under the
`max_windows` limit. Each window is one inference on one session. Measured
on an 8-core machine with `max_windows = 16` and the automatic pool, 4
sessions per stage, at `intra_threads = 2` (the default) and, in brackets,
1 (the default before 0.4.0) ([benchmarks](benchmarks.md#long-input)):

- 16 windows is 6,272 tokens, about 38 KB of plain English. One such
  request takes 11.7 s (21 s) of an `onnx_injection` session, then 7.6 s
  (15 s) of a `toxicity` session.
- The stages score long input one window at a time. After each window the
  request gives its session up and queues again, behind the requests that
  arrived meanwhile, so a short request waits for windows already being
  scored, not for whole long inputs. With 4 such requests kept in flight
  (each sent again as soon as it was answered), all 4 `onnx_injection`
  sessions stayed busy and each long request took 27–29 s. A 1 KB
  request sent alongside them took 0.8–1.0 s at the median and 1.8–1.9 s
  at p99, and about 2 s with 4 sent at a time; with the stage otherwise
  idle it takes 0.18 s
  ([benchmarks](benchmarks.md#short-requests-alongside-long-input)).
- Until this release a request kept its session for all of its windows.
  The same 1 KB requests then took 2.5 s at the median and 36 s at p99,
  and 25 s with 4 sent at a time: a client that kept 4 long requests in
  flight stalled the stage for everyone.
- Long input still takes capacity. The pool scores the same number of
  windows per second, now shared between everyone, so every request is
  slower while long ones are running. On a smaller machine the pool is
  smaller, and fewer requests are needed for the same effect.
- `pipeline.stage_timeout_ms` is `0` (no limit) by default, so the waiting
  requests wait as long as it takes.

A stage timeout stops a request between windows: the window being scored
runs to its end in the background, and no further windows of that request
are scored. What it bounds is how long requests wait.
They time out and are handled by the stage's `on_error`, and with the
default `"allow"` that means **forwarded without the check**. With a
timeout, set `on_error = "block"` on the ONNX stages, so that they answer
`403 stage_error` instead. That turns a stall into quick errors for
everyone else; it doesn't give the capacity back.

**Lowering `max_windows` doesn't help.** The cost is per window, about the
same whatever the limit. With 4 such requests at once on 4 sessions, at
`intra_threads = 1`:

| `max_windows` | longest input scored | `onnx_injection` | `toxicity` |
|---:|---|---:|---:|
| 16 (default) | 6,272 tokens, about 38 KB | 31 s | 19 s |
| 8 | 3,200 tokens, about 19 KB | 15.5 s | 9.4 s |
| 4 | 1,664 tokens, about 10 KB | 7.6 s | 4.5 s |

A lower limit shortens how long one request holds a session, but a client
keeps the pool just as busy with twice as many requests of half the size,
for the same bytes per second. Meanwhile every legitimate request between
the new limit and the old one is refused: at `max_windows = 8`, input of
3,200–6,272 tokens gets `403 input_too_long_for_classifier` (or skips the
check with `on_oversize = "allow"`). The default stays at 16.

**Each pool has a bounded queue.** `max_queued_requests` (4 by default)
caps the requests waiting for a session in each ONNX stage. A request that
finds the queue full is handled by the stage's `on_error`. With the
default `"allow"`, **the stage is skipped for that request**, so under load
the ML checks can be bypassed; `guardrail_stage_queue_full_total{outcome="skipped"}`
and the audit field `skipped_queue_full_stages` show when that happens.
With `on_error = "block"` the request gets `503 overloaded` with
`Retry-After` instead. The queue counts requests, not windows. A long
input waiting for its next window counts as waiting too, so a stage holds
at most one request per session plus `max_queued_requests`, whatever their
length.

Input over the limit is resolved by `on_oversize` without running the
model, and without taking a session. It is tokenized first, and never
further than could fit the limit: 32 bytes for each token the limit covers,
196 KiB at `max_windows = 16`, where text runs at 2–8 bytes per token.
Longer input whose first 196 KiB fit within the limit is oversize as well:
it takes more than 32 bytes per token, which some input does (below), and
measuring all of it would cost what the limit is there to bound. It is
counted in `guardrail_stage_oversize_total` with `reason="unmeasured"`
(`"over_limit"` otherwise). So turning away a large input costs about as
much as a small one. Up to 0.3.1 the stages tokenized all of the input,
and nothing bounded how many requests did that at once. Through the proxy
with both stages, at the default body limit of 10 MiB, 3 runs (16 at once:
one run):

| 10 MiB messages at once | 0.3.1: `403` after | 0.3.1: peak memory rise | now: `403` after | now: peak memory rise |
|---:|---:|---:|---:|---:|
| 1 | 3.4–3.5 s | 0.8 GB | 0.11–0.13 s | 50 MB |
| 4 | 3.8–4.5 s | 2.5 GB | 0.11–0.19 s | 0.25 GB |
| 8 | 5.5–6.7 s | 3.9 GB | 0.16–0.21 s | 0.43 GB |
| 16 | not recorded | 11.9 GB | 0.30–0.40 s | 1.1 GB |

0.3.1 locked its one session per window, after tokenizing, so other
requests were held up little (a short request sent alongside took
0.55–0.78 s, 1.4 s next to 16, against about 0.55 s alone), but a few dozen
such requests at once could run the proxy out of memory. Images and base64
documents in a request are not tokenized by either stage.

Input built to take few tokens per byte, as 4 MiB bodies (3 runs):

| 4 MiB of | bytes per token, `onnx_injection` / `toxicity` | `403` after, both stages | `toxicity` alone |
|---|---|---:|---:|
| `-` or `=` | 1 / 64 | 0.12–0.17 s | 0.08–0.13 s |
| spaces | no tokens / 1 | 0.02–0.03 s | 0.12–0.13 s |
| newlines | no tokens / 2 | 0.03 s | 0.10 s |
| U+E000 (private use) | 2 tokens in all / 1.5 | 0.03 s | 0.09–0.11 s |
| `ÃÂ` (mojibake) | 4 / 128 | 0.05–0.06 s | 0.06–0.07 s |

The DeBERTa tokenizer drops whitespace and fuses a run of unknown
characters into one token; the RoBERTa one has single tokens for 64 dashes
and for 32 `ÃÂ` pairs (its longest, 128 bytes). Peak memory rose by at most
83 MiB for one request and 153 MiB for 4 at once. A short request sent
alongside 4 of them was answered in under 0.1 s. (Before the PII patterns
were fixed, below, `toxicity` alone took 0.8–1 s on U+E000 and mojibake:
that was the PII redactor, which runs before it.)

#### Non-ASCII text in the regex stages

Up to 0.3.1, the PII patterns for card numbers, SSNs, IP addresses and AWS
keys used Unicode word boundaries (`\b`). The `regex` crate can't search
those with its fast engine (a lazy DFA) once the text contains a single
non-ASCII character, and falls back to one about 100 times slower: about
0.2 s per MiB, against 2 ms per MiB for English text. `pii_redactor` is on
by default and runs on the proxy's async worker threads, so enough large
non-English requests at once occupy every worker. With the default
configuration and 10 MiB messages, 3 runs:

| 10 MiB messages at once, of | 0.3.1: time per request | 0.3.1: longest `GET /healthz` | now: time per request | now: longest `GET /healthz` |
|---|---:|---:|---:|---:|
| English text, 32 | 0.34–0.63 s | 91–105 ms | 0.37–0.58 s | 16–82 ms |
| Chinese text, 8 | 2.9–3.1 s | 1 ms | 0.16–0.21 s | 1 ms |
| Chinese text, 16 | 4.8–5.3 s | 4.6–4.8 s | 0.27–0.35 s | 67–80 ms |
| Chinese text, 32 | 5.0–11.9 s | 4.8–5.0 s | 0.39–0.61 s | 79–199 ms |
| U+E000, 32 | 4.8–11.1 s | 4.4–5.0 s | 0.38–0.59 s | 63–193 ms |

A request the regex stage blocks, sent alongside, waited as long as
`/healthz`. The stall starts when the slow requests in flight reach the
number of worker threads, one per CPU by default (`server.workers`): the table
is on 16 CPUs, where 8 at once didn't stall and 16 did. With the proxy
restricted to 2 CPUs, one 10 MiB Chinese message took 2.3–2.4 s and
`/healthz` stayed at 1 ms; two at once stalled `/healthz` for 2.2 s, and
four for 2.3–3.1 s (now: under 0.05 s). The patterns now use ASCII word boundaries (`(?-u:\b)`) and
ASCII digits, and a test checks that every bundled PII pattern and
injection rule can be searched by the lazy DFA. The same applies to custom
`regex_injection` rules: one rule with a Unicode `\b` made the whole rule
set scan non-ASCII text about 100 times slower. Such rules are now refused
at startup, on reload and by `guardrail validate`; write `(?-u:\b)`.

Normalizing text before the injection rules adds work for non-ASCII
text: on 1 MiB of text, the stage took 5 ms for Japanese, 4 ms for Korean
and 6 ms for Russian (2 ms before), where normalization leaves the words as
they are, and 11–12 ms for French and full-width text (2–3 ms before),
which it rewrites and matches a second time. English text is matched once,
as before (3.3 ms). At those rates, a request at the default 10 MiB body
limit would take about 0.12 s of one worker thread in this stage
(extrapolated, not measured at that size;
[benchmarks](benchmarks.md#injection-rules-on-non-english-text)).

Memory still grows with the requests in flight, whatever their text:
about 0.45 GB for 8 of these, 0.9 GB for 16 and 1.5 GB for 32.

For a deployment that accepts traffic it doesn't trust:

1. **Limit requests in the proxy and in front of it.**
   `server.max_concurrent_requests` caps the requests in flight and body
   memory, and `max_queued_requests` the wait in front of each ONNX stage;
   set `on_error = "block"` on the ONNX stages if a check must never be
   skipped under load. A per-client limit on concurrent
   requests or request rate at a reverse proxy is what keeps one client
   from taking all of those places. A request size limit there, or a
   lower `server.max_body_size_bytes`, caps what one request can carry; a
   body also includes the conversation history and JSON, so it is a coarse
   bound.
2. **Set `pipeline.stage_timeout_ms` with `on_error = "block"`** on both
   ONNX stages, so that requests stuck behind long ones are rejected rather
   than kept waiting or let through.

The timeout applies to each stage, and it has to cover the longest input
you accept at your load, or that input is rejected too. A 16-window
request took 27–29 s in `onnx_injection` with all 4 sessions busy on
long input, on that machine; measure yours with the `onnx_concurrency`
benchmark (`GUARDRAIL_BENCH_WINDOWS`, `GUARDRAIL_BENCH_BACKGROUND`):

```toml
[pipeline]
stage_timeout_ms = 40000

[stages.onnx_injection]
on_error = "block"

[stages.toxicity]
on_error = "block"
```

More `intra_threads` also shortens a long request (16 windows in
`onnx_injection`: 21 s with 1 thread, 11.7 s with 2, 9.5 s with 4), at the
cost of throughput per core; see [`configuration.md`](configuration.md#onnx).

---

## Security properties

### Fail-open by default (`pipeline.on_error = "allow"`)

If a stage returns an error while handling a request (for example, ONNX
inference fails), the request continues as if that stage had allowed it, so
it reaches the upstream without that stage's check. This is a risk: an
erroring stage provides no protection for that request. The default keeps
traffic flowing when a stage fails, at the cost of that coverage. Set
`pipeline.on_error = "block"` to fail closed for every stage, or set
`on_error = "block"` on an individual ONNX stage to fail closed only for
that stage. Fail-closed errors are returned as `403` with code
`stage_error`.

Keeping this default for 1.0 is a recorded decision (README, "Where this
is going"): guardrail-rs is an extra layer, and a broken check shouldn't
take the application down. Fail-open is only a defensible default if you
can see it happening. Every
stage error increments
`guardrail_pipeline_errors_total{stage, outcome="allowed"|"blocked"}`, and
the request's audit record lists the stages that failed open in
`failed_open_stages`. [`contrib/prometheus-alerts.yml`](../contrib/prometheus-alerts.yml)
has an example alert that fires on any fail-open in the last 5 minutes.

### No raw content in the audit log

Audit records carry only metadata (request ID, model, decision, entity types
found, latency); the record type has no field for message content. The
`PiiRedactor` runs before the audit event is emitted, so the redacted text is
not recorded either.

`audit_log_excludes_message_content_and_api_keys`
in [`crates/guardrail-test-suite/tests/audit_log_content.rs`](../crates/guardrail-test-suite/tests/audit_log_content.rs)
asserts that the NDJSON audit log contains no message text, PII values,
upstream response text or API key, for four non-streaming
`POST /v1/chat/completions` requests with the default stages: one allowed,
one redacted, one blocked, and one turned away with `503 overloaded` by
`server.max_concurrent_requests`. The record for a request turned away by
a full ONNX stage queue is checked by a unit test in `audit.rs`. The
following are not covered by that test, so for them this holds by design
only:

- other routes, and streamed requests and responses, including the
  `redact_responses` path;
- error and fail-open paths, such as an upstream failure, a stage that
  errored and was skipped, or a stage skipped because its queue was full;
- the optional ONNX stages;
- the application log on stderr (`tracing` output), `/metrics`, and OTLP
  traces.

### Immutable pipeline per request

Each in-flight request holds a snapshot `Arc<Pipeline>` taken at request
arrival. Hot-reloads (SIGHUP) swap in a new pipeline atomically; in-flight
requests are never affected by configuration changes mid-flight.

### No outbound connections from classifiers

The regex and ONNX classifiers make no network calls — they are entirely
in-process. Only the `guardrail.upstream.forward` step makes an outbound
connection, and only to the configured `upstream_url`.

---

## Reporting vulnerabilities

See [`SECURITY.md`](../SECURITY.md) for the responsible disclosure process.
In particular, **bypass techniques for the injection or PII detectors** are
in-scope security reports even if the underlying patterns are publicly known,
because effective detection coverage is a security guarantee of this project.
