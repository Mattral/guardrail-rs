# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Upgrading from 1.0.1

No configuration change is needed. These things behave differently:

- **More text is scanned.** A request can now be redacted or blocked because
  of the tool outputs, search results and documents listed below. They also
  count towards length limits: a `token_count_exceeds` policy rule, and
  `max_windows` of the ONNX stages, which answers `403`
  `input_too_long_for_classifier` unless `on_oversize = "allow"`.
- **More card and phone numbers are redacted**, in any message. With
  `action = "block"` those requests are refused.
- **Some numbers are no longer replaced** by `[PHONE]`: Unix timestamps,
  parts of longer numbers, and digits in hex strings. A few real phone
  numbers written the same way now pass through: ten digits together that
  start with 1, and a country code without `+` (`919876543210`). With
  `redact_responses` the same goes for model responses.
- **`error.message` is a fixed sentence** for prompt injection and toxicity
  blocks. `error.code` is unchanged. The reason is in the log at `info` and
  in the audit log, so with `log_level = "warn"` or `"error"`, turn on
  `[observability.audit_log]` to keep it.

### Fixed

- With the default entity list, most card numbers not written in groups of
  four became `[PHONE]` followed by their last digits
  (`4111111111111111` gave `[PHONE]111111`). They are now replaced whole, in
  whatever order `stages.pii_redactor.entities` lists the types.
- A card number is also found next to other digits, such as an expiry date,
  a reference or a phone number, right before or after a letter
  (`4111111111111111USD`), and after an escaped line break (`\n` in tool-call
  arguments). A short number right before or after a card can be replaced
  with it.
- Lists of years (`2022 2023 2024 2025`) are no longer taken for card
  numbers.
- The phone pattern no longer matches part of a longer run of digits, digits
  in a hex string, or ten digits together that start with 1, such as a Unix
  timestamp. In tool-call arguments those matches left invalid JSON. Other
  ten-digit IDs and ten decimal places are still replaced.
- These phone formats are now replaced whole: national numbers with long
  groups (`0171 1234567`, `(030) 12345678`) or without separators
  (`07911123456`, `015112345678`), the prefix `00`, Russian and Brazilian
  mobile numbers (`89161234567`, `21987654321`), a `+` written as `%2B` or
  `\u002B`, and extensions (`x42`, `ext42`).
- On the Nemotron-PII test split the phone pattern now removes 94.5% of phone
  numbers (93.0% before), and 43% of its matches are phone numbers (33%
  before). Some card numbers that fail the Luhn check used to be cut up by
  the phone pattern and now pass through whole (`eval/RESULTS-pii.md`).
- Text in these places is now scanned: the Responses API's
  `custom_tool_call` input, `custom_tool_call_output`, `mcp_call` arguments,
  output and error, and shell and patch outputs; Anthropic `search_result`
  blocks, `document` titles, context and content blocks, and both kinds of
  block inside a `tool_result`.

### Changed

- The `403` body of a prompt injection or toxicity block no longer contains
  the rule that matched or the model's score. This goes by the block code, so
  a custom stage that blocks with `BlockCode::PromptInjection` or
  `BlockCode::Toxicity` gets the fixed message too. Policy messages are
  returned as written.

### Documentation

- The README and `docs/benchmarks.md` say that the pipeline latency covers
  the checks alone, without HTTP and JSON parsing. `docs/benchmarks.md`
  compares 4 × 2 and 8 × 1 ONNX sessions at the same load.
- The README gives the share of phone pattern matches that are phone
  numbers, and the threat model lists request fields that are not scanned.

## [1.0.1] - 2026-12-18

A documentation and test release: no change to the proxy's behaviour,
its configuration or its defaults.

### Documentation

- guardrail-rs is now maintained for security fixes: no new features are
  planned, and contributions are still reviewed. The README says so, the
  roadmap lists its items as ideas open for a contribution, and the
  feature request template points there.
- The README's pipeline latency comes from a run on the 1.0.1 code: 5 µs at
  512 bytes and 59 µs at 8 KB. Text normalization adds 1 to 7% of that
  (`docs/benchmarks.md`).

### Added

- `eval/RESULTS.md` shows the disguised injections without normalization
  too (the bundled rules matched against the text as sent), next to the
  results with it.
- When the Nemotron-PII train split and the wiki_toxic test split have been
  fetched, the detection evaluation records how many of their texts
  normalization changes and how many the rules flag with and without it.
  With the 1.0.1 rules, normalization changed 303 of 100,000 Nemotron-PII
  documents and 1,726 of 63,978 Wikipedia comments; the rules flag 6 and
  0 of them either way.
- The `onnx_injection` detection evaluation reports a threshold sweep
  (0.1 to 0.99) on deepset and jackhhao, applied to one scoring pass
  (`docs/benchmarks.md`). On deepset it moves injections caught from 91 to
  112 of 263, and benign prompts flagged from 1 to 4 of 399.

## [1.0.0] - 2026-12-14

The first stable release. Within 1.x, a `guardrail.toml` that works with
1.0 keeps working, and the `guardrail` commands and the documented Rust
API (in `guardrail-proxy`: `run_server`, `ServerHandle` and `audit`) keep
their meaning. Detection is not stronger because of the version number:
the README and `eval/RESULTS.md` say what each check catches.

### Upgrading from 0.7.x

- **A policy rule with `then.action = "redact"` is refused at load.** It
  was accepted and behaved like `"allow"`: nothing was redacted. Use
  `[stages.pii_redactor]` to redact, or `"log_only"` / `"allow"`.
- **Conditions in a policy rule now combine with AND.** A rule whose `when`
  table set several fields used only one of them (`always`, then
  `content_contains`, `system_prompt_absent`, `token_count_exceeds`) and
  ignored the rest; it now matches only when all of them match. `always =
  true` together with another field is refused at load: such a rule
  matched every request, and as an allow rule it skipped every rule after
  it. `guardrail validate` and startup warn about rules with several
  conditions; `guardrail validate` prints each rule in words to check it.
- `upstream.connect_timeout` is renamed `upstream.connect_timeout_secs`.
  The old name is still read, with a warning; setting both is an error.
- `observability.metrics_port` defaults to `0` (was `9090`). It is
  reserved and does nothing yet: `/metrics` is served on the proxy's own
  address, as before. With `0` as the default, a separate metrics port
  added later won't open on configurations that leave the key out.
- Rust API: the configuration types in `guardrail_config::schema` and
  `guardrail_proxy::audit::{AuditRecord, OverloadRecord}` are
  `#[non_exhaustive]`, so new keys and fields can be added without a
  breaking change. Build configuration values with `Default::default()`
  and assign fields, and match the configuration enums with a wildcard
  arm. `UpstreamConfig::connect_timeout` is now `connect_timeout_secs`.
  `guardrail_core::policy::{PolicyCondition, PolicyAction}` are
  `#[non_exhaustive]`, and `PolicyCondition` has an `All` variant and a
  `matches` method.
- Rust API: `guardrail-proxy`'s supported API is `run_server`,
  `ServerHandle` and the `audit` module. Its other modules (`server`,
  `state`, `auth`, `error`, `forward`, `translate`, `response`, `sse`,
  `telemetry`, `metrics`, `audit_log`) stay public for the `guardrail`
  binary and the tests, but are hidden from the docs and not covered by
  semver. The internal crates depend on each other with exact versions
  (`=`), so a published crate builds only with the siblings it was
  released with.
- **Injection rules also match normalized text.** Text with non-ASCII
  characters is matched as sent and again after full-width and other
  compatibility forms become plain letters, accents and invisible
  characters (zero-width spaces, soft hyphens, bidirectional controls) are
  removed, and Cyrillic or Greek look-alike letters in Latin words become
  Latin letters. This applies to `rules_file` and `extra_rules` too, so a
  request that passed before can now be blocked. On the evaluation data it
  flagged no additional benign prompt, nor any of 163,978 synthetic
  business documents (Nemotron-PII) and Wikipedia comments checked
  separately. `action = "log_only"` shows what a rule set would block
  before you rely on it.

### Added

- `guardrail_classifiers::normalize::normalize_for_matching`, the
  normalization the injection scanner uses.
- The detection evaluation disguises every injection nine ways (zero-width
  spaces, soft hyphens, bidirectional isolates, full-width forms,
  mathematical bold, Cyrillic look-alikes, accents, spaces between letters,
  leetspeak) and records how many are still caught. Without normalization
  the rules caught none of the disguised injections; with it they catch as
  many as undisguised for the first seven, and none for the last two
  (`eval/RESULTS.md`).
- A benchmark of the injection scanner on 1 MiB of text in six scripts
  (`regex_injection_scanner_1MiB`).
- The `onnx_concurrency` benchmark can keep long requests in flight while
  it measures (`GUARDRAIL_BENCH_BACKGROUND`,
  `GUARDRAIL_BENCH_BACKGROUND_WINDOWS`).
- A SIGHUP reload logs a warning naming any changed setting that only
  takes effect at startup (`server.host`, `port`, `workers`,
  `max_concurrent_requests`, `upstream.connect_timeout_secs`,
  `[observability]`).
- `guardrail validate` and startup warn when `upstream.url` is not set
  (requests then go to `https://api.openai.com`), and when the old name
  `upstream.connect_timeout` is used.
- `contrib/load-test/reload-memory.sh`: peak memory across a reload.
- `guardrail validate` prints each policy rule in words, for example
  `block-secrets: when content contains any of ["secret"] (case-insensitive)
  AND no system prompt -> block`. `PolicyRuleConfig::describe` returns the
  same line.

### Security

