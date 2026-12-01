//! # guardrail-core
//!
//! Core types, pipeline, and stage trait for `guardrail-rs` — a zero-Python
//! LLM security proxy written in Rust.
//!
//! This crate contains no I/O and no async runtime. It is purely the data model
//! and the pipeline abstraction that all other crates build upon.
//!
//! ## Feature flags
//!
//! | Flag | Description | Default |
//! |------|-------------|---------|
//! | *(none)* | Base functionality, always enabled | — |
//!
//! ## Quick example
//!
//! ```rust
//! use guardrail_core::{Pipeline, PipelineBuilder, Decision};
//!
//! // Build a pipeline (stages added by guardrail-classifiers)
//! let pipeline = PipelineBuilder::default().build();
//!
//! // A pipeline with no stages always allows
//! # tokio_test::block_on(async {
//! let req = guardrail_core::test_helpers::clean_request();
//! let (decision, _req) = pipeline.run(req).await.unwrap();
//! assert_eq!(decision, Decision::Allow);
//! # });
//! ```
//!
//! ## Further reading
//!
//! - [Configuration reference](https://github.com/Mattral/guardrail-rs/blob/main/docs/configuration.md) —
//!   the full TOML schema for assembling a [`Pipeline`] via `guardrail-config`.
//! - [Threat model](https://github.com/Mattral/guardrail-rs/blob/main/docs/threat-model.md) —
//!   what guardrail-rs protects against and its explicit trust boundaries.
//! - [Stage API reference](https://github.com/Mattral/guardrail-rs/blob/main/docs/stage-api.md) —
//!   the contract every [`Stage`] implementation must satisfy.
//! - [Changelog](https://github.com/Mattral/guardrail-rs/blob/main/CHANGELOG.md) —
//!   release history and notable changes.

#![deny(missing_docs)]
#![warn(clippy::all)]

pub mod decision;
pub mod error;
pub mod pipeline;
pub mod policy;
pub mod request;

#[allow(missing_docs)]
pub mod test_helpers;

pub use decision::{BlockCode, Decision};
pub use error::GuardrailError;
pub use pipeline::{
    FailMode, InputTooLong, OversizeAction, Pipeline, PipelineBuilder, Stage, StageEvent,
    StageOutcome, StageOverloaded,
};
pub use request::{ChatMessage, ContentPart, GuardrailRequest, MessageContent, Provider, Role};
