//! # guardrail-proxy
//!
//! HTTP reverse-proxy server for `guardrail-rs`.
//!
//! This crate ties together [`guardrail_core`], [`guardrail_classifiers`], and
//! [`guardrail_config`] into a runnable server: it accepts HTTP requests
//! shaped like OpenAI/Anthropic chat-completion calls, runs them through the
//! configured [`guardrail_core::Pipeline`], and either forwards the (possibly
//! redacted) request upstream or returns a block response.
//!
//! ## Architecture
//!
//! ```text
//! ┌──────────┐     ┌────────────────┐     ┌───────────┐     ┌──────────────┐
//! │  Client  │ ──▶ │  guardrail-rs  │ ──▶ │  Pipeline  │ ──▶ │   Upstream    │
//! │          │     │  HTTP server   │     │  (Stages)  │     │  (OpenAI/...) │
//! └──────────┘     └────────────────┘     └───────────┘     └──────────────┘
//!                          │                                          │
//!                          ▼                                          │
//!                   ┌─────────────┐                                  │
//!                   │  Block JSON │ ◀─── short-circuit on Block ─────┘
//!                   │  response   │
//!                   └─────────────┘
//! ```
//!
//! ## Supported API
//!
//! [`run_server`], [`ServerHandle`] and the [`audit`] record types are this
//! crate's supported API, covered by semver. The other modules are public
//! so that the `guardrail` binary and the end-to-end tests can reach them,
//! but they are hidden from these docs and may change in any release:
//!
//! - `server`: the listener lifecycle — bind, accept, serve, shutdown
//! - `handler`: per-request routing and the core proxy flow (auth check →
//!   parse → run pipeline → forward or block)
//! - `auth`: caller authentication (`[auth]`), as a pure predicate
//! - `error`: HTTP error responses and upstream error classification
//! - `state`: connection-handler state and [`ServerHandle`]
//! - `forward`: upstream request forwarding (streaming + non-streaming)
//! - `translate`: conversion between raw JSON bodies and [`guardrail_core::GuardrailRequest`]
//! - `response` and `sse`: response-side PII redaction
//! - `telemetry`: OpenTelemetry OTLP layer and span helpers
//! - `metrics`: Prometheus metrics registry and recording helpers
//! - `audit_log`: rotating NDJSON file layer for `tracing_subscriber`
//!
//! ## Feature flags
//!
//! | Flag | Description | Default |
//! |------|-------------|---------|
//! | *(none)* | Base proxy: regex injection scanning, PII redaction, policy engine, Prometheus metrics, OTel tracing, NDJSON audit log | — |
//! | `onnx` | Enables the semantic injection/toxicity classifiers via `guardrail-classifiers/onnx` and `guardrail-config/onnx` | off |
//!
//! ## Quick example
//!
//! Most applications run guardrail-proxy via the `guardrail` CLI binary
//! rather than embedding [`run_server`] directly, but it is fully usable as
//! a library:
//!
//! ```rust,no_run
//! use guardrail_config::ConfigHandle;
//! use std::sync::Arc;
//!
//! # tokio_test::block_on(async {
//! let config = Arc::new(ConfigHandle::load("guardrail.toml").unwrap());
//! let handle = guardrail_proxy::run_server(config).await.unwrap();
//! println!("listening on {}", handle.local_addr());
//! handle.shutdown();
//! # });
//! ```
//!
//! ## Further reading
//!
//! - [Configuration reference](https://github.com/Mattral/guardrail-rs/blob/main/docs/configuration.md) —
//!   every TOML key this server consumes, including `[auth]` and `[observability]`.
//! - [Threat model](https://github.com/Mattral/guardrail-rs/blob/main/docs/threat-model.md) —
//!   what this proxy protects against, caller authentication, and residual risks.
//! - [Architecture](https://github.com/Mattral/guardrail-rs/blob/main/docs/architecture.md) —
//!   request/response pipeline diagram and hot-reload behavior.
//! - [Changelog](https://github.com/Mattral/guardrail-rs/blob/main/CHANGELOG.md) —
//!   release history and notable changes.

#![deny(missing_docs)]
#![warn(clippy::all)]

pub mod audit;
#[doc(hidden)]
pub mod audit_log;
#[doc(hidden)]
pub mod auth;
#[doc(hidden)]
pub mod error;
#[doc(hidden)]
pub mod forward;
pub(crate) mod handler;
#[doc(hidden)]
pub mod metrics;
#[doc(hidden)]
pub mod response;
#[doc(hidden)]
pub mod server;
#[doc(hidden)]
pub mod sse;
#[doc(hidden)]
pub mod state;
#[doc(hidden)]
pub mod telemetry;
#[doc(hidden)]
pub mod translate;

pub use server::{run_server, ServerHandle};