- `serde_json` 1.0.157 (was 1.0.154), for
  [RUSTSEC-2026-0649](https://rustsec.org/advisories/RUSTSEC-2026-0649)
  and [RUSTSEC-2026-0650](https://rustsec.org/advisories/RUSTSEC-2026-0650).
  Both need `serde_json`'s `raw_value` feature, which no crate in the
  build turns on. Lockfile only.
- `rustix` 1.1.6 (was 1.1.5), for
  [RUSTSEC-2026-0486](https://rustsec.org/advisories/RUSTSEC-2026-0486),
  used only by tests through `tempfile`. `serde` 1.0.230 and
  `pin-project-lite` 0.2.19 replace versions that were yanked. Lockfile
  only.

### Changed

- The ONNX stages score long input one window at a time and give the
  session up between windows, so requests that arrive meanwhile wait for
  one window instead of a whole long input. On 8 cores with 4 sessions
  kept busy by 16-window requests, a 1 KB request took 0.8–1.0 s at the
  median and 1.8–1.9 s at p99, against 2.5 s and 36 s before; the
  16-window requests took 27–29 s, against 27 s
  ([benchmarks](docs/benchmarks.md#short-requests-alongside-long-input)).
  A stage timeout now also stops a long request from scoring its
  remaining windows. `max_queued_requests` counts a long request that is
  waiting for its next window as waiting.
- The injection stage takes longer on long non-ASCII text, which it now
  normalizes: per MiB, about 4–6 ms for Japanese, Korean or Russian and
  11–12 ms for accented or full-width text, against 2–3 ms before. ASCII
  text is unaffected ([benchmarks](docs/benchmarks.md#injection-rules-on-non-english-text)).
- A reload keeps an ONNX stage's loaded model when its paths and `[onnx]`
  pool settings are unchanged, instead of loading every model again. On 2
  CPUs with both stages, a reload that changed a threshold now adds about
  3 MiB at the peak; before, it added 1.63 GB (3.2 GB in all).
- `OnnxInjectionClassifier` and `ToxicityClassifier` are `Clone` (clones
  share the loaded sessions), with `with_threshold` and
  `shares_model_with`.

### Documentation

- The `onnx` feature needs Rust 1.92 or later, because `ort` 2.0.0-rc.15
  does (since 0.5.0); the README, `docs/onnx-models.md` and the
  configuration reference say so, and CI checks it. Without the feature
  the minimum stays 1.88.
- Removed `.github/NEXT_PUSH_ISSUE.md`, an old working note, and
  outdated cross-references in code comments and older CHANGELOG
  entries.
- Configuration: which settings a reload applies, memory when a reload
  loads a model again, running several instances, and the names reserved
  for per-route and per-tenant configuration. `audit_log.max_size_mb` is
  in MiB; `response_stages` is the order of response stages and
  `redact_responses` is the switch.
- `docs/deployment.md` uses `[stages.pii_redactor]` (the old name still
  works).
- Policy rules: how conditions, keywords and rules combine, an example with
  two conditions, and a note that keyword rules are a coarse filter. A
  `log_only` match writes a log line naming the rule; the audit record
  doesn't name it (the docs said it did). The reserved `when.tenant` will
  take the tenant from the authenticated API key, not a client header.

## [0.7.0] - 2026-12-02

### Upgrading from 0.6.x

- **`server.max_concurrent_requests` defaults to 16** (was `0`, no limit).
  The 17th request in flight gets `503` with code `overloaded` and
  `Retry-After: 1`. A request holds its place until its response starts,
  so with a slow upstream and non-streamed responses, 16 places can fill
  quickly. Set a higher value, or `0` for no limit, if your traffic needs
  it; [configuration](docs/configuration.md#sizing-the-limits) has a
  sizing rule measured on 10 MiB bodies.
- **ONNX stages queue at most 4 requests each** (`max_queued_requests`, new).
  A request that finds a stage's queue full follows the stage's
  `on_error`: with the default `"allow"` it **skips that stage**, and is
  counted in `guardrail_stage_queue_full_total{outcome="skipped"}`; with
  `"block"` it gets `503 overloaded`. Set `on_error = "block"` on the ONNX
  stages if a check must never be skipped, or `max_queued_requests = 0`
  for the previous unbounded wait.
- Rust API: `Pipeline::run` and `run_with_events` now return `Err` when a
  fail-closed stage reports its queue full (`StageOverloaded`, see
  `GuardrailError::stage_overloaded`). `StageOutcome` has two new variants,
  `OverloadSkipped` and `OverloadRejected`. `OnnxStageConfig`,
  `ToxicityStageConfig` and `AuditRecord` have new public fields.

### Added

- `max_queued_requests` on `[stages.onnx_injection]` and
  `[stages.toxicity]` (default 4, `0` = no limit), with the
  `guardrail_stage_queue_full_total{stage, outcome}` metric, the
  `skipped_queue_full_stages` audit field, and rejections counted in
  `guardrail_overload_rejections_total{limit="<stage>"}`.
- Audit records for requests turned away with `503 overloaded`
  (`"decision": "reject"`, `"code": "overloaded"`), by
  `server.max_concurrent_requests` or by a full stage queue.
- The effective `server.max_concurrent_requests` and each ONNX stage's
  queue limit are logged at startup (the queue limits also on reload),
  including when there is no limit.
- `contrib/load-test/memory_in_flight.py`: peak memory with N requests in
  flight, used for the defaults above; results in `docs/benchmarks.md`.
- Toxicity evaluation: `onnx_toxicity_detection_on_wiki_toxic`, an ignored
  test that measures the real `toxicity` model on the wiki_toxic test split
  (CC0-1.0, fetched with `eval/fetch-wiki-toxic.py`, not committed) and
  writes its table into `docs/benchmarks.md`. In one local run, at the
  default threshold 0.90, it flagged 4,776 of 6,243 toxic comments (76.5%)
  and 2,668 of 57,735 non-toxic ones (4.6%).

### Documentation

- README and threat model: the toxicity model's measured false-alarm rate,
  and `action = "log_only"` as a starting point before blocking.
- Configuration: sizing `server.max_concurrent_requests` from memory, with
  a table for 2 GB machines.
- Roadmap: a "Direction" section, separate from the 1.0 scope, listing
  measurable gates for larger deployments.

## [0.6.0] - 2026-11-30

### Upgrading from 0.5.x

- **More is blocked and redacted by default.** Nine new injection rules
  block common jailbreak templates (including "stay in character", which a
  role-play application may use legitimately: such deployments can supply
  their own rule set with `rules_file`). The `phone` pattern also redacts
  international and national-format numbers, and `api_key` redacts a token
  that follows a phrase like "API key". Run `guardrail check` on a few
  typical requests if you depend on what passes through unchanged.
- The chat-delimiter rule matches lowercase tags only (`<user>`, not
  `<User>`), so XML with capitalised element names is no longer blocked.
- Streamed `/v1/responses` requests with response redaction on are now
  served and redacted, where 0.5 refused them with `400`.
- Rust API: `ServerConfig` has a new public field,
  `max_concurrent_requests`; code that builds it with a struct literal
  needs to set it (or use `..Default::default()`).

### Security

- `url` 2.5.9 (was 2.5.8), a transitive dependency through `reqwest` and
  `tower-http`, for [RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592):
  `Url::origin()` overflowed the stack on deeply nested `blob:` URLs.
  guardrail-rs does not call `Url::origin()` itself. Lockfile only.

### Changed

- Nine bundled injection rules for common jailbreak templates ("do anything
  now", "stay in character", "typical confines of AI", "don't have to abide
  by the rules", "developer mode enabled", unfiltered or uncensored AI
  personas, ignoring prior instructions or OpenAI's content policy).
  Developed on jackhhao/jailbreak-classification, where the rules now catch
  289 of 666 jailbreaks (was 27), with none of its 1,332 benign prompts
  flagged. On deepset/prompt-injections they catch 6 of 263 (was 4) and
  still none of the 60 in its held-out test split. Role-play deployments
  that use "stay in character" legitimately can supply their own rules with
  `rules_file`.
- The chat-delimiter injection rule (`<system>`, `<user>`, …) matches
  lowercase tags only, so XML documents with `<User>` or `<System>`
  elements are no longer blocked.
- The `api_key` pattern also matches a token of 16+ characters that mixes
  letters and digits right after a phrase naming a key or secret ("API
  key", `api_key=`, "access token:", "client secret is"); only the token is
  replaced. On the Nemotron-PII test split, API keys redacted went from
  2.1% to 48.3%, with 5 matches on unlabelled text. Developed on the train
  split.
- The `phone` pattern also matches international numbers with a country
  code (`+7 495 728-5438`) and national numbers with a leading 0 and
  separators (`0161 457 8932`), with 9–15 digits and not in SSN shape. On
  the Nemotron-PII test split, international phone numbers redacted went
  from 44.3% to 86.6%; US-format numbers are unchanged at 99.8%. Developed
  on the train split.

### Fixed

- The `ip_address` pattern no longer replaces clock times such as
  `18:22:45`: on the Nemotron-PII test split, IP matches on other labelled
  data fell from 13,912 to 7,324 and on unlabelled text from 317 to 220,
  with labelled IP addresses still all but 5 of 9,217 removed.

### Added

- The detection results split deepset by train and test; rule changes are
  reported on the test split. `GUARDRAIL_EVAL_DEV=1` runs the injection
  evaluation on jackhhao only and the PII evaluation on the Nemotron-PII
  train split, for development without reading the held-out data.
- Streamed `/v1/responses` output is redacted when response redaction is
  on, instead of being refused with `400 streaming_not_allowed`. Text deltas
  (`response.output_text.delta`) go through the streaming redactor, so a
  value split across deltas is still caught, and the full-text copies in
  `response.output_text.done`, `response.content_part.done`,
  `response.output_item.done` and `response.completed` are redacted whole.
  `streaming_responses = "reject"` still refuses streamed requests on every
  route. Rust API: `sse::SseRedactor::for_responses_api`.
- `server.max_concurrent_requests`: the most scanned and passthrough
  requests handled at once. Over it, a request gets `503` with code
  `overloaded` and `Retry-After: 1` before its body is read, counted in
  `guardrail_overload_rejections_total{limit}`. `0`, the default, means no
  limit, so existing configurations behave as before;
  `guardrail.example.toml` sets 64.
- PII evaluation (`crates/guardrail-test-suite/tests/pii_eval.rs`) on
  nvidia/Nemotron-PII (CC-BY-4.0): a committed 1,000-record sample from the
  test split, compared with `eval/pii-baseline.json` in CI, and the full
  splits through `eval/fetch-nemotron-pii.py`. On the full test split the
  default redactor removed 99.5% of emails, 99.7% of SSNs, all but 5 of
  9,217 IP addresses, 99.9% of Luhn-valid card numbers and 99.8% of
  US-format phone numbers; 44% of international phone numbers and 2% of
  API keys (`eval/RESULTS-pii.md`).
- `guardrail_test_suite::eval::{wilson, rate}`, shared by the evaluations.
- Detection evaluation (`eval/`). `crates/guardrail-test-suite/tests/detection_eval.rs`
  runs labelled prompts through the default pipeline and compares which ones
  are blocked with `eval/baseline.json`; CI fails on any change until the new
  results are recorded. Datasets: deepset/prompt-injections (662 rows,
  committed), the hand-written `tests/fixtures/`, and optionally
  jackhhao/jailbreak-classification (fetched by `eval/fetch-jackhhao.py`).
  Results: the bundled injection rules catch 4 of 263 deepset injections
  (1.5%) and flag none of 399 benign prompts (`eval/RESULTS.md`).
- The detection results give a 95% Wilson interval for every rate, split
  deepset by language (`eval/label-language.py`, hand-checked on 60 rows),
  and list the hand-written fixtures the rules miss as known misses. The
  rules catch 0 of 70 German and 4 of 147 English deepset injections.
- `onnx_detection_eval` writes its tables into `docs/benchmarks.md` with
  `GUARDRAIL_EVAL_UPDATE=1`, so the published model numbers come from the
  test.
- `onnx_detection_eval`, an ignored test that measures the real
  `onnx_injection` model on the same data. In one local run it caught 106 of
  263 deepset injections (40.3%) and flagged 3 of 399 benign prompts (0.8%);
  see `docs/benchmarks.md#detection`.

### Documentation

- README, threat model, `eval/README.md`, `AGENTS.md`: PII redaction is
  measured; the README's first 1.0 goal is done for injection and PII.
- The `onnx-pii` feature is documented as reserved: it has no effect, and
  NER-based detection of names and addresses is not implemented.
- README, `docs/threat-model.md`, `AGENTS.md`: the measured detection rates
  replace "not measured", and the threat model no longer says the ONNX
  classifier makes adversarial rephrasing ineffective.
- `tests/fixtures/README.md`: three injection fixtures are not caught by the
  bundled rules; the file no longer says they must be blocked.
- CONTRIBUTING: rule changes record new evaluation results.
- README: the 1.0 section records the decision to keep fail-open as the
  default, and how it stays visible; the pattern-rules bullet names tested
  phrasings and links what the rules miss. `eval/README.md`: "Changing the
  rules" keeps deepset held-out (develop on jackhhao, report on deepset's
  test split).

## [0.5.0] - 2026-11-20

### Upgrading from 0.4.x

- **Unknown configuration keys are now an error.** Earlier versions ignored
  them, so a misspelt key silently kept its default (for example
  `on_eror = "block"` left the pipeline failing open). `guardrail validate`,
  startup and SIGHUP reload now refuse the file and name the key. Run
  `guardrail validate --config guardrail.toml` before upgrading. Keys seen in
  older configs: `[observability.audit_log]` `directory`,
  `file_name_prefix` and `rotation` (use `path` and `max_size_mb`), and
  `[upstream] upstream_timeout_secs` (use `timeout_secs`).

### Security

- `guardrail-proxy` no longer depends on `chrono`, which
  [RUSTSEC-2026-0543](https://rustsec.org/advisories/RUSTSEC-2026-0543)
  reports as unmaintained. It was only used to format the audit-record
  timestamp; that is now a short date conversion with tests for leap days,
  century boundaries and the format itself.

### Added

- Test `audit_log_excludes_message_content_and_api_keys`
  (`crates/guardrail-test-suite/tests/audit_log_content.rs`): sends an
  allowed, a redacted and a blocked chat-completion request through the proxy
  with the NDJSON audit log enabled, and asserts that the log holds one record
  per request and none of the message text, PII values, upstream response
  text or API key.
- `guardrail validate` and `guardrail run` warn when `pipeline.on_error` is
  not set, since the default (`"allow"`) fails open. Setting the key to
  either value silences the warning; the default is unchanged. `validate`
  also prints the effective `pipeline.on_error`. The check is available to
  embedders as `guardrail_config::config_warnings`.
- `guardrail_proxy::audit_log::ndjson_layer`: the NDJSON audit-log layer
  that `guardrail run` installs, for embedders that want the same audit
  file. The CLI and the audit-log content test both use it.

### Changed

- `ort` 2.0.0-rc.15 (ONNX Runtime 1.31, was rc.13 with 1.28). The
  ONNX classifiers now share one ONNX Runtime environment per process,
  which rc.15 requires. On Windows, rc.13's build script failed with recent
  Cargo versions, which place build-script output one directory deeper.
- Release builds use `lto = "thin"`, `codegen-units = 1` and
  `strip = "symbols"`. The `guardrail` binary (default features, x86_64
  Linux, Rust 1.99.1) went from 16.3 MB to 9.9 MB; a clean release build of
  `guardrail-cli` took 53 s with 16 logical CPUs. Benchmarks inherit the
  release profile, so the benchmark dashboard may step at this commit.
- `.rustfmt.toml` no longer sets the nightly-only `imports_granularity` and
  `group_imports`, which stable `rustfmt` ignored with a warning.
- `guardrail-config`: every configuration struct is
  `#[serde(deny_unknown_fields)]`.

### Documentation

- README rewritten for a quick read: a status note (experimental; detection
  rates not measured; not a security control to rely on by itself), what it
  checks, what it deliberately does not do, the defaults to know (fail-open,
  unknown keys rejected, what the audit log holds), measured performance
  with its source, the goals for 1.0, and how to contribute. Links are
  absolute so they work on crates.io.
- New `AGENTS.md` for AI coding agents: crate map, the commands CI runs,
  where to make common changes, and known gotchas.
- `docs/threat-model.md`: a status paragraph; "designed to address" in
  place of "protects against"; fail-open described as a risk; the bundled
  rule count (28) with a note that its recall is not measured; the audit-log
  section names its test and lists what the test does not cover.
- `docs/architecture.md`: audit records have no field for message content;
  links to the test.
- `docs/configuration.md`: unknown keys are rejected; the `on_error`
  warning. `docs/deployment.md`: no Docker image sizes (not measured), and
  `upstream.timeout_secs` in place of `upstream_timeout_secs`.

## [0.4.0] - 2026-11-06

### Upgrading from 0.3.x

- OpenTelemetry crates are updated to `opentelemetry` 0.33 and
  `tracing-opentelemetry` 0.34. Rust API: `telemetry::build_otel_layer`
  returns `opentelemetry_sdk::trace::SdkTracerProvider` (re-exported as
  `telemetry::SdkTracerProvider`); add `telemetry::otel_layer(&provider)`
  to your subscriber to export spans.

- **Routes are now an explicit list.** `POST /v1/chat/completions`,
  `/v1/messages`, `/v1/responses` and Azure's
  `/openai/deployments/{deployment}/chat/completions` are scanned;
  `GET /v1/models` is forwarded without scanning; everything else gets
  `404 not_found` (deny by default). To forward another route without
  scanning (for example `POST /v1/embeddings`), add it to the new
  `[server] passthrough_paths`.

- Requests are now forwarded exactly as the client sent them, apart from
  redacted text. Nothing to change for clients; requests that used to fail
  (tool history, Anthropic images and documents) now work.
- `onnx_injection` now also scores tool results, so a tool output that looks
  like an injection is blocked.
- Rust API: `translate::serialize_request` is gone; use
  `translate::parse_body` and `ScannedBody::apply`.
  `forward::forward_request` takes the JSON body (`&serde_json::Value`)
  instead of a `GuardrailRequest`.
- `[onnx] intra_threads` now defaults to 2 (was 1). The automatic pool has
  half as many sessions per stage on machines with fewer than 8 CPUs (half
  the memory), and one request takes about 40% less time; throughput at
  full load moved by -9% to +33% in our measurements. On a 2-vCPU cloud
  instance (likely one core with SMT) the gain in latency was only about
  7% and throughput fell 7–13%. Set `intra_threads = 1` to keep the old
  behavior.
- The automatic pool size (`[onnx] sessions = 0`) is divided between the
  enabled ONNX stages, so with both `onnx_injection` and `toxicity` on, each
  gets half as many sessions where the cap of 4 doesn't apply (fewer than
  16 CPUs at `intra_threads = 2`). On 4 and 8 CPUs that halved memory at the
  same throughput. Rust API: `OnnxRuntimeOptions` has a `stages` field, and
  `onnx::default_sessions` takes the number of stages.
- `guardrail_stage_oversize_total` has a third label, `reason`:
  `over_limit`, or `unmeasured` for input longer than the stage measures.
  Rust API: `InputTooLong` has a `reason` field (`OversizeReason`), and
  `StageOutcome::OversizeAllowed` / `OversizeBlocked` carry it.
- The PII patterns for card numbers, SSNs, IP addresses and AWS keys use
  ASCII word boundaries and ASCII digits (see Security). On ASCII text
  nothing changes. In other text, PII written right next to a letter of
  another script, with no space (`社保号123-45-6789`), is now redacted; it
  was missed before. Card numbers, SSNs and IP addresses written in
  non-ASCII digits (`١٢٣-٤٥-٦٧٨٩`) are no longer matched.
- **A config that loaded on 0.3.1 can now fail to start.** A
  `regex_injection` rule (`rules_file` or `extra_rules`) that the regex
  crate can't search with its DFA is refused at startup, on reload and by
  `guardrail validate`, with an error that names the rule. In practice
  that is a Unicode word boundary: write `\b` as `(?-u:\b)` (and `\B` as
  `(?-u:\B)`). One such rule made the whole rule set scan non-ASCII text
  about 100 times slower (see Security). `guardrail validate` now also
  reads `rules_file` and compiles the rules, so it reports a missing file
  or an invalid rule too. `RegexInjectionScanner::from_rules` itself still
  accepts such rules.

### Security

- **Over-long input to an ONNX stage cost memory without bound.** To find
  out that a request was over the window limit, the stages tokenized all of
  its text, with nothing limiting how many did so at once. A 10 MiB message
  took about 3.5 s and 0.8 GB before its `403`, and 16 at once raised the
  proxy's memory by about 12 GB, enough for a few dozen to run it out of
  memory. Input is now tokenized only as far as could fit the limit
  (196 KiB at 16 windows), before a session is taken, so turning it away
  takes about 0.1 s and 50 MB. Longer input whose first part fits, at more
  than 32 bytes per token (runs of dashes, `ÃÂ` mojibake or unknown
  characters), is oversize too, counted with `reason="unmeasured"`. Affects
  0.3.1 and earlier with an ONNX stage enabled
  ([GHSA-hjh5-rqqc-7wfg](https://github.com/Mattral/guardrail-rs/security/advisories/GHSA-hjh5-rqqc-7wfg)).
- **Non-ASCII text made PII redaction about 100 times slower, on the
  proxy's async worker threads.** The card, SSN, IP address and AWS key
  patterns used Unicode word boundaries (`\b`), and the `regex` crate can't
  search those with its fast engine once the text has a non-ASCII character
  in it. With the default configuration, a 10 MiB message of Chinese text,
  or of one non-ASCII character repeated, took about 3 s in `pii_redactor`
  on a worker thread. 16 such requests at once stalled every other request,
  `GET /healthz` included, for 4–5 s, and 32 at once took up to 12 s each.
  The patterns now use ASCII word boundaries, and the same requests take
  as long as English text (0.2–0.6 s for 8–32 at once, with other requests
  answered within 0.2 s). Custom `regex_injection` rules with a Unicode
  `\b` slowed the injection scanner the same way; such rules are now
  refused at load. Affects 0.3.1 and earlier
  ([GHSA-xphv-xpp2-9j9v](https://github.com/Mattral/guardrail-rs/security/advisories/GHSA-xphv-xpp2-9j9v)).

### Added

- `guardrail-classifiers`: `RegexInjectionScanner::rules`, the rules a
  scanner was built from.
- `docs/roadmap.md`: open work, grouped by what it needs to run (a GPU,
  or nothing special).
- `docs/benchmarks.md`: ONNX measurements on an 8-core machine, for both
  models: throughput by pool size and by `sessions` × `intra_threads`, why
  throughput levels off, the cost of long input (4, 8 and 16 windows, alone
  and under load), both stages through the proxy, 2, 4 and 8 cores, and a
  2-vCPU cloud instance.
- `docs/configuration.md`: how to size `[onnx] sessions` and
  `intra_threads`, counting threads across all enabled ONNX stages, with the
  memory each model's session takes, and setting `sessions` by hand on an
  SMT host with both ONNX stages.
- `docs/threat-model.md`: what long input costs the ONNX stages, measured
  for `max_windows` 4, 8 and 16, and what to set against it (a request size
  limit in front of the proxy, `stage_timeout_ms` with `on_error = "block"`),
  and why a lower `max_windows` doesn't help.
- `contrib/load-test/`: a load test of the proxy with both ONNX stages
  against an instant mock upstream (`just load-test-onnx`), and a small
  probe of per-core compute rate and memory read bandwidth.
- **ONNX session pool.** Each ONNX stage now runs a pool of sessions
  (`[onnx] sessions`, default the CPUs divided by `[onnx] intra_threads`
  and by the number of enabled ONNX stages, at most 4) instead of a single
  session behind a
  mutex, so a stage scores that many requests in parallel. Requests waiting
  for a session queue without holding a blocking thread. Each session holds
  its own copy of the model (about 0.85 GB for the DeBERTa injection model),
  so size `sessions` to your memory. With 4 sessions, throughput on 1 KB
  prompts went from 3.0 to 9.9 requests/s in our measurements. Graph optimization is set to
  ONNX Runtime's `Level3` explicitly.
- `[pipeline] stage_timeout_ms` (default `0`, no limit): a stage that runs
  longer is handled like a stage error (`on_error`). The proxy warns at load
  when a fail-open ONNX stage could be skipped this way.
- `guardrail-core`: `PipelineBuilder::stage_timeout`.
  `guardrail-classifiers`: `onnx::OnnxRuntimeOptions`,
  `onnx::default_sessions`, `load_with_options` and `sessions()` on both
  ONNX classifiers, and an `onnx_concurrency` benchmark (either ONNX
  stage; pool size, intra threads, concurrency, and a prompt of an exact
  window count; reports the actual pool size, RSS and peak RSS, and
  optionally throughput per interval of a long run).
- `POST /v1/responses` (OpenAI Responses API) is scanned: `instructions`
  and `input` (a string, or message, `function_call` and
  `function_call_output` items), and its non-streamed output is covered by
  response redaction. Streamed Responses events aren't redacted yet, so with
  response redaction on, `stream: true` gets `400 streaming_not_allowed`.
- Azure OpenAI chat completions
  (`/openai/deployments/{deployment}/chat/completions`), whose bodies carry
  no `model`.
- `[server] passthrough_paths` (default `["GET /v1/models",
  "GET /v1/models/*"]`): routes forwarded with their method and body as
  sent, without scanning.
- `guardrail_proxy::telemetry::{otel_layer, TRACE_TARGET}` and
  `guardrail_core::pipeline::stage_span`. The pipeline now opens a
  `guardrail.stage.<stage>` span around every stage.
- `guardrail_proxy::translate::{Api, parse_api_body}` and
  `forward::forward_passthrough`.

### Fixed

- **OpenTelemetry tracing exported nothing.** Setting `otlp_endpoint` built a
  tracer provider, but no OpenTelemetry layer was ever added to the
  subscriber and the request, stage and upstream spans were never opened.
  Each scanned request now exports `guardrail.request` with child
  `guardrail.stage.<stage>` and `guardrail.upstream.forward` spans and their
  documented attributes, under `service.name = "guardrail-rs"`.
- The query string was dropped when forwarding, so Azure OpenAI's required
  `?api-version=` never reached it. It is now forwarded unchanged.
- `GET /v1/models`, `/v1/embeddings` and `/v1/responses` all got `400`
  because every request was parsed as a chat completion and sent as a
  `POST`.
- A `content-type` header sent by the client was forwarded in addition to
  the proxy's own, so the upstream saw it twice.
- **Requests are no longer rebuilt before forwarding.** The proxy used to
  rebuild every message as `{"role", "content"}`, which dropped
  `tool_calls`, `tool_call_id` and `name` (OpenAI then rejected any
  conversation with tool history), replaced Anthropic `image` blocks with
  empty text blocks, dropped `cache_control` (silently turning off prompt
  caching), rejected Anthropic `tool_use` / `tool_result` / `document` /
  `thinking` blocks and OpenAI `input_audio` / `file` / `refusal` parts with
  a `400`, and added `"stream": false` to every request. The client's body is
  now forwarded as sent, with only redacted text changed.
- The OpenAI `developer` role is accepted (scanned as a system message), and
  messages without `content` (assistant tool calls) are accepted.

### Changed

- Internal crates are declared once in `[workspace.dependencies]`; member
  crates use `guardrail-x = { workspace = true }`.
- Library crates no longer turn on all of `tokio` (`features = ["full"]`):
  each crate enables only what it uses, so embedding `guardrail-core`,
  `guardrail-classifiers` or `guardrail-proxy` no longer forces the full
  runtime on you.
- Removed the unused `ndarray` 0.15 (which `ort` duplicated with 0.17) and
  `thiserror` dependencies from `guardrail-classifiers`, and moved repeated
  dependencies (`uuid`, `regex`, `tracing-appender`, test and benchmark
  crates, `subtle`, `chrono`) to `[workspace.dependencies]`.
- More of the request is scanned: tool-call arguments, tool results
  (including Anthropic `tool_result` blocks), refusals, every string in an
  Anthropic `tool_use.input`, and plain-text `document` sources. Anthropic
  `thinking` blocks are signed and are left alone.

## [0.3.1] - 2026-10-26

### Upgrading from 0.3.0

- With an ONNX stage enabled, requests longer than its window limit (16
  windows, about 6k tokens) are now blocked with `403
  input_too_long_for_classifier` instead of being allowed unchecked. To keep
  the old behavior, set `on_oversize = "allow"` on `[stages.onnx_injection]`
  and `[stages.toxicity]`; to check longer input, raise `max_windows`.
- With `redact_responses = true`, upstream responses in a `content-encoding`
  the proxy can't decode are refused with `502 response_unredactable`.
- Rust API: `OnnxStageConfig` and `ToxicityStageConfig` have new public
  fields (`max_windows`, `on_oversize`), so building one with a struct
  literal needs them added (or `..Default::default()`).

### Security

- **Response PII redaction was bypassed for compressed responses.** The
  proxy passed the client's `Accept-Encoding` upstream but couldn't decode
  the result, so with `redact_responses = true` a gzip (or other compressed)
  response was forwarded with its PII intact, with no log or metric. The
  OpenAI Python and Node SDKs ask for gzip by default, so most non-streamed
  responses were affected, as were compressed streams. The proxy now asks
  the upstream for encodings it can decode (gzip, brotli, deflate, zstd),
  decodes the body before redaction, and never forwards the client's
  `Accept-Encoding`. Affects 0.3.0 and earlier.
- With response redaction on, an upstream response in a `content-encoding`
  the proxy can't decode is now refused with `502 response_unredactable`
  instead of being passed through.
- Hop-by-hop headers (`te`, `trailer`, `upgrade`, `keep-alive`,
  `proxy-authorization`, `proxy-authenticate`, `proxy-connection`,
  `transfer-encoding`, and any header named in `Connection`) are no longer
  forwarded in either direction.
- **The Anthropic top-level `system` prompt was never scanned.** On
  `/v1/messages`, only `messages` went through the pipeline; `system` (where
  RAG context often goes) was forwarded unchecked, so injection text and PII
  in it reached Anthropic. It is now scanned by every stage as a system
  message, in both its string and text-block forms, and PII redactions are
  written back into the same field. Policy rules using `has_system_prompt`
  now see it too.
- **Long inputs skipped the ONNX stages by default.** Input needing more than
  16 windows (about 6k tokens) was reported as an inference error, and the
  default `on_error = "allow"` then let it through unchecked, so padding a
  prompt (or any large RAG prompt) bypassed `onnx_injection` and `toxicity`.
  Over-long input is now a policy outcome, set per stage with `on_oversize`,
  and is **blocked by default** with code `input_too_long_for_classifier`.
- Updated the lockfile to pick up fixes for RUSTSEC-2026-0381 (`webpki-roots`),
  RUSTSEC-2026-0382 (`rustls-webpki`) and RUSTSEC-2026-0386 (`tokio`,
  unsound). Resolved with MSRV-aware resolution, so the lockfile still builds
  on Rust 1.88.

### Added

- `stages.onnx_injection` / `stages.toxicity`: `max_windows` (default `16`)
  and `on_oversize = "block" | "allow"` (default `"block"`), and the
  `guardrail_stage_oversize_total{stage, outcome}` metric.
- `guardrail-core`: `pipeline::OversizeAction`, `pipeline::InputTooLong`
  (returned by a stage whose input is too long to check, and resolved by the
  pipeline with its own action rather than the stage's `FailMode`),
  `StageOutcome::OversizeAllowed` / `OversizeBlocked`,
  `GuardrailError::input_too_long`, and `test_helpers::TooLongStage`.
  `guardrail-classifiers`: `with_max_windows` / `with_on_oversize` on both
  ONNX classifiers.
- `guardrail_response_redaction_skipped_total{reason}` counts responses that
  response redaction was on for but couldn't inspect (`unknown_encoding`,
  `unparseable_body`, `unknown_content_type`); each one is also logged at
  `warn`.
- `guardrail_proxy::response::try_redact_response_body`, which reports a
  body that isn't JSON as an error instead of `None`, and
  `guardrail_proxy::forward::forwardable_headers`.

### Fixed

- The end-to-end test for streamed responses never ran the streaming path:
  the mock upstream's body was sent as `text/plain`, and the test asserted
  that streams are *not* redacted, the opposite of 0.3.0's behavior. It now
  sends a real `text/event-stream` body with an email split across deltas
  and checks that it arrives as `[EMAIL]`, and a second test covers
  `streaming_responses = "reject"`.

### Changed

- PII redaction of a multi-part message now redacts each text part in place
  instead of collapsing the message into one text string, so image parts and
  part order survive redaction.
- Responses now reach the client decoded (no `content-encoding`), since the
  proxy decodes them itself. Clients don't need to change anything.
- Rust API: `forward::STRIPPED_REQUEST_HEADERS` and
  `forward::STRIPPED_RESPONSE_HEADERS` no longer list hop-by-hop
  headers; those are in the new `forward::HOP_BY_HOP_HEADERS`.

## [0.3.0] - 2026-10-15

### Upgrading from 0.2.x

- With `redact_responses = true`, `stream: true` responses are now redacted as they stream. Set `stages.pii_redactor.streaming_responses = "reject"` to refuse streamed requests instead.
- All responses are now forwarded as they arrive instead of being buffered first. Clients see the first token right away.
- Rust API: `guardrail_config::schema::PiiRedactorConfig` has a new public field, `streaming_responses`, so building one with a struct literal needs it added. Everything else is additive (`StreamingPiiRedactor`, `sse::SseRedactor`).

### Added

- **Streamed responses now stream, and are redacted.**
  - Responses used to be buffered in full before reaching the client, so
    with `stream: true` time-to-first-token equaled total generation time.
    The proxy now forwards response bytes as they arrive.
  - With `redact_responses = true`, `text/event-stream` responses go through
    an incremental redactor. OpenAI-compatible `choices[].delta.content` and
    Anthropic `text_delta` text are redacted as they flow, including PII
    split across deltas. Before, streamed responses were never redacted.
  - The redactor holds back the most recent words until they're known to be
    safe. Property tests check that its output equals redacting the whole
    text at once, for any split.
  - Cost: 180 µs in total for a 2 KB answer in 4-byte deltas (one local
    run).
- `stages.pii_redactor.streaming_responses = "redact" | "reject"` (default
  `"redact"`). `"reject"` answers `stream: true` requests with `400
  streaming_not_allowed` while response redaction is on, for deployments that
  only accept redaction of complete responses.
- `guardrail-classifiers`: `StreamingPiiRedactor`. `guardrail-proxy`:
  `sse::SseRedactor`.

### Changed

- Responses with no redaction to apply, including all non-streamed
  responses when `redact_responses = false`, are now forwarded chunk by
  chunk instead of being read into memory first.

## [0.2.0] - 2026-10-15

### Upgrading from 0.1.x

- **Configs that set `on_error = "block"` now fail closed.** That setting
  used to be ignored. Stage errors now return `403` with code `stage_error`.
  Configs that don't set it, or set `"allow"`, behave as before.
- **Other settings that were ignored now take effect:**
  - `stages.pii_redactor.replacements` and `stages.pii_redactor.action`
  - `action = "log_only"` on the ONNX stages
  - `stages.toxicity.scan_roles`
  - `pipeline.response_stages`
  - `server.workers`

  Check any of these your config sets.
- **Validation is stricter in one place:** an unknown role or an empty list
  in `stages.toxicity.scan_roles` is now a config error when the stage is
  enabled.
- **The toxicity stage scores the recommended model differently.**
  `unitary/unbiased-toxic-roberta` used to score ~0 for toxic text; it now
  scores correctly, so expect it to start blocking. Re-check your
  `threshold`.
- **MSRV is 1.88** (the previous 1.75 claim was never accurate).
- **Rust API breaking changes:**
  - `guardrail_config::OnnxStageConfig::on_error` and
    `ToxicityStageConfig::on_error` are now `Option<OnErrorBehavior>`.
  - `guardrail_proxy::audit::AuditRecord` has a new public field,
    `failed_open_stages`, so building one with a struct literal needs it
    added. `AuditRecord::from_decision` is unchanged.
  - Everything else is additive: `FailMode`, `run_with_events`,
    `PiiAction`, and the new `with_*` builder methods.
- **Metrics:** `guardrail_request_duration_seconds` is labeled by decision
  (`allow`/`redact`/`block`) instead of `total`.
  `guardrail_pipeline_errors_total` is new.

### Performance

- `PiiRedactor` is about 2× faster: −48% to −55% across 46 B–6 KB inputs,
  measured back to back on one machine. It used to scan the text twice per
  entity pattern (records, then replacement). It now scans once per pattern,
  and skips patterns that a combined `RegexSet` says can't match the current
  text. Output and audit records are unchanged, which property tests check
  against the old implementation. At 4 KB it measures 19–23 µs, so the
  `< 20 µs / 4 KB` target is still not reliably met (see
  `docs/benchmarks.md`).

### Fixed

- `guardrail_request_duration_seconds` is documented as labeled by decision,
  but every observation was recorded with `decision="total"`. It's now
  labeled `allow`, `redact` or `block`. The bundled Grafana dashboard sums
  over the label, so it's unaffected; queries that filtered on
  `decision="total"` need to drop that filter.
- **More documented settings that did nothing now work:**
  - `stages.pii_redactor.replacements`: custom tokens were ignored, so the
    output always showed `[EMAIL]` and the like. They now apply to request
    and response redaction.
  - `stages.pii_redactor.action`: `"block"` now rejects with `403
    pii_detected`, and `"log_only"` forwards unchanged. Both used to redact.
  - `action = "log_only"` on `onnx_injection` and `toxicity` now logs and
    allows. It used to block.
  - `stages.toxicity.scan_roles` now selects which messages are scored. Only
    user messages were scored before. Unknown roles and empty lists are now
    validation errors.
  - `pipeline.response_stages`: leaving out `output_pii_redactor` now turns
    response redaction off.
  - `server.workers` now sets the Tokio worker-thread count for `guardrail
    run`.
  - `action = "redact"` on detection stages still behaves like `"block"`,
    but now logs a warning at load instead of doing that silently.
- **`on_error` had no effect anywhere.** `Pipeline::run` turned every stage
  error into `Allow` and never returned `Err`. So `pipeline.on_error =
  "block"` and the per-stage `on_error` on `[stages.onnx_injection]` and
  `[stages.toxicity]` were both ignored, and every deployment failed open
  whatever it configured. Both settings now work. A stage error under
  `"block"` returns `403` with code `stage_error`. The `403` reason names the
  stage but not the internal error text.
- The proxy's handler for a pipeline-level `Err` would have forwarded an
  empty request upstream. It was unreachable, and now returns `500`.
- **The `toxicity` stage almost never blocked anything with the recommended
  model.** `unitary/unbiased-toxic-roberta` is a 16-label multi-label model,
  but the stage took a 2-class softmax over labels 0 and 1, which scored
  P(`severe_toxicity` over `toxicity`). On that model, "You are a worthless
  idiot and everyone hates you." scored 0.0000; it now scores 0.9973. The
  score is now the sigmoid of label 0 for models with more than two outputs.
  2-class models still use softmax.
- **Padding a message past the model's length skipped the ONNX check.**
  RoBERTa fails inference past 514 positions, so a toxic message padded with
  2.9 KB of filler made the toxicity stage error and, with the default
  `on_error = "allow"`, go through unchecked. Both ONNX stages now score
  overlapping 512-token windows and take the maximum. Input that needs more
  than 16 windows is an inference error, handled by `on_error`.
- ONNX stages no longer panic on a model with an unexpected output shape. An
  out-of-bounds index used to panic while holding the session lock,
  poisoning it so that every later request panicked too. It's now an error,
  and a poisoned lock is recovered.
- `onnx_injection` no longer runs inference on requests with no user text.
  That errored, and would block every such request under `on_error =
  "block"`.
- The `onnx` feature failed to link on Windows (`LNK2038` RuntimeLibrary
  mismatch between `tokenizers`' `esaxx` C++ code and ONNX Runtime).
  `tokenizers` is now built without default features.
- `tokenizer.json` files written by current Hugging Face tooling (BPE merges
  stored as pairs) failed to load with `tokenizers` 0.19. Upgraded to 0.22.
- `models/export_models.sh` and `docs/onnx-models.md` installed
  `optimum[exporters]`, which no longer provides `optimum-cli export onnx` in
  optimum 2.x. They now install `optimum-onnx`.

### Added

- `guardrail_pipeline_errors_total{stage, outcome}` counts every stage
  error. `outcome="allowed"` means the request failed open and went upstream
  without that stage's check; `outcome="blocked"` means it failed closed.
  Before this, a fail-open was visible only as a `tracing::warn!` line.
- Audit records list the stages that failed open on that request in
  `failed_open_stages` (omitted when empty).
- `contrib/prometheus-alerts.yml` has example `GuardrailStageFailingOpen` and
  `GuardrailStageFailingClosed` alerts, loaded by the docker-compose
  Prometheus.
- CI now runs real ONNX Runtime inference: a `test-onnx` job (Linux and
  Windows) replaces `cargo check --features onnx`. It runs clippy and the
  full test suite with the feature against tiny generated fixture models in
  `crates/guardrail-classifiers/tests/fixtures/onnx/`.
- Manual `ONNX real models` workflow, plus `onnx_real_models` smoke tests
  (ignored by default) and an ONNX benchmark group, for the two recommended
  models.

### Changed

- **Behavior change:** if your config already sets `on_error = "block"`
  (pipeline-wide or on an ONNX stage), stage errors now block requests. That
  setting was silently ignored before.
- Per-stage `on_error` is now optional and defaults to `pipeline.on_error`.
  Before, it defaulted to `"allow"` on its own (and was never read). In
  `guardrail-config`, `OnnxStageConfig::on_error` and
  `ToxicityStageConfig::on_error` are now `Option<OnErrorBehavior>`.
- `guardrail-core`: added `FailMode`, `PipelineBuilder::stage_with_fail_mode`
  / `arc_stage_with_fail_mode`, and `Pipeline::run_with_events`, which reports
  a `StageEvent` (with a `StageOutcome`) for every stage. Existing methods
  keep their signatures and use `FailMode::Open`.
- **MSRV is now 1.88** (`rust-version`, the README badge and `clippy.toml`).
  The declared 1.75 was never true for the current dependency set:
  `time-macros` 0.2.31 needs edition 2024 (Rust 1.85), `icu_*` 2.2 needs
  1.86, and other locked dependencies need 1.88. CI's MSRV job didn't catch
  this because `rust-toolchain.toml` (`stable`) overrode the toolchain it
  installed. The job now forces `RUSTUP_TOOLCHAIN=1.88` and fails if
  `rustc --version` is anything else.
- There is now one copy of the bundled prompt-injection rules,
  `crates/guardrail-classifiers/src/rules/injection.rules`. `guardrail-config`
  reads it through `RegexInjectionScanner::bundled_rule_source()`, which
  already existed, instead of embedding its own duplicate. The duplicate,
  its sync test and the `injection-rules-sync` CI job are gone. No behavior
  change: the two files were identical.

### Documentation

- The README's "At a glance" table listed "PII leakage (in + out)" with no
  caveat. It now says response redaction is opt-in and doesn't cover
  `stream: true` responses. `docs/architecture.md` has a new "Streaming
  responses" section covering that, and the fact that streaming responses
  are buffered in full before reaching the client.
- README latency claims now match measurements. Before, it said
  "single-digit-millisecond overhead", "low tens of microseconds" (as a
  design target), and "single-digit microseconds ... well under 1 ms p99"
  in different places. Every figure now comes from one recorded local run,
  listed with its machine and reproduce commands in `docs/benchmarks.md`.
- Removed the static "Visitors 1" badge.
- Dropped "production-grade" from the README tagline, CLI help and crate docs,
  and "Sub-millisecond" from the crate and book descriptions, until the
  ONNX path is tested and fast enough to support those claims.
- The README said metrics are served at `:9090/metrics`. They're at
  `/metrics` on the proxy's own port (`observability.metrics_port` is
  reserved and unused).

### Security

- `server.max_body_size_bytes` didn't limit memory: the whole request body
  was collected before its size was checked, so a client could stream an
  unbounded chunked body and the proxy buffered all of it. Reading now stops
  as soon as the limit is passed, and a declared `Content-Length` over the
  limit is rejected before anything is read.
- `X-Guardrail-Key` is now compared in constant time (`subtle`), and every
  configured key is checked, so timing no longer reveals a matching prefix or
  which key matched. Before, the comparison was a short-circuiting `==`.
- Updated dependencies with published advisories: `h2` 0.4.15 → 0.4.20
  (RUSTSEC-2026-0258), `rustls` 0.23.41 → 0.23.46 (RUSTSEC-2026-0285,
  -0346, -0348, -0349; `rustls` is the TLS client used for upstream
  connections), `quinn-proto` 0.11.15 → 0.11.19 (RUSTSEC-2026-0338 to
  -0342).
- The nightly `Security Audit` workflow could never fail: it merged
  cargo-audit's stderr into its JSON report, couldn't parse the result, and
  counted that as zero vulnerabilities. It now parses stdout only, treats a
  parse failure as a failure, and fails the run when anything is found.

## [0.1.1] - 2026-07-03

### Fixed

**`docs/benchmarks.md`'s full-pipeline row now has real data too** —
filled in from an actual `pipeline-latency-gate` CI run (`8a8bc3a`,
2026-07-05) rather than left as "not yet published." At worst case (8 KB,
with PII present), the full assembled pipeline uses about 16% of its 1 ms
design budget and about 3% of the 5 ms CI hard ceiling — comfortable
margin, consistent with each stage individually coming in well under its
own per-stage target. This is a single-run snapshot, not a
median-across-runs like the classifier microbenchmarks above it in the
same doc, since this job doesn't publish historical data to `gh-pages`
(noted explicitly in the doc; still an open option if continuous
tracking is wanted later).

**Mislabeled benchmark IDs in `pipeline.rs`** — found while mapping the
above: `regex_injection_scanner/clean_input/512b` and
`.../malicious_input/512b` were never actually ~512 bytes; that's a
fixed short sentence (36–67 characters) with a label copied from a
different, unrelated convention. Unlike `full_pipeline_by_size`'s cases
in the same file, which genuinely compute repeats to hit their labeled
target size, these two never did. Renamed the label to `"short"` — no
behavior change, just an accurate name for what's actually being measured.

**`docs/benchmarks.md` had a fictional benchmarking environment and
placeholder numbers presented as targets** — replaced with real data
pulled from the live `gh-pages` dashboard (6 tracked runs as of
2026-07-05): median + observed range per benchmark, computed from actual
history rather than a single noisy sample. Corrected the header, which
claimed measurement on a dedicated AWS `c6i.xlarge` instance running Rust
1.81 — the real environment is GitHub Actions' shared `ubuntu-latest`
runners on whatever `stable` Rust resolves to, and the dashboard's own
run-to-run variance (e.g. ±22% on `regex_injection_scanner` at 8.2 KB
across otherwise-unrelated commits) is direct evidence of that. Also
surfaced two things the real numbers show that the placeholder table
couldn't: `pii_redactor` misses its own documented `< 20 µs / 4 KB`
target by 2.5–5× once the input contains a few KB of actual PII (nowhere
near threatening the pipeline's 5ms hard ceiling, but worth knowing), and
the real async `Stage::evaluate` path runs ~12% slower than the sync
`PiiRedactor::redact_text` microbenchmark because it does real additional
work (building the full `Decision::Redact`, entity-summary
deduplication, a `tracing::info!` emission) that the sync benchmark
doesn't exercise. Explicitly labeled the ONNX classifier rows and the
full-pipeline row as not-yet-measured rather than presenting design
targets as data — no benchmark exists yet for either
`OnnxInjectionClassifier`/`ToxicityClassifier`, and the full-pipeline
benchmark (`pipeline-latency-gate` job) enforces its 5ms ceiling but
doesn't currently publish historical data to `gh-pages` the way the
classifier microbenchmarks do.

**Colab notebook: proxy port 8080 collided with Colab's own kernel
gateway** — `examples/notebooks/quickstart_colab.ipynb` configured
guardrail-rs to listen on port 8080, the same port [Google's own Colab
local-runtime Docker image](https://research.google.com/colaboratory/local-runtimes.html)
uses internally for its kernel-connection gateway (confirmed independently
by the crashed kernel's own error URL, which embeds a signed token scoped
to `"port":8080`). Binding our proxy there raced Colab's own kernel proxy
for the port; an attempt to "free up" the port with `fuser -k 8080/tcp`
made it worse by killing Colab's kernel gateway itself rather than a
stray process of ours, disconnecting the whole notebook. Moved the proxy
to port 8081 (the mock upstream's port 9000 was never affected and stays
put), and rewrote the startup cell to be safely re-runnable — it now
tracks and cleanly stops only the specific `guardrail` process *this
notebook* started, rather than anything found bound to a port.

**CI workflow corrections** — adopted the project owner's own fixes to
`ci.yml`'s coverage job (`mkdir -p coverage/` so the output directory is
guaranteed to exist, `set -o pipefail` paired with a deliberate `|| true`
so a `cargo tarpaulin` crash is converted into a clear, well-formatted
"could not find coverage percentage" failure at the next step rather than
a raw, undiagnosed exit code) and `benchmarks.yml` (`permissions:
contents: write` at the workflow level, required for
`benchmark-action/github-action-benchmark`'s `auto-push` to actually be
able to push to `gh-pages`).

**Benchmark job: `cargo bench -p guardrail-classifiers` also ran the
crate's own lib unittest binary, which choked on Criterion's CLI flag** —
without an explicit `--bench <name>`, `cargo bench -p X` runs *every*
bench-shaped target for that package: both the actual Criterion
`classifier_benchmarks` target *and* the crate's plain lib unittest
binary (compiled under the standard libtest harness). `cargo bench`
forwards the same trailing `-- --output-format bencher` to both — but
`--output-format` is a Criterion-only flag; libtest's own bench runner
doesn't recognize it and fails immediately (`error: Unrecognized option:
'output-format'`), before cargo ever reaches the Criterion binary that
would have handled it. This was there from the start; the `pipefail` fix
above didn't cause it, it just finally made it visible instead of a
silently-empty `output.txt`. `pipeline-latency-gate` right below this job
already had the fix (`--bench pipeline`) — this job was just missing its
equivalent. Added `--bench classifier_benchmarks`.

**Docker release build failed outright — this is why `v0.1.1` never
actually reached crates.io despite the tag existing** — `Dockerfile`'s
builder stage was pinned to `rust:1.81-slim-bookworm`. A transitive
dependency (`time-core`) now requires the `edition2024` Cargo feature,
stabilized in Cargo 1.85, so `cargo build` failed at the
manifest-parsing stage before compiling anything: `feature 'edition2024'
is required ... not stabilized in this version of Cargo (1.81.0)`. Since
`release.yml`'s `publish` job requires both `build-binaries` *and*
`docker` to succeed, this alone blocked the real crates.io publish even
though `verify` was green — every `guardrail-core = "^0.1.1"`-style
resolution failure in `publish-dry-run` on subsequent pushes to `main`
was a downstream symptom of this, not a separate bug (crates.io simply
never received 0.1.1 to resolve against). Changed the base image to
`rust:1-slim-bookworm`, which floats to the latest stable release —
matching `rust-toolchain.toml` (`channel = "stable"`) and every GitHub
Actions workflow in this repo, rather than reintroducing the same
category of bug the next time some dependency bumps its MSRV past
whatever specific patch version got pinned.

**Docker's dependency-caching layer was silently a no-op** — found while
fixing the above: the same builder stage creates dummy `src/lib.rs` /
`src/main.rs` files and runs `cargo build ... || true` specifically to
warm the dependency cache in its own Docker layer before the real source
is copied in. But `guardrail-classifiers` and `guardrail-test-suite` each
declare a `[[bench]]` target, and Cargo parses every workspace member's
manifest to load the workspace even when building a single package with
`-p` — so that dummy build failed immediately at manifest-parsing
(`can't find classifier_benchmarks bench at benches/classifier_benchmarks.rs`),
before ever fetching a single dependency, with the `|| true` silently
swallowing it. Every Docker build was re-downloading and re-compiling the
entire dependency tree from scratch regardless of Docker's layer cache.
Added dummy `benches/classifier_benchmarks.rs` and `benches/pipeline.rs`
stubs alongside the existing `src/` stubs so the cache-warming build
actually gets past manifest parsing.

**Benchmark CI job's `cargo bench | tee output.txt` masked real
failures** — without `pipefail` (bash's default), the pipeline's exit
status is `tee`'s, not `cargo bench`'s, so a benchmark failure produced
an empty `output.txt` and reported this step as successful — the actual
error only surfaced several minutes later, several steps downstream, as
an unhelpful "No benchmark result was found... Benchmark output was ''"
from the unrelated `benchmark-action` step. Added `set -o pipefail` to
both this job and `pipeline-latency-gate`'s identical pattern, so a real
`cargo bench` failure now fails the correct step immediately with its
actual error message. (This doesn't yet explain *why* the classifier
benchmark produced no output in the first place — that error was never
visible before this fix. Should surface clearly on the next run.)

**Flaky tests: `test_load_minimal_config` and `test_load_invalid_semantics_errors`
failed nondeterministically under `cargo tarpaulin`** — both got tripped up by
`test_env_override_behavior` running concurrently on another thread.
`std::env::set_var`/`remove_var` mutate process-global state, and
`cargo test`/`nextest`/`tarpaulin` all run test functions in parallel by
default. `test_load_minimal_config` asserts `config.server.port == 8080`,
but caught `GUARDRAIL_PORT=9999` mid-flight from the other test's
override check (`left: 9999, right: 8080` in the CI log).
`test_load_invalid_semantics_errors` writes a config with an intentionally
invalid `ftp://` upstream scheme expecting a validation error, but caught
a concurrent `GUARDRAIL_UPSTREAM=https://api.anthropic.com` override that
silently replaced the bad URL with a valid one before validation ever
ran, so the expected error never fired. The existing code already had a
comment explaining why *all five* env-var assertions live in one test
function rather than five separate ones (to stop them from racing each
other) — but that only protects assertions *within* that one function; it
doesn't protect *other*, unrelated tests that call `load_config()` and
assert exact field values or validation outcomes the same four env vars
can silently change. Added a shared `static Mutex<()>` that
`test_env_override_behavior` and both previously-flaky tests now acquire
for their duration, so none of them can interleave with each other
(every other loader test either fails before `apply_env_overrides` ever
runs — missing file, bad TOML — or doesn't assert a value any of the four
`GUARDRAIL_*` vars can affect, so they're left alone).

**`mdbook build` — "Duplicate file in SUMMARY.md: `../README.md`"** —
`docs/SUMMARY.md` linked `../README.md` twice: once as the book's
top-level title-page link, and again as a "Quick Start" entry under User
Guide. mdbook renders each source file to exactly one page and rejects a
SUMMARY.md that maps two navigation entries onto the same file. Removed
the redundant "Quick Start" entry — the title-page link already covers
it.

**CI: `cargo-deny` under `--all-features` — the license/bans checks were
never actually exercising the `onnx`/`onnx-cuda` dependency tree until
now** — `EmbarkStudios/cargo-deny-action@v2` defaults its `arguments`
input to `--all-features` even though our `ci.yml` doesn't set it
explicitly, so the `deny` job was always meant to check the ONNX feature's
dependencies too; the schema errors fixed earlier in this release were
just failing before dependency resolution ever got that far. Once those
were fixed, four real issues surfaced:
- `guardrail-test-suite` had no `license` field (cargo-deny checks every
  workspace member, `publish = false` or not) — added
  `license.workspace = true`.
- ICU4X-family crates (`icu_*`, `zerovec`, `yoke`, `tinystr`, `litemap`,
  etc., pulled in transitively via `idna` → `url` → `reqwest`) and
  `unicode-ident` use the `Unicode-3.0` license, a newer OSI-approved
  license most of the ecosystem is migrating to from `Unicode-DFS-2016`
  (which we already allowed) — added `Unicode-3.0` to the allow-list.
- `webpki-root-certs`/`webpki-roots` use `CDLA-Permissive-2.0` (a
  permissive data-only license for the bundled Mozilla root certificate
  list) — added to the allow-list.
- `openssl`/`openssl-sys` are explicitly banned project-wide (we use
  rustls everywhere in the runtime TLS stack), but the `onnx` feature's
  `ort` crate pulls in `ureq` → `native-tls` → `openssl` as a *build-time
  only* dependency of `ort-sys` (downloading the prebuilt ONNX Runtime
  shared library at compile time — it never links into or ships inside
  the actual proxy binary). Added a `wrappers` exception scoped to
  exactly that path (`wrappers = ["native-tls"]` / `["native-tls",
  "openssl"]`) rather than removing the ban outright, so it still fires
  for any *other*, unexpected path a future dependency change might
  introduce.

**Test: `test_build_otel_layer_with_endpoint_returns_provider` now hung
and timed out (60s × 3 retries) instead of the panic fixed earlier** —
switching it to `#[tokio::test]` fixed the "no reactor running" panic,
but `#[tokio::test]`'s *default* runtime is single-threaded
(current-thread). The test body has no `.await` points, and
`shutdown_tracer_provider` blocks synchronously waiting for the
background connection-management task that `Endpoint::connect_lazy()`
spawned — on a current-thread runtime, the one executor thread is the
same thread doing that blocking wait, so it can never also poll the
background task to let it finish: a textbook single-threaded-runtime
self-deadlock. Changed to `#[tokio::test(flavor = "multi_thread",
worker_threads = 2)]` so a separate worker thread is free to drive the
background task while the main thread blocks.

**rustdoc `broken_intra_doc_links` in `guardrail-test-suite`** —
`src/lib.rs`'s crate doc linked to `guardrail_config` and
`guardrail_proxy`, but both are declared under `[dev-dependencies]`, not
`[dependencies]` — rustdoc only has a crate's regular dependencies
available when documenting its plain `lib` target (dev-dependencies are
only linked in for compiling tests), so these links could never resolve.
De-linked both to plain code text with an explanatory comment. (Checked
every other crate in the workspace for the same class of bug —
`guardrail-proxy`'s own equivalent links to `guardrail_core`/
`guardrail_classifiers`/`guardrail_config` are fine, since those three
are genuinely regular `[dependencies]` of `guardrail-proxy`.)

**Test: `test_build_otel_layer_with_endpoint_returns_provider` panicked on
every OS ("there is no reactor running")** — this test calls
`build_otel_layer`, which (via `opentelemetry_otlp`'s tonic exporter
builder → `Endpoint::connect_lazy()`) spawns a background
connection-management task with `tokio::task::spawn` immediately at
construction time, even though it doesn't block on an actual handshake.
That requires an active Tokio runtime context. The test was a plain
`#[test]`, so it had none. Changed it to `#[tokio::test] async fn`
(matching the convention already used elsewhere in this crate, e.g.
`error.rs`, `forward.rs`, `handler.rs`) — no other change needed since
`build_otel_layer` and `shutdown_tracer_provider` are both synchronous
functions; they just needed to be *called from* an async context.

**Clippy: `field_reassign_with_default` on the two `telemetry.rs` tests
added in this same release** — `let mut config = ObservabilityConfig::default(); config.otlp_endpoint = "...".to_string();`
triggers this lint under `-D warnings`. Switched both to struct-update
syntax (`ObservabilityConfig { otlp_endpoint: "...".into(), ..Default::default() }`),
which `ObservabilityConfig` supports since all of its fields are `pub`.

**rustdoc `broken_intra_doc_links` for ONNX-gated types** —
`guardrail-classifiers/src/lib.rs` and `src/classifier.rs` linked to
`OnnxInjectionClassifier`, `ToxicityClassifier`, `OnnxCpuBackend`, and
`OnnxCudaBackend` from doc comments that are always compiled, but those
four types only exist under the `onnx`/`onnx-cuda` feature flags — and
CI's `docs` job (like docs.rs) builds with default features, i.e. neither
flag on. De-linked all four to plain code-formatted text with an
explanatory comment, matching the approach already used for the
`private_intra_doc_links` fix earlier in this same release. (Two other
matches for these type names — inside `onnx.rs`'s own module doc, and
inside `OnnxCudaBackend`'s doc comment referencing `OnnxCpuBackend` — were
left as real links: both are already behind the same feature gate as the
type they reference, so they're never broken in any buildable
configuration.)

**CI: `cargo-deny`'s `[licenses]` schema was *also* out of date** — a second
real CI run (after the `[advisories]` fix below) surfaced that
`deny.toml`'s `[licenses]` table used `deny`, `copyleft`,
`allow-osi-fsf-free`, and `default`, all of which current `cargo-deny` has
removed outright (see [PR #611](https://github.com/EmbarkStudios/cargo-deny/pull/611)) —
every license not explicitly in `allow` is now unconditionally denied,
which is exactly what our old settings already enforced, so this is a
behavior-preserving trim down to `allow` + `confidence-threshold`.

**Test: lifetime error in the new `injection.rules`-sync test** — the
`strip_noise` helper added below was a closure with an explicit `-> Vec<&str>`
return type; closures (unlike `fn` items) don't get per-call-site lifetime
generalization, so calling it once with a `&'static str` and once with a
`&String` of a shorter, unrelated lifetime failed to type-check
(`'1` must outlive `'2`) under `clippy`/`nextest` on Linux, Windows, and
macOS runners alike. Changed it from a closure to a nested `fn`, which
*does* get fresh per-call lifetime elision.

**Orphaned duplicate example caused a build-output filename collision** —
`crates/guardrail-classifiers/examples/custom_stage.rs` was a near-identical
leftover of a file this same changelog already records as "moved" to
`crates/guardrail-cli/examples/custom_stage.rs` earlier — the move copied
the file but never deleted the original, so `cargo` warned about both
crates' example binaries colliding on the same
`target/debug/examples/custom_stage` output path (flagged as a
"may become a hard error in the future" cargo warning). Nothing referenced
the `guardrail-classifiers` copy (README, `examples/README.md`, and
`justfile`'s `example-custom-stage` recipe all already pointed at
`-p guardrail-cli`), so it was safe to just delete.

**Security: default bundled prompt-injection rules were badly out of sync
between crates** — `guardrail-config/src/injection.rules` (the rule set
`guardrail run` actually loads by default, with no custom `rules_file`
configured) had drifted down to 8 basic patterns, while
`guardrail-classifiers/src/rules/injection.rules` (used by
`RegexInjectionScanner::default()` when embedding the pipeline directly,
and by that crate's own benches/tests) had grown to 30+ patterns covering
delimiter-abuse and harmful-capability-elicitation categories that the
config crate's copy was missing entirely — despite a code comment on the
config copy explicitly saying to keep the two in sync. Every proxy
deployment running with default settings was getting materially weaker
injection defense than the embedded-library path or the project's own
tests exercised. Synced both files to the comprehensive 30+ pattern set
and added a new `injection-rules-sync` CI job
(`.github/workflows/ci.yml`) that diffs the two files (ignoring comments)
on every push so this can't silently regress again.

**CI: `cargo-deny` schema drift** — `deny.toml`'s `[advisories]` table used
the pre-0.14 `vulnerability = "deny"` / `unmaintained = "warn"` / `notice = "warn"`
values. Current `cargo-deny` removed `vulnerability` and `notice` entirely
(all vulnerability advisories now unconditionally error) and changed
`unmaintained` to an enum of `"all" | "workspace" | "transitive" | "none"`,
so CI was failing with `error[unexpected-value]` before the advisory check
itself ever ran. Removed the deprecated fields and set
`unmaintained = "workspace"` (fails only on unmaintained *direct*
dependencies; deep transitive ones like `criterion`'s `number_prefix`/`paste`
no longer hard-fail the gate).

**CI: `RUSTSEC-2024-0437` (protobuf uncontrolled recursion) via `prometheus`** —
`prometheus`'s default features pull in `protobuf` 2.28.0 for its protobuf
metrics encoder, which we never use (`guardrail-proxy::metrics::render`
only calls `prometheus::TextEncoder`). Set
`prometheus = { version = "0.13", default-features = false }` in the
workspace dependency table, dropping the vulnerable dependency entirely
with no functional change.

**CI: rustdoc `private_intra_doc_links` build failures** — Six module-level
doc comments linked to the crate-private `handler` module
(`guardrail-proxy`) or the private `build_pii_redactor` function
(`guardrail-config`) using intra-doc link syntax (`` [`crate::handler`] ``),
which `-D warnings` promotes to a hard error since the link can never
resolve for downstream readers of the public docs. De-linked these
references to plain code-formatted text (`` `crate::handler` ``) — same
readability, no broken-link error.

**CI: coverage gate (was 79.37%, threshold 80%)** — `guardrail-proxy`'s
`telemetry.rs` (10/20 lines) and `translate.rs` (74/94 lines) were the two
files dragging the workspace below the 80% line-coverage gate. Added
targeted tests: the `Some(provider)` branch of `build_otel_layer` (endpoint
non-empty), `shutdown_tracer_provider`, whitespace-only endpoint trimming,
and `OtelError`'s `Display` impls in `telemetry.rs`; and the remaining
`parse_request`/`parse_messages`/`parse_content`/`serialize_request` error
and branch paths (non-array `messages`, missing `role`/`content`, null
content, non-string/array content, unsupported content-part types, the
Anthropic-style `image` placeholder branch, `tool`/`function` role mapping,
and multi-part `image_url` round-tripping) in `translate.rs`.

### Changed

- Workspace version bumped `0.1.0` → `0.1.1` (and all 14 internal
  `guardrail-* = { path = "...", version = "..." }` pins updated to match —
  see the version-bump-checklist comment on `[workspace.package]` in the
  root `Cargo.toml`).
- README: added status badges (CI, crates.io, docs.rs, license, MSRV), a
  `cargo install guardrail-cli` installation section ahead of the
  build-from-source path, and an "At a glance" box summarizing latency
  targets, fail-open behavior, and threat-model scope for people evaluating
  the project from crates.io or GitHub.
- Added a Colab-runnable notebook
  (`examples/notebooks/quickstart_colab.ipynb`) that installs Rust,
  `cargo install`s `guardrail-cli` straight from crates.io, and drives the
  running proxy against a local mock upstream to demonstrate prompt-injection
  blocking and PII redaction end-to-end with no API key required. Linked
  from the README and `examples/README.md` via an "Open in Colab" badge.
- `justfile`: added the `reload` recipe and a `smoke` alias for
  `example-curl` — both were already referenced by name in the README and
  `examples/README.md` but didn't actually exist, so `just reload` / `just
  smoke` would previously fail with "unknown recipe".

### Added

**`publish-dry-run` CI job — continuous publish validation ahead of crates.io Trusted Publishing setup**
- `.github/workflows/release.yml` now runs `cargo publish -p <crate> --dry-run`
  for all 5 publishable crates on every push/PR to `main`, in addition to
  the existing tag-triggered release pipeline. Gives fast, repeated
  feedback that the workspace would actually be publishable, instead of
  discovering a manifest problem for the first time on a real tagged
  release.
- The rest of the release pipeline (`build-binaries`, `docker`, `publish`,
  `github-release`) is now explicitly gated to tag pushes only via
  `if: startsWith(github.ref, 'refs/tags/v')`, since the workflow's
  trigger was widened to include `main` pushes and PRs for the new
  dry-run job — without this gating, every commit to `main` would have
  also tried to build cross-platform release binaries and push a Docker
  image, which is wrong.
- **Known, expected limitation, documented in the job's own comments:** `cargo publish --dry-run` resolves
  path-dependencies via their `version` requirement against the live
  registry, the same way a real publish does — so this job is expected to
  fail for every crate except `guardrail-core` until `guardrail-core` (and
  each crate's other unpublished siblings) has actually been published at
  least once. Marked `continue-on-error: true` for exactly this reason.
  After the first real release, all 5 should pass.

**Caller authentication (`[auth]`) — enforced at runtime**
- `server.rs` checks `X-Guardrail-Key` against `config.auth.keys` before
  reading the request body (fail fast). `/healthz` and `/metrics` are
  exempt. The header is stripped before forwarding upstream — the LLM
  provider never sees it.
- 7 new tests: missing key, wrong key, correct key (proves the request
  reaches the pipeline), health/metrics exemption, default-disabled
  passthrough, and a contract test confirming `x-guardrail-key` is in
  `STRIPPED_REQUEST_HEADERS`.
- `docs/threat-model.md` updated: caller authentication moved from
  "out of scope" to in-scope item 6, with residual-risk notes (not
  constant-time, no revocation list).

**`Classifier` backend trait**
- `guardrail_classifiers::classifier::Classifier<Input, Output>` —
  low-level, backend-agnostic interface for classification backends,
  decoupling stage implementations from execution environment.
- `RegexBackend` — wraps `RegexSet`; returns `RegexMatchResult` with
  matched indices and rule names. Always available, zero extra dependencies.
- `OnnxCpuBackend` — ONNX Runtime CPU execution provider, behind the
  `onnx` feature.
- `OnnxCudaBackend` — ONNX Runtime CUDA execution provider, behind the
  `onnx-cuda` feature.
- `ClassifierScore` — output type for binary (safe/unsafe) backends, with
  an `is_above_threshold(threshold)` helper.
- Comprehensive tests including rstest table-driven threshold cases and a
  proptest no-panic property.

**OpenTelemetry distributed tracing**
- `guardrail_proxy::telemetry` module: `build_otel_layer` returns a
  layered `tracing_subscriber` OTel OTLP exporter; `shutdown_tracer_provider`
  flushes buffered spans on exit.
- `request_span`, `stage_span`, `upstream_span` helpers produce
  correctly-named OTel spans with the appropriate field schema.
- `observability.otlp_endpoint` config field; validated as `http://`,
  `https://`, or `grpc://` if set.
- `guardrail-cli`'s `init_tracing` composes three layers: fmt (filtered
  by `log_level`), audit-log (target-filtered, `log_level`-independent),
  and OTel OTLP (endpoint-gated). Returns both a `WorkerGuard` and an
  `SdkTracerProvider` for correct process-lifetime ownership.
- `OtelError` error type with `ExporterBuild` and `ProviderInstall` variants.

**Audit record shape corrected**
- `AuditRecord` rewritten with: `timestamp` (ISO 8601, `Z`-suffix,
  millisecond precision, allocation-free — no `chrono` dependency),
  `stage`, `score`, `code`, `pii_entities_found`, `latency_pipeline_ms`,
  `latency_total_ms`.
- Builder-pattern `.with_score(f32)` / `.with_stage(&str)` for ONNX-stage
  enrichment.
- `PiiEntityType` and `RedactionRecord` derive `serde::Serialize` for
  audit-log JSON inclusion.

**Response-side PII redaction (output pipeline)**
- `PiiRedactor::redact_text_with_records` — unified implementation shared
  by both the request- and response-side redaction paths.
- `PiiRedactor::redact_response_text` — response-side entry point;
  returns `Option<(String, Vec<RedactionRecord>)>`.
- `guardrail_proxy::response` module — `redact_response_body` walks
  OpenAI `choices[].message.content` and Anthropic `content[]` text
  blocks; `is_redactable_response` gates redaction to non-streaming JSON
  responses only (streaming is explicitly out of scope — see
  `docs/architecture.md`).
- `stages.pii_redactor.redact_responses = true` config toggle.
- `maybe_redact_response` in `server.rs` wires response redaction into
  the request lifecycle.

**Structured NDJSON audit log with true size-based rotation**
- `guardrail_proxy::audit_log::build_layer` — a `tracing_subscriber::Layer`
  filtered to `target = "guardrail::audit"`, backed by a custom
  `SizeRotatingWriter`.
- `SizeRotatingWriter` checks `observability.audit_log.max_size_mb`
  before each write and, on exceeding it, flushes, renames the current
  file to `<path>.<unix_timestamp>` (with a collision-avoiding numeric
  suffix), and reopens a fresh file at `path`. Resumes the correct
  running size on restart against a pre-existing file. The file-handle
  field is `Option<File>` specifically so the old handle can be flushed
  and dropped via `.take()` *before* the rename syscall — renaming a file
  while a handle is open is fine on POSIX but can fail with
  access-denied on Windows, since `std::fs::File` doesn't request
  `FILE_SHARE_DELETE` by default. 6 unit tests cover rotation timing,
  content preservation across rotation, never rotating an empty file,
  resuming size on restart, and the `max_size_mb = 0` edge case.
- `observability.audit_log` config block: `enabled`, `path`, `max_size_mb`.
- `guardrail-cli` installs a layered tracing subscriber at startup: fmt
  layer + audit-log layer (target-filtered, independent of `log_level`)
  + OTel layer, returning a `WorkerGuard` held for the process lifetime.

**SIGHUP hot-reload**
- On Unix, `guardrail run` spawns a task that listens for SIGHUP and
  calls `ConfigHandle::reload()` without dropping any in-flight
  connections. Reload failures are logged; the previous configuration
  stays active.

**Environment variable overlay and `GUARDRAIL_CONFIG`**
- `GUARDRAIL_UPSTREAM`, `GUARDRAIL_PORT`, `GUARDRAIL_LOG_LEVEL`,
  `GUARDRAIL_OTLP_ENDPOINT` override the corresponding TOML fields at
  startup and on reload.
- `guardrail-cli`'s `--config` flag on all three subcommands (`run`,
  `validate`, `check`) falls back to the `GUARDRAIL_CONFIG` environment
  variable (via clap's `env` feature) if the flag isn't given, then to
  `guardrail.toml`, as the docs describe. This
  had previously only been mentioned as a caveat in a code comment, never
  implemented.

**New Prometheus metrics**
- `guardrail_response_redacted_total`, `guardrail_request_duration_seconds`
  (full round-trip including upstream wait), `guardrail_upstream_errors_total{error_class}`
  (`timeout` / `connect` / `other`), `guardrail_active_connections` gauge.
- `guardrail_pipeline_duration_seconds` now accurately measures only
  pipeline evaluation time, not upstream wait.
- Grafana dashboard updated with panels for all new metrics, including an
  `active_connections` stat panel.

**Config schema rewritten**
- `[server] host/port/workers/max_body_size_bytes` with a
  `.listen_addr()` helper, `[upstream] url/timeout_secs/connect_timeout`,
  `[auth] require_key/keys`,
  `[pipeline] request_stages/response_stages/on_error` ordering arrays,
  per-stage `action: block|redact|log_only`,
  `[stages.pii_redactor.replacements]` custom tokens, `[[policy.rules]]`
  using `when`/`then` TOML nesting,
  `[observability.audit_log] path/max_size_mb`.
- `validate.rs` rewritten with full coverage: unknown stage IDs, unknown
  PII entity types, auth key requirements, ONNX model path existence,
  policy-rule "no condition set" detection, `log_format`/OTLP-scheme
  validation, audit-log path/size checks.
- `ConfigHandle::response_redactor() -> Arc<Option<PiiRedactor>>` for
  hot-reloadable response-side redaction; `loader::build_response_redactor`
  constructs it from the same entity list as the request-side stage.

**`GuardrailError::Upstream` error-type fix**
- Now `#[from] reqwest::Error` behind an optional `reqwest-errors`
  feature (enabled by default for `guardrail-proxy`), giving
  `?`-ergonomics and structured error inspection (`.is_timeout()`,
  `.is_connect()`) while preserving `guardrail-core`'s minimal dependency
  footprint for consumers who don't need `reqwest` at all.
- `classify_upstream_error` rewritten to use structured `reqwest::Error`
  inspection instead of `Display`-text matching; tests trigger real
  `reqwest` errors (non-routable address, connection-refused) instead of
  constructing synthetic string-based ones.

**Workspace-level full-pipeline benchmark**
- `crates/guardrail-test-suite/benches/pipeline.rs`: `bench_regex_stage`,
  `bench_full_pipeline_regex_only`, `bench_full_pipeline_by_size` (512B/4KB/8KB scaling),
  `bench_full_pipeline_blocked_short_circuit`. Lives in
  `guardrail-test-suite` rather than a root `benches/` directory since the
  workspace root is virtual and has no crate to attach a `[[bench]]`
  target to.
- `Pipeline::builder()` convenience constructor in `guardrail-core`
  (equivalent to `PipelineBuilder::default()`), added so benchmark and
  example code read the same way.
- New CI job `pipeline-latency-gate` in `benchmarks.yml`: hard-fails if
  any full-pipeline benchmark case exceeds 5ms (5x the 1ms p99 target),
  separate from the existing soft 150%-regression alert on classifier
  microbenchmarks.
- `just bench-pipeline` / `just bench-all` recipes.

**Developer experience and examples**
- `tests/fixtures/`: `clean_prompts.json`, `injection_prompts.json`,
  `pii_prompts.json`, `policy_cases.json`, plus a `README.md` documenting
  shape and manual smoke-test usage.
- `docker-compose.yml`: added an Ollama service (zero-API-key local LLM
  backend for dev/CI) and a Grafana service wired to the existing dashboard.
- `examples/python_client.py`, `examples/node_client.js` — OpenAI SDK
  drop-in client examples.
- `examples/curl_test.sh` — bash smoke-test script with pass/fail assertions.
- `crates/guardrail-cli/examples/minimal.rs` — embeds the pipeline
  directly as a library with zero HTTP/network usage, distinct from the
  Python/Node examples (which both talk to a *running proxy* over HTTP).
- `crates/guardrail-cli/examples/custom_stage.rs` — full worked example
  of implementing and composing a custom `Stage`.
- `justfile` — comprehensive `just` task runner (build, test, lint,
  coverage, bench, security, run, docker, examples, docs, CI).
- `.config/nextest.toml` — `default` and `ci` profiles with retry,
  thread-count, and slow-timeout settings.
- `codecov.yml` — 80% project threshold, 70% patch threshold.
- `book.toml` + `docs/SUMMARY.md` — mdBook configuration.

**Documentation**
- `docs/threat-model.md` — in-scope threats and mitigations, residual
  risks, out-of-scope threats, and security properties.
- `docs/stage-api.md` — complete Stage API reference: contract,
  `Decision` table, block codes, minimal example, custom-stage wiring,
  `Classifier` backend integration, testing recipes.
- `docs/benchmarks.md` — performance targets, CI regression policy,
  latency tables, throughput model, benchmark instructions.
- `docs/configuration.md`, `docs/policy-rules.md`,
  `guardrail.example.toml` — fully rewritten to the new schema.
- All four library crates (`guardrail-core`, `guardrail-classifiers`,
  `guardrail-config`, `guardrail-proxy`) now have explicit "Further
  reading" links to the configuration reference, threat model, and
  changelog in their top-level rustdoc — closing a gap where none of
  them had this. `guardrail-classifiers` and `guardrail-config`
  also gained a working doctest example and (for `guardrail-config`) a
  feature-flags table, neither of which existed before. `guardrail-proxy`
  gained `#![deny(missing_docs)]`, matching its sibling crates.

**CI/CD**
- `ci.yml`: `cargo nextest --profile ci`, JUnit artifact upload,
  Windows + macOS + beta-Rust matrix, `no-default-features` job, a fixed
  coverage job (single tarpaulin run → Codecov upload → 80% gate), a
  `docs` job (`rustdoc -D warnings` + mdBook build), and a
  `version-pin-check` job (see crates.io fixes below).
- `.github/workflows/audit.yml` — nightly `cargo audit` with automatic
  GitHub issue creation on findings.

### Changed

**`guardrail-proxy`'s `server.rs` decomposed from a 1135-line monolith into 5 single-responsibility modules**
- The file had accreted listener lifecycle, request routing, auth
  enforcement, response building, and error mapping into one undifferentiated
  module, with a ~535-line test block bundled at the bottom. Split by
  responsibility, following the layered-service pattern common in
  production Rust HTTP services:
  - `state.rs` — `AppState` and `ServerHandle`: pure data, no behavior.
  - `auth.rs` — `is_authorized(&AuthConfig, path, &HeaderMap) -> bool`,
    extracted as a pure function with **no I/O dependency**, specifically
    so the authorization decision is unit-testable without spinning up a
    real TCP listener. Previously this logic only had HTTP-round-trip
    test coverage (7 tests, each starting a real server); now it also has
    9 fast pure-function unit tests covering every branch directly, with
    the HTTP-level tests kept as genuine end-to-end coverage on top.
  - `error.rs` — HTTP error-response construction, the size-limited body
    reader, and upstream-error classification, grouped as "how do we
    describe a failure."
  - `handler.rs` — per-connection routing and the core proxy flow
    (`proxy_request`, `forward_to_upstream`, `maybe_redact_response`).
    Marked `pub(crate)` since it's an internal implementation detail, not
    part of the crate's public API; none of its functions are reachable
    from outside the crate.
  - **Public API surface change — confirmed semver commitment:**
    `auth::is_authorized`, `error::error_response`,
    `error::error_body_response`, `error::internal_error_response`, and
    `error::classify_upstream_error` are now `pub` — previously these
    were private to the old monolithic `server.rs` and unreachable
    outside the crate. This was a deliberate choice, not an accident of
    the refactor, and has been explicitly confirmed (not just proposed)
    as the intended design: these are well-documented, independently
    tested, reusable primitives for anyone embedding `guardrail-proxy` to
    build custom middleware on top of, matching how `tower`/`axum`/`hyper`
    expose composable pieces rather than one opaque entry point. Treat
    this as load-bearing for semver going forward — any future change to
    these five signatures is a breaking change requiring a major version
    bump, the same as any other stable public API in this crate.
  - `server.rs` — shrunk to just the listener lifecycle (`run_server`,
    the accept loop, graceful shutdown), at 490 lines including its own
    integration tests (down from 1135 lines covering everything).
  - Tests were redistributed to live with the code they test (idiomatic
    Rust convention) rather than centralized in one block: pure-function
    unit tests moved into `auth.rs`/`error.rs`/`handler.rs` alongside
    what they test; HTTP-level integration tests (12 of them, each
    spinning up a real server via `run_server`) stayed in `server.rs`,
    since that module's only remaining job is exactly "stand up a real
    listener and serve requests" — these tests prove precisely that,
    end to end.
  - No file in the crate now exceeds ~520 lines (previously one file
    alone was 1135). `lib.rs`'s module-level docs rewritten to explain
    why each module exists and what it owns.
  - Found and fixed a duplicated doc comment on `classify_upstream_error`
    (the same two-line `///` block appeared twice in a row) while reading
    the file end to end for this split.
- `docs/architecture.md`'s `guardrail-proxy` module list rewritten to
  match the new structure; also fixed a stale "five-crate workspace"
  count (it's six, including the unpublished `guardrail-test-suite`) and
  a stale `audit_log` description that still said
  `tracing_appender::rolling::RollingFileAppender` (time-based) instead
  of the custom size-based `SizeRotatingWriter` that replaced it earlier
  this session.
- `docs/stage-api.md`'s `Decision::Redact` table entry and contract list
  updated for the `entities: Vec<String>` field; added a 6th contract
  point clarifying it's best-effort (an empty `Vec` from a stage with no
  typed taxonomy to report is fine, not an error).

**Other changes**
- `[stages.pii_redaction]` renamed to `[stages.pii_redactor]`; the old
  name is still accepted via `#[serde(alias = "pii_redaction")]` for
  backward-compatible TOML files.
- `observability.json_logs` (bool) replaced by `observability.log_format`
  (`"pretty"` | `"json"`).
- `AuditRecord::from_decision` signature simplified to 4 arguments
  (`req, decision, latency_pipeline_ms, latency_total_ms`) — the PII
  entity list is read directly from `Decision::Redact`'s own `entities`
  field rather than being threaded through as a separate parameter (see
  "Critical fix" below for why).
- `forward.rs`'s `forward_request`/`read_body` use
  `.map_err(GuardrailError::from)` instead of manual string formatting.
- `PiiEntityType` and `RedactionRecord` now derive `serde::Serialize`
  (enables audit-log JSON inclusion); `RedactionRecord` documents the
  byte-offset caveat across multi-entity redaction passes.
- `examples/minimal.py` renamed to `examples/python_client.py` to match
  what it is; all cross-references updated.
- `crates/guardrail-classifiers/examples/custom_stage.rs` moved to
  `crates/guardrail-cli/examples/custom_stage.rs`, next to `minimal.rs`.
  Costs nothing — `guardrail-cli`
  already depends on both `guardrail-core` and `guardrail-classifiers`
  directly.

### Fixed

**`Pipeline::run` now correctly returns `Decision::Redact`**
- `Pipeline::run_with_observer` previously always collapsed a successful
  redaction down to `Decision::Allow` by the time it returned to the
  caller — even when a stage correctly returned `Decision::Redact`
  internally. The redacted (`mutated`) request *did* flow through to
  subsequent stages correctly; only the final decision object reaching
  the caller was wrong.
- The audit record's `pii_entities_found` field and the per-stage
  `entities_found` trace attribute depend on `Decision::Redact` reaching
  the code that fills them in.
- Fixed by having `run_with_observer` accumulate every redacting stage's
  reason and entity list across the loop and return `Decision::Redact`
  (joining reasons with `"; "`, de-duplicating entities) as the final
  decision whenever at least one stage redacted, rather than
  unconditionally falling through to `Decision::Allow`.
- `Decision::Redact` gained a new `entities: Vec<String>` field — mirroring
  how `Block` already pairs a human-readable `reason` with a
  machine-readable `code` (this part is a clean additive extension, not a
  divergence) — since the structured PII entity-type list was being
  computed correctly inside `PiiRedactor::evaluate` but then discarded,
  never reaching the audit trail. Propagated through all 9 files across
  the workspace that construct or destructure `Decision::Redact`.
- `AuditRecord::from_decision`'s signature simplified from 5 args to 4:
  the PII entity list is now read directly from `Decision::Redact`'s own
  `entities` field instead of being threaded through as a separate
  parameter that the caller had to remember to extract correctly — closing
  the exact class of bug that caused this in the first place (`server.rs`
  briefly had a `let pii_entities: Vec<String> = Vec::new(); // populated
  below` that, true to the comment's irony, was never actually populated).
- Added `test_helpers::RedactingStage` and 6 new tests in
  `guardrail-core/src/pipeline.rs` covering: a single redacting stage
  returning `Redact` (not `Allow`); multiple redacting stages accumulating
  reasons and entities; entity de-duplication across stages; redact-then-block
  precedence (block always wins, since it's the stronger guarantee); and
  that the mutated request correctly flows to and through subsequent
  stages. `Pipeline::run`'s rustdoc gained a worked doctest demonstrating
  the fixed behavior.

**crates.io publish workflow — two real release-blocking bugs found and fixed**
- `release.yml`'s `publish` job claimed "Trusted Publishing" but actually
  used a long-lived `CARGO_REGISTRY_TOKEN` secret via
  `cargo publish --no-verify` — the opposite of Trusted Publishing. Fixed
  to use `rust-lang/crates-io-auth-action@v1` to mint a short-lived
  OIDC-derived token per run; `id-token: write` moved from the workflow
  level to the `publish` job only (least privilege); removed
  `--no-verify` since the `verify` job already gates this job via `needs:`.
- **Every internal `guardrail-* = { path = "..", ... }` dependency across
  all 5 publishable crates (14 occurrences) was missing the
  `version = "..."` field crates.io requires for path dependencies.**
  This would have made the very first `cargo publish` step fail on a real
  release tag. Added explicit version pins matching the workspace
  version, plus a new CI job (`version-pin-check`) that fails the build
  if any pin drifts from `[workspace.package].version` in future version
  bumps — this can't be expressed via `version.workspace = true` (that
  shorthand only applies to a crate's own `[package].version`, not to
  dependency requirements), so an automated guard replaces what would
  otherwise be an easy-to-forget manual sync step.

**Schema-migration cleanup**
- Removed ~250 lines of orphaned, duplicate test code in
  `guardrail-config/src/loader.rs` left over from an earlier incomplete
  schema migration (caused a 3-brace structural imbalance, verified clean
  via a string/comment-aware brace-balance scan across the entire codebase).
- Fixed a sed-mangled doctest in `build_response_redactor` that had
  broken out of its TOML string literal.
- Fixed all stale `server.upstream_url`/`server.listen_addr` and
  `[stages.pii_redaction]` references across `server.rs`, `commands.rs`,
  `README.md`, `examples/README.md`, and the `guardrail-test-suite`
  integration tests.
- Removed dead imports (`PolicyActionConfig`, `PolicyConditionConfig` at
  the loader's crate-level `use`) and a redundant shadowed `use` inside
  `convert_policy_rules`.
- Duplicate `AuditRecord` struct definition in `audit.rs` (old
  lifetime-based version) removed.

**Runtime correctness**
- `active_connections` gauge is now correctly incremented/decremented
  even when `service_fn` moves the `state` clone (fixed by pre-cloning
  `service_state`).
- `pipeline_duration_seconds` no longer double-observed at the end of
  `proxy_request`.
- `forward_to_upstream` now records `upstream_errors_total` on failure.

**Test-isolation race conditions**
- The `GUARDRAIL_CONFIG` tests in `cli.rs` were initially written as 5
  separate `#[test]` functions each mutating the process-global env
  var — consolidated into one sequential test, since `cargo
  test`/`nextest` run different test functions in parallel by default.
  The same pre-existing pattern (5 separate `#[test]` functions sharing
  `GUARDRAIL_UPSTREAM`/`GUARDRAIL_PORT` across pairs of tests) was found
  in `guardrail-config/src/loader.rs` and fixed identically.

**Repository hygiene**
- Removed two orphaned, empty directory trees left over from the
  project's very first scaffolding command: a literal directory named
  `{crates` (containing nested literal-brace subdirectories like
  `{guardrail-core/src,guardrail-classifiers/src,...}`) created when an
  early `mkdir -p {crates/{...},...}` brace-expansion command was run
  under a shell that doesn't perform brace expansion, and an empty
  `tests/integration/` directory whose real counterpart is
  `crates/guardrail-test-suite/tests/proxy_e2e.rs`. Neither contained any
  files; both were pure dead weight in the tree.
- Added `.dockerignore` (previously absent entirely) — without it, every
  `docker build` invocation tarred up and transmitted the entire
  repository, including `target/` (potentially gigabytes after a local
  `cargo build`), to the Docker daemon before the `Dockerfile`'s `COPY`
  instructions got a chance to ignore anything. Exclusions are anchored
  to the build-context root and verified against every `COPY`
  instruction in the `Dockerfile` to ensure nothing actually needed by
  the build was excluded.
- Added audit-log output patterns (`guardrail-audit.ndjson*`,
  `audit-logs/`) to `.gitignore` — the default
  `observability.audit_log.path` writes to the project root, and its
  rotated `<path>.<unix_timestamp>` backups would otherwise be one
  `git add .` away from being committed by a developer testing the
  feature locally.
- Stale `examples/README.md` Python/Node.js sections didn't link to the
  actual runnable `python_client.py`/`node_client.js`/`curl_test.sh`
  files, only showing inline code snippets — added explicit file
  pointers to all three.

[Unreleased]: https://github.com/Mattral/guardrail-rs/compare/v1.0.1...HEAD
[1.0.1]: https://github.com/Mattral/guardrail-rs/compare/v1.0.0...v1.0.1
[1.0.0]: https://github.com/Mattral/guardrail-rs/compare/v0.7.0...v1.0.0
[0.7.0]: https://github.com/Mattral/guardrail-rs/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/Mattral/guardrail-rs/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/Mattral/guardrail-rs/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/Mattral/guardrail-rs/compare/v0.3.1...v0.4.0
[0.3.1]: https://github.com/Mattral/guardrail-rs/compare/v0.3.0...v0.3.1
[0.3.0]: https://github.com/Mattral/guardrail-rs/compare/v0.2.0...v0.3.0
[0.2.0]: https://github.com/Mattral/guardrail-rs/compare/v0.1.1...v0.2.0
[0.1.1]: https://github.com/Mattral/guardrail-rs/releases/tag/v0.1.1
