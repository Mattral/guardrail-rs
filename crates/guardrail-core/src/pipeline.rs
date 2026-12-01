//! The pipeline abstraction: `Stage` trait, `Pipeline`, and `PipelineBuilder`.

use std::sync::Arc;
use std::time::Duration;

use crate::{
    decision::{BlockCode, Decision},
    error::GuardrailError,
    request::GuardrailRequest,
};

/// Block code returned when a stage configured with [`FailMode::Closed`]
/// errors instead of producing a decision.
pub const STAGE_ERROR_CODE: &str = "stage_error";

/// Block code returned when a stage reports [`InputTooLong`] with
/// [`OversizeAction::Block`].
pub const OVERSIZE_BLOCK_CODE: &str = "input_too_long_for_classifier";

/// What a stage does with input larger than it can check, such as more text
/// than an ONNX classifier scores per request.
///
/// This is a policy decision, separate from [`FailMode`]: an input that is
/// too long is not a failure of the stage, and failing open on it would let
/// anyone skip the stage by padding their input.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OversizeAction {
    /// Block the request with code [`OVERSIZE_BLOCK_CODE`] (the default).
    #[default]
    Block,
    /// Let the request continue without this stage's check.
    Allow,
}

/// Why a stage found its input too large to check.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OversizeReason {
    /// The input's size is over the stage's limit.
    OverLimit,
    /// The input is larger than the stage will measure, and the part it
    /// did measure doesn't settle whether it is over the limit. Measuring
    /// the rest would cost what the limit is there to bound.
    Unmeasured,
}

/// Returned by a stage whose input is larger than it can check, wrapped in
/// [`GuardrailError::StageFailed`] (see [`InputTooLong::into_error`]).
///
/// The pipeline resolves it with [`InputTooLong::action`], not with the
/// stage's [`FailMode`], and reports [`StageOutcome::OversizeBlocked`] or
/// [`StageOutcome::OversizeAllowed`] with its [`InputTooLong::reason`].
///
/// # Examples
///
/// ```rust
/// use guardrail_core::pipeline::{InputTooLong, OversizeAction, OversizeReason};
///
/// let err = InputTooLong {
///     size: 17,
///     limit: 16,
///     reason: OversizeReason::OverLimit,
///     action: OversizeAction::Block,
/// }
/// .into_error("onnx_injection");
/// assert_eq!(err.input_too_long().unwrap().size, 17);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("input size {size} is over this stage's limit of {limit}")]
pub struct InputTooLong {
    /// How big the input is, in the stage's own unit (for the ONNX
    /// classifiers, windows of tokens). With [`OversizeReason::Unmeasured`],
    /// the size of the part that was measured.
    pub size: usize,
    /// The most the stage checks, in the same unit.
    pub limit: usize,
    /// Why the input is too large to check.
    pub reason: OversizeReason,
    /// What the pipeline should do with the request.
    pub action: OversizeAction,
}

impl InputTooLong {
    /// Wrap as the error a stage named `stage` returns.
    pub fn into_error(self, stage: impl Into<String>) -> GuardrailError {
        GuardrailError::stage_failed(stage, self)
    }
}

/// Returned by a stage whose wait queue is full, wrapped in
/// [`GuardrailError::StageFailed`] (see [`StageOverloaded::into_error`]).
///
/// The pipeline resolves it with the stage's [`FailMode`]:
/// [`FailMode::Open`] skips the stage for this request
/// ([`StageOutcome::OverloadSkipped`]); [`FailMode::Closed`] stops the
/// pipeline and returns the error ([`StageOutcome::OverloadRejected`]), which
/// a server answers with `503` rather than a block.
///
/// # Examples
///
/// ```rust
/// use guardrail_core::pipeline::StageOverloaded;
///
/// let err = StageOverloaded { limit: 4 }.into_error("toxicity");
/// assert_eq!(err.stage_overloaded(), Some(("toxicity", &StageOverloaded { limit: 4 })));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[error("this stage already has {limit} requests waiting")]
pub struct StageOverloaded {
    /// The most requests the stage lets wait at once.
    pub limit: usize,
}

impl StageOverloaded {
    /// Wrap as the error a stage named `stage` returns.
    pub fn into_error(self, stage: impl Into<String>) -> GuardrailError {
        GuardrailError::stage_failed(stage, self)
    }
}

/// What the pipeline does when a stage returns `Err` instead of a decision.
///
/// Set per stage with [`PipelineBuilder::stage_with_fail_mode`]. Stages added
/// with [`PipelineBuilder::stage`] use [`FailMode::Open`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FailMode {
    /// Treat the error as `Decision::Allow` and keep evaluating later
    /// stages (fail-open). The default.
    #[default]
    Open,
    /// Stop and return `Decision::Block` with code [`STAGE_ERROR_CODE`]
    /// (fail-closed).
    Closed,
}

/// How one stage evaluation ended. Reported to the observer passed to
/// [`Pipeline::run_with_events`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum StageOutcome {
    /// The stage returned a decision (allow, redact, or block).
    Completed,
    /// The stage errored and the request continued unchecked by it
    /// ([`FailMode::Open`]).
    ErrorAllowed,
    /// The stage errored and the request was blocked ([`FailMode::Closed`]).
    ErrorBlocked,
    /// The input was too long for the stage, which was configured to let
    /// it through unchecked ([`OversizeAction::Allow`]).
    OversizeAllowed(OversizeReason),
    /// The input was too long for the stage and the request was blocked
    /// ([`OversizeAction::Block`]).
    OversizeBlocked(OversizeReason),
    /// The stage's wait queue was full and the request continued unchecked
    /// by it ([`FailMode::Open`]; see [`StageOverloaded`]).
    OverloadSkipped,
    /// The stage's wait queue was full and the pipeline stopped with the
    /// [`StageOverloaded`] error ([`FailMode::Closed`]).
    OverloadRejected,
}

/// One stage evaluation, as reported to [`Pipeline::run_with_events`].
#[derive(Debug, Clone, Copy)]
pub struct StageEvent {
    /// The stage's [`Stage::name`].
    pub stage: &'static str,
    /// Wall-clock time the stage's `evaluate` call took.
    pub elapsed: Duration,
    /// How the evaluation ended.
    pub outcome: StageOutcome,
}

/// Every processing unit in the pipeline implements this trait.
///
/// Stages are stateless with respect to individual requests; all shared state
/// (e.g., compiled regexes, ONNX sessions) is held behind `Arc` in the
/// implementor. This allows stages to be shared across many concurrent requests
/// without synchronization overhead on the hot path.
///
/// ## Contract
///
/// - A stage **must not** mutate the request in-place; instead it expresses
///   mutations by returning `Decision::Redact` with a new `GuardrailRequest`.
/// - A stage **must** be `Send + Sync + 'static` so it can be used in a
///   multi-threaded Tokio runtime.
/// - On error (e.g. a failed model inference), return `Err` rather than
///   choosing an outcome yourself. The pipeline applies the stage's
///   [`FailMode`]: allow and continue by default, or block if the stage was
///   added with [`FailMode::Closed`]. Swallowing the error inside the stage
///   would silently bypass a fail-closed configuration.
// `async_trait` marks the generated method `#[must_use]` even though its
// boxed-future return type already is; clippy 1.99+ flags the redundancy
// inside the macro expansion, which we can't change from here.
#[allow(clippy::double_must_use)]
#[async_trait::async_trait]
pub trait Stage: Send + Sync + 'static {
    /// Human-readable identifier used in logs, metrics, and traces.
    fn name(&self) -> &'static str;

    /// Evaluate a request and return a `Decision`.
    ///
    /// # Errors
    ///
    /// Returns an error if the stage could not reach a decision (for
    /// example, model inference failed). The pipeline turns the error into
    /// `Allow` or `Block` according to the stage's [`FailMode`].
    async fn evaluate(&self, req: &GuardrailRequest) -> Result<Decision, GuardrailError>;
}

/// A sequential pipeline of stages evaluated in order.
///
/// The first `Block` decision short-circuits the pipeline; no subsequent stages
/// are run. `Redact` decisions update the working request for subsequent stages.
///
/// # Examples
///
/// ```rust
/// use guardrail_core::{Pipeline, PipelineBuilder, Decision};
///
/// # tokio_test::block_on(async {
/// let pipeline = PipelineBuilder::default().build();
/// let req = guardrail_core::test_helpers::clean_request();
/// let (decision, _) = pipeline.run(req).await.unwrap();
/// assert_eq!(decision, Decision::Allow);
/// # });
/// ```
pub struct Pipeline {
    stages: Vec<(Arc<dyn Stage>, FailMode)>,
    stage_timeout: Option<Duration>,
}

impl Pipeline {
    /// Create a pipeline from a list of stages, all using [`FailMode::Open`].
    ///
    /// Use [`PipelineBuilder::stage_with_fail_mode`] to set a different
    /// fail mode per stage.
    pub fn new(stages: Vec<Arc<dyn Stage>>) -> Self {
        Self {
            stages: stages.into_iter().map(|s| (s, FailMode::Open)).collect(),
            stage_timeout: None,
        }
    }

    /// Start building a pipeline fluently.
    ///
    /// Equivalent to [`PipelineBuilder::default()`]; provided as a
    /// convenience entry point so call sites can write `Pipeline::builder()`
    /// without importing `PipelineBuilder` directly.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use guardrail_core::Pipeline;
    /// use guardrail_core::test_helpers::PassthroughStage;
    ///
    /// let pipeline = Pipeline::builder()
    ///     .stage(PassthroughStage)
    ///     .build();
    /// assert_eq!(pipeline.len(), 1);
    /// ```
    pub fn builder() -> PipelineBuilder {
        PipelineBuilder::default()
    }

    /// Returns the number of stages in this pipeline.
    pub fn len(&self) -> usize {
        self.stages.len()
    }

    /// Returns `true` if the pipeline contains no stages.
    pub fn is_empty(&self) -> bool {
        self.stages.is_empty()
    }

    /// Evaluate a request against all configured stages and return a final decision.
    ///
    /// Stages are run in order. The first `Block` decision short-circuits evaluation.
    /// `Redact` decisions update the request for downstream stages.
    ///
    /// Run every stage in order against `req`, short-circuiting on the
    /// first `Decision::Block`.
    ///
    /// If one or more stages return `Decision::Redact`, evaluation
    /// continues (subsequent stages see the mutated request), and the
    /// **final returned decision is `Decision::Redact`** — not `Allow` —
    /// with `reason` being every redacting stage's reason joined by `"; "`
    /// and `entities` being the de-duplicated union of every redacting
    /// stage's entity list. Only if no stage redacted *and* no stage
    /// blocked does the pipeline return `Decision::Allow`.
    ///
    /// A stage that returns `Err` is handled by its [`FailMode`]: with
    /// [`FailMode::Open`] (the default) evaluation continues as if it had
    /// allowed; with [`FailMode::Closed`] the pipeline stops and returns
    /// `Decision::Block` with code [`STAGE_ERROR_CODE`]. Use
    /// [`Pipeline::run_with_events`] to find out whether that happened.
    ///
    /// # Errors
    ///
    /// Returns the stage's error when a stage with [`FailMode::Closed`]
    /// reports its wait queue full ([`StageOverloaded`]; check with
    /// [`GuardrailError::stage_overloaded`]). Every other stage error is
    /// resolved by the stage's [`FailMode`] as described above.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use guardrail_core::{Pipeline, PipelineBuilder, Decision};
    ///
    /// # tokio_test::block_on(async {
    /// let pipeline = PipelineBuilder::default().build();
    /// let req = guardrail_core::test_helpers::clean_request();
    /// let (decision, _req) = pipeline.run(req).await.unwrap();
    /// assert_eq!(decision, Decision::Allow);
    /// # });
    /// ```
    ///
    /// A pipeline with a redacting stage returns `Decision::Redact` as its
    /// **final** decision, not `Allow` — this is the behavior callers such
    /// as `guardrail-proxy`'s audit log and `redacted_total` metric depend
    /// on:
    ///
    /// ```rust
    /// use guardrail_core::{Pipeline, Decision};
    /// # use guardrail_core::{Stage, error::GuardrailError, request::GuardrailRequest};
    /// # use async_trait::async_trait;
    /// #
    /// # struct AlwaysRedacts;
    /// # #[async_trait]
    /// # impl Stage for AlwaysRedacts {
    /// #     fn name(&self) -> &'static str { "always_redacts" }
    /// #     async fn evaluate(&self, req: &GuardrailRequest) -> Result<Decision, GuardrailError> {
    /// #         Ok(Decision::Redact {
    /// #             reason: "test redaction".into(),
    /// #             mutated: req.clone(),
    /// #             entities: vec!["email".into()],
    /// #         })
    /// #     }
    /// # }
    /// # tokio_test::block_on(async {
    /// let pipeline = Pipeline::builder().stage(AlwaysRedacts).build();
    /// let req = guardrail_core::test_helpers::clean_request();
    /// let (decision, _req) = pipeline.run(req).await.unwrap();
    /// match decision {
    ///     Decision::Redact { entities, .. } => assert_eq!(entities, vec!["email"]),
    ///     other => panic!("expected Redact, got {other:?}"),
    /// }
    /// # });
    /// ```
    pub async fn run(
        &self,
        req: GuardrailRequest,
    ) -> Result<(Decision, GuardrailRequest), GuardrailError> {
        self.run_with_observer(req, |_stage, _elapsed| {}).await
    }

    /// Like [`Pipeline::run`], but invokes `observer(stage_name, elapsed)`
    /// after each stage evaluation (including failed/blocked stages).
    ///
    /// This is used by `guardrail-proxy` to record per-stage latency
    /// histograms without coupling `guardrail-core` to a metrics backend.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use guardrail_core::{PipelineBuilder, test_helpers::clean_request};
    /// use std::time::Duration;
    ///
    /// # tokio_test::block_on(async {
    /// let pipeline = PipelineBuilder::default().build();
    /// let mut observed: Vec<(String, Duration)> = Vec::new();
    ///
    /// let (decision, _req) = pipeline
    ///     .run_with_observer(clean_request(), |stage, elapsed| {
    ///         observed.push((stage.to_string(), elapsed));
    ///     })
    ///     .await
    ///     .unwrap();
    ///
    /// assert!(observed.is_empty()); // empty pipeline has no stages
    /// # });
    /// ```
    pub async fn run_with_observer<F>(
        &self,
        req: GuardrailRequest,
        mut observer: F,
    ) -> Result<(Decision, GuardrailRequest), GuardrailError>
    where
        F: FnMut(&str, std::time::Duration),
    {
        self.run_with_events(req, |event| observer(event.stage, event.elapsed))
            .await
    }

    /// Like [`Pipeline::run`], but invokes `observer` with a [`StageEvent`]
    /// after each stage evaluation, including whether the stage errored and
    /// how its [`FailMode`] resolved the error.
    ///
    /// This is how callers make fail-open events visible: count
    /// [`StageOutcome::ErrorAllowed`] to see requests that went through
    /// without a stage's check.
    ///
    /// # Errors
    ///
    /// Same as [`Pipeline::run`].
    ///
    /// # Examples
    ///
    /// ```rust
    /// use guardrail_core::pipeline::{FailMode, StageOutcome};
    /// use guardrail_core::test_helpers::{clean_request, ErrorStage};
    /// use guardrail_core::{Decision, PipelineBuilder};
    ///
    /// # tokio_test::block_on(async {
    /// let pipeline = PipelineBuilder::default()
    ///     .stage_with_fail_mode(ErrorStage, FailMode::Closed)
    ///     .build();
    ///
    /// let mut outcomes = Vec::new();
    /// let (decision, _req) = pipeline
    ///     .run_with_events(clean_request(), |event| outcomes.push(event.outcome))
    ///     .await
    ///     .unwrap();
    ///
    /// assert!(matches!(decision, Decision::Block { .. }));
    /// assert_eq!(outcomes, vec![StageOutcome::ErrorBlocked]);
    /// # });
    /// ```
    pub async fn run_with_events<F>(
        &self,
        mut req: GuardrailRequest,
        mut observer: F,
    ) -> Result<(Decision, GuardrailRequest), GuardrailError>
    where
        F: FnMut(&StageEvent),
    {
        // Accumulated across all stages that redact (not just the first or
        // last). A pipeline with both `pii_redactor` and a custom
        // redacting stage must report the union of both as the final
        // decision — previously this state was discarded entirely and the
        // pipeline always returned `Decision::Allow` even after a
        // successful redaction, which meant `Decision::Redact` could never
        // actually reach callers (the audit log's "redact" case, the
        // `guardrail_redacted_total` metric, and `guardrail check`'s
        // redact output were all unreachable dead code).
        let mut redaction_reasons: Vec<String> = Vec::new();
        let mut redaction_entities: Vec<String> = Vec::new();

        for (stage, fail_mode) in &self.stages {
            let stage_name = stage.name();
            tracing::debug!(stage = stage_name, "evaluating stage");

            let span = stage_span(stage_name);
            let stage_start = std::time::Instant::now();
            let evaluation = tracing::Instrument::instrument(stage.evaluate(&req), span.clone());
            let result = match self.stage_timeout {
                None => evaluation.await,
                Some(limit) => tokio::time::timeout(limit, evaluation)
                    .await
                    .unwrap_or_else(|_| {
                        Err(GuardrailError::Internal(format!(
                            "stage timed out after {} ms",
                            limit.as_millis()
                        )))
                    }),
            };
            let elapsed = stage_start.elapsed();

            let decision = match result {
                Err(e) if e.stage_overloaded().is_some() => match fail_mode {
                    FailMode::Open => {
                        tracing::warn!(
                            stage = stage_name,
                            "stage queue full; skipping the stage for this request"
                        );
                        observer(&StageEvent {
                            stage: stage_name,
                            elapsed,
                            outcome: StageOutcome::OverloadSkipped,
                        });
                        Decision::Allow
                    }
                    FailMode::Closed => {
                        tracing::info!(stage = stage_name, "stage queue full; rejecting request");
                        observer(&StageEvent {
                            stage: stage_name,
                            elapsed,
                            outcome: StageOutcome::OverloadRejected,
                        });
                        return Err(e);
                    }
                },
                Err(e) if e.input_too_long().is_some() => {
                    let too_long = *e.input_too_long().expect("checked by the guard");
                    resolve_oversize(stage_name, elapsed, too_long, &mut observer)
                }
                Ok(d) => {
                    observer(&StageEvent {
                        stage: stage_name,
                        elapsed,
                        outcome: StageOutcome::Completed,
                    });
                    d
                }
                Err(e) => match fail_mode {
                    FailMode::Open => {
                        tracing::warn!(
                            stage = stage_name,
                            error = %e,
                            "stage failed; failing open (allow)"
                        );
                        observer(&StageEvent {
                            stage: stage_name,
                            elapsed,
                            outcome: StageOutcome::ErrorAllowed,
                        });
                        Decision::Allow
                    }
                    FailMode::Closed => {
                        tracing::error!(
                            stage = stage_name,
                            error = %e,
                            "stage failed; failing closed (block)"
                        );
                        observer(&StageEvent {
                            stage: stage_name,
                            elapsed,
                            outcome: StageOutcome::ErrorBlocked,
                        });
                        // The error text stays in the log: it can name model
                        // paths and other internals, and this reason is
                        // returned to the caller in the 403 body.
                        Decision::Block {
                            reason: format!(
                                "stage '{stage_name}' failed and is configured to fail closed"
                            ),
                            code: BlockCode::Custom(STAGE_ERROR_CODE.into()),
                        }
                    }
                },
            };

            span.record("decision", decision.name());
            if let Decision::Redact { entities, .. } = &decision {
                span.record("entities_found", entities.len());
            }
            tracing::debug!(
                stage = stage_name,
                decision = decision.name(),
                "stage decision"
            );

            match decision {
                Decision::Allow => continue,
                Decision::Redact {
                    reason,
                    mutated,
                    entities,
                } => {
                    tracing::info!(stage = stage_name, reason = %reason, "request redacted");
                    req = mutated;
                    redaction_reasons.push(reason);
                    for entity in entities {
                        if !redaction_entities.contains(&entity) {
                            redaction_entities.push(entity);
                        }
                    }
                }
                Decision::Block { reason, code } => {
                    tracing::info!(
                        stage = stage_name,
                        reason = %reason,
                        code = %code,
                        "request blocked"
                    );
                    return Ok((Decision::Block { reason, code }, req));
                }
            }
        }

        if redaction_reasons.is_empty() {
            Ok((Decision::Allow, req))
        } else {
            Ok((
                Decision::Redact {
                    reason: redaction_reasons.join("; "),
                    mutated: req.clone(),
                    entities: redaction_entities,
                },
                req,
            ))
        }
    }
}

/// The span the pipeline opens around each stage's `evaluate`: named
/// `guardrail.stage.<stage>` for OpenTelemetry, with the stage's
/// `decision` (and, for a redaction, `entities_found`) recorded once it is
/// known. Target `guardrail::trace`.
pub fn stage_span(stage: &str) -> tracing::Span {
    tracing::info_span!(
        target: "guardrail::trace",
        "guardrail.stage",
        otel.name = %format_args!("guardrail.stage.{stage}"),
        stage = stage,
        decision = tracing::field::Empty,
        entities_found = tracing::field::Empty,
    )
}

/// Turn a stage's [`InputTooLong`] into its decision, and report it.
fn resolve_oversize<F>(
    stage: &'static str,
    elapsed: Duration,
    too_long: InputTooLong,
    observer: &mut F,
) -> Decision
where
    F: FnMut(&StageEvent),
{
    let (outcome, decision) = match too_long.action {
        OversizeAction::Allow => {
            tracing::warn!(
                stage,
                size = too_long.size,
                limit = too_long.limit,
                reason = ?too_long.reason,
                "input too long for stage; allowed unchecked (on_oversize = allow)"
            );
            (
                StageOutcome::OversizeAllowed(too_long.reason),
                Decision::Allow,
            )
        }
        OversizeAction::Block => {
            tracing::info!(
                stage,
                size = too_long.size,
                limit = too_long.limit,
                reason = ?too_long.reason,
                "input too long for stage; blocked"
            );
            let decision = Decision::Block {
                reason: format!("input is too long for stage '{stage}' to check"),
                code: BlockCode::Custom(OVERSIZE_BLOCK_CODE.into()),
            };
            (StageOutcome::OversizeBlocked(too_long.reason), decision)
        }
    };
    observer(&StageEvent {
        stage,
        elapsed,
        outcome,
    });
    decision
}

/// Builder for ergonomic pipeline construction.
///
/// # Examples
///
/// ```rust
/// use guardrail_core::PipelineBuilder;
///
/// let pipeline = PipelineBuilder::default()
///     // .stage(MyStage::new())  // add stages here
///     .build();
///
/// assert_eq!(pipeline.len(), 0);
/// ```
#[derive(Default)]
pub struct PipelineBuilder {
    stages: Vec<(Arc<dyn Stage>, FailMode)>,
    stage_timeout: Option<Duration>,
}

impl PipelineBuilder {
    /// Add a stage to the pipeline with [`FailMode::Open`]. Stages are
    /// evaluated in the order they are added.
    pub fn stage(self, s: impl Stage) -> Self {
        self.stage_with_fail_mode(s, FailMode::Open)
    }

    /// Add a pre-boxed stage (useful when the stage is already behind an
    /// `Arc`) with [`FailMode::Open`].
    pub fn arc_stage(self, s: Arc<dyn Stage>) -> Self {
        self.arc_stage_with_fail_mode(s, FailMode::Open)
    }

    /// Add a stage with an explicit [`FailMode`] for when it returns `Err`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use guardrail_core::pipeline::{FailMode, STAGE_ERROR_CODE};
    /// use guardrail_core::test_helpers::{clean_request, ErrorStage};
    /// use guardrail_core::{Decision, PipelineBuilder};
    ///
    /// # tokio_test::block_on(async {
    /// let pipeline = PipelineBuilder::default()
    ///     .stage_with_fail_mode(ErrorStage, FailMode::Closed)
    ///     .build();
    /// let (decision, _req) = pipeline.run(clean_request()).await.unwrap();
    /// match decision {
    ///     Decision::Block { code, .. } => assert_eq!(code.as_str(), STAGE_ERROR_CODE),
    ///     other => panic!("expected Block, got {other:?}"),
    /// }
    /// # });
    /// ```
    pub fn stage_with_fail_mode(self, s: impl Stage, fail_mode: FailMode) -> Self {
        self.arc_stage_with_fail_mode(Arc::new(s), fail_mode)
    }

    /// Add a pre-boxed stage with an explicit [`FailMode`].
    pub fn arc_stage_with_fail_mode(mut self, s: Arc<dyn Stage>, fail_mode: FailMode) -> Self {
        self.stages.push((s, fail_mode));
        self
    }

    /// Give every stage at most `limit` to answer (default: no limit). A
    /// stage that runs over is treated as an error and resolved with its
    /// [`FailMode`], so with [`FailMode::Open`] a slow stage is skipped.
    ///
    /// Requires a Tokio runtime with the timer enabled. A stage that
    /// started blocking work (e.g. `spawn_blocking`) keeps running it in
    /// the background after the timeout.
    #[must_use]
    pub fn stage_timeout(mut self, limit: Option<Duration>) -> Self {
        self.stage_timeout = limit;
        self
    }

    /// Consume the builder and return a configured `Pipeline`.
    pub fn build(self) -> Pipeline {
        Pipeline {
            stages: self.stages,
            stage_timeout: self.stage_timeout,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_helpers::{clean_request, BlockingStage, PassthroughStage};

    #[tokio::test]
    async fn test_empty_pipeline_allows() {
        let pipeline = PipelineBuilder::default().build();
        let req = clean_request();
        let (decision, _) = pipeline.run(req).await.unwrap();
        assert_eq!(decision, Decision::Allow);
    }

    #[tokio::test]
    async fn test_single_pass_stage_allows() {
        let pipeline = PipelineBuilder::default().stage(PassthroughStage).build();
        let req = clean_request();
        let (decision, _) = pipeline.run(req).await.unwrap();
        assert_eq!(decision, Decision::Allow);
    }

    #[tokio::test]
    async fn test_blocking_stage_short_circuits() {
        let pipeline = PipelineBuilder::default()
            .stage(BlockingStage)
            .stage(PassthroughStage)
            .build();
        let req = clean_request();
        let (decision, _) = pipeline.run(req).await.unwrap();
        assert!(matches!(decision, Decision::Block { .. }));
    }

    #[tokio::test]
    async fn test_single_redacting_stage_returns_redact_not_allow() {
        // Regression test: the pipeline previously always collapsed a
        // successful redaction down to `Decision::Allow` by the time
        // `run()` returned, even though the stage itself correctly
        // returned `Decision::Redact`. This made `Decision::Redact`
        // unreachable from any caller of `Pipeline::run`.
        use crate::test_helpers::RedactingStage;

        let pipeline = PipelineBuilder::default()
            .stage(RedactingStage::new(
                "PII detected and redacted: Email",
                vec!["email".to_string()],
            ))
            .build();

        let req = clean_request();
        let (decision, _) = pipeline.run(req).await.unwrap();

        match decision {
            Decision::Redact {
                reason, entities, ..
            } => {
                assert_eq!(reason, "PII detected and redacted: Email");
                assert_eq!(entities, vec!["email".to_string()]);
            }
            other => panic!("expected Decision::Redact, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_multiple_redacting_stages_accumulate_reasons_and_entities() {
        use crate::test_helpers::RedactingStage;

        let pipeline = PipelineBuilder::default()
            .stage(RedactingStage::with_name(
                "stage_a",
                "redacted email",
                vec!["email".to_string()],
            ))
            .stage(RedactingStage::with_name(
                "stage_b",
                "redacted phone",
                vec!["phone".to_string()],
            ))
            .build();

        let req = clean_request();
        let (decision, _) = pipeline.run(req).await.unwrap();

        match decision {
            Decision::Redact {
                reason, entities, ..
            } => {
                assert_eq!(reason, "redacted email; redacted phone");
                assert_eq!(entities, vec!["email".to_string(), "phone".to_string()]);
            }
            other => panic!("expected Decision::Redact, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_duplicate_entities_across_stages_are_deduplicated() {
        use crate::test_helpers::RedactingStage;

        // Two stages both report "email" — the final entity list must not
        // contain it twice.
        let pipeline = PipelineBuilder::default()
            .stage(RedactingStage::with_name(
                "stage_a",
                "first pass",
                vec!["email".to_string()],
            ))
            .stage(RedactingStage::with_name(
                "stage_b",
                "second pass",
                vec!["email".to_string(), "phone".to_string()],
            ))
            .build();

        let req = clean_request();
        let (decision, _) = pipeline.run(req).await.unwrap();

        match decision {
            Decision::Redact { entities, .. } => {
                assert_eq!(entities, vec!["email".to_string(), "phone".to_string()]);
            }
            other => panic!("expected Decision::Redact, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn test_redact_then_block_returns_block_not_redact() {
        // A request that gets redacted by an earlier stage and then blocked
        // by a later stage must surface as Block — blocking always takes
        // priority since it's a stronger guarantee (the request never
        // reaches the upstream either way).
        use crate::test_helpers::RedactingStage;

        let pipeline = PipelineBuilder::default()
            .stage(RedactingStage::new(
                "redacted first",
                vec!["email".to_string()],
            ))
            .stage(BlockingStage)
            .build();

        let req = clean_request();
        let (decision, _) = pipeline.run(req).await.unwrap();

        assert!(matches!(decision, Decision::Block { .. }));
    }

    #[tokio::test]
    async fn test_redacted_request_is_passed_to_subsequent_stages() {
        // The mutated request from a redacting stage must be visible to
        // stages that run after it (already correctly implemented before
        // this fix, but verified here alongside the new accumulation logic
        // to guard against a future regression).
        use crate::test_helpers::RedactingStage;

        let pipeline = PipelineBuilder::default()
            .stage(RedactingStage::new("redact", vec!["email".to_string()]))
            .stage(PassthroughStage)
            .build();

        let req = clean_request();
        let (decision, final_req) = pipeline.run(req.clone()).await.unwrap();

        assert!(matches!(decision, Decision::Redact { .. }));
        // RedactingStage's `mutated` is `req.clone()` (identical content in
        // this test helper), but the key invariant is that the SAME final
        // request flows through to PassthroughStage and out the other end
        // without being silently reset to the original.
        assert_eq!(final_req.user_text(), req.user_text());
    }

    #[tokio::test]
    async fn test_pipeline_len() {
        let pipeline = PipelineBuilder::default()
            .stage(PassthroughStage)
            .stage(PassthroughStage)
            .build();
        assert_eq!(pipeline.len(), 2);
        assert!(!pipeline.is_empty());
    }

    #[tokio::test]
    async fn test_run_with_observer_records_each_stage() {
        let pipeline = PipelineBuilder::default()
            .stage(PassthroughStage)
            .stage(PassthroughStage)
            .build();

        let mut observed = Vec::new();
        let (decision, _) = pipeline
            .run_with_observer(clean_request(), |stage, elapsed| {
                observed.push((stage.to_string(), elapsed));
            })
            .await
            .unwrap();

        assert_eq!(decision, Decision::Allow);
        assert_eq!(observed.len(), 2);
        assert!(observed.iter().all(|(name, _)| name == "passthrough"));
    }

    #[tokio::test]
    async fn test_erroring_stage_fails_open_by_default_and_continues() {
        use crate::test_helpers::ErrorStage;

        let pipeline = PipelineBuilder::default()
            .stage(ErrorStage)
            .stage(BlockingStage)
            .build();

        let mut outcomes = Vec::new();
        let (decision, _) = pipeline
            .run_with_events(clean_request(), |e| outcomes.push((e.stage, e.outcome)))
            .await
            .unwrap();

        // The error is treated as Allow, so the next stage still runs.
        assert!(matches!(decision, Decision::Block { .. }));
        assert_eq!(
            outcomes,
            vec![
                ("error_stage", StageOutcome::ErrorAllowed),
                ("blocking", StageOutcome::Completed),
            ]
        );
    }

    #[tokio::test]
    async fn test_erroring_stage_with_fail_closed_blocks_and_short_circuits() {
        use crate::test_helpers::ErrorStage;

        let pipeline = PipelineBuilder::default()
            .stage_with_fail_mode(ErrorStage, FailMode::Closed)
            .stage(PassthroughStage)
            .build();

        let mut outcomes = Vec::new();
        let (decision, _) = pipeline
            .run_with_events(clean_request(), |e| outcomes.push((e.stage, e.outcome)))
            .await
            .unwrap();

        match decision {
            Decision::Block { code, reason } => {
                assert_eq!(code.as_str(), STAGE_ERROR_CODE);
                assert!(reason.contains("error_stage"));
                // The internal error text must not reach the caller.
                assert!(!reason.contains("simulated stage failure"));
            }
            other => panic!("expected Block, got {other:?}"),
        }
        assert_eq!(outcomes, vec![("error_stage", StageOutcome::ErrorBlocked)]);
    }

    /// A stage that takes `.0` to answer.
    struct SlowStage(Duration);

    #[async_trait::async_trait]
    impl Stage for SlowStage {
        fn name(&self) -> &'static str {
            "slow"
        }
        async fn evaluate(&self, _req: &GuardrailRequest) -> Result<Decision, GuardrailError> {
            tokio::time::sleep(self.0).await;
            Ok(Decision::Allow)
        }
    }

    #[tokio::test]
    async fn test_full_queue_on_fail_open_stage_skips_it() {
        use crate::test_helpers::OverloadedStage;
        let pipeline = PipelineBuilder::default()
            .stage_with_fail_mode(OverloadedStage, FailMode::Open)
            .stage(PassthroughStage)
            .build();
        let mut outcomes = Vec::new();
        let (decision, _) = pipeline
            .run_with_events(clean_request(), |e| outcomes.push(e.outcome))
            .await
            .unwrap();
        assert_eq!(decision, Decision::Allow);
        assert_eq!(
            outcomes,
            vec![StageOutcome::OverloadSkipped, StageOutcome::Completed]
        );
    }

    #[tokio::test]
    async fn test_full_queue_on_fail_closed_stage_returns_the_error() {
        use crate::test_helpers::OverloadedStage;
        let pipeline = PipelineBuilder::default()
            .stage_with_fail_mode(OverloadedStage, FailMode::Closed)
            .stage(PassthroughStage)
            .build();
        let mut outcomes = Vec::new();
        let err = pipeline
            .run_with_events(clean_request(), |e| outcomes.push(e.outcome))
            .await
            .unwrap_err();
        assert_eq!(
            err.stage_overloaded(),
            Some(("overloaded_stage", &StageOverloaded { limit: 4 }))
        );
        assert_eq!(outcomes, vec![StageOutcome::OverloadRejected]);
    }

    #[tokio::test(start_paused = true)]
    async fn test_stage_timeout_goes_to_on_error() {
        use crate::test_helpers::clean_request;

        for (mode, outcome) in [
            (FailMode::Closed, StageOutcome::ErrorBlocked),
            (FailMode::Open, StageOutcome::ErrorAllowed),
        ] {
            let pipeline = PipelineBuilder::default()
                .stage_with_fail_mode(SlowStage(Duration::from_secs(5)), mode)
                .stage_timeout(Some(Duration::from_millis(100)))
                .build();
            let mut outcomes = Vec::new();
            let (decision, _) = pipeline
                .run_with_events(clean_request(), |e| outcomes.push(e.outcome))
                .await
                .unwrap();
            assert_eq!(outcomes, vec![outcome]);
            assert_eq!(decision.should_forward(), mode == FailMode::Open);
        }

        // A stage that answers in time is unaffected.
        let pipeline = PipelineBuilder::default()
            .stage_with_fail_mode(SlowStage(Duration::from_millis(10)), FailMode::Closed)
            .stage_timeout(Some(Duration::from_millis(100)))
            .build();
        let (decision, _) = pipeline.run(clean_request()).await.unwrap();
        assert_eq!(decision, Decision::Allow);
    }

    #[tokio::test]
    async fn test_input_too_long_uses_on_oversize_not_fail_mode() {
        use crate::test_helpers::{clean_request, TooLongStage};

        // Block wins even on a fail-open stage.
        let pipeline = PipelineBuilder::default()
            .stage_with_fail_mode(TooLongStage(OversizeAction::Block), FailMode::Open)
            .build();
        let mut outcomes = Vec::new();
        let (decision, _) = pipeline
            .run_with_events(clean_request(), |e| outcomes.push(e.outcome))
            .await
            .unwrap();
        match decision {
            Decision::Block { code, .. } => assert_eq!(code.as_str(), OVERSIZE_BLOCK_CODE),
            other => panic!("expected Block, got {other:?}"),
        }
        assert_eq!(
            outcomes,
            vec![StageOutcome::OversizeBlocked(OversizeReason::OverLimit)]
        );

        // Allow wins even on a fail-closed stage.
        let pipeline = PipelineBuilder::default()
            .stage_with_fail_mode(TooLongStage(OversizeAction::Allow), FailMode::Closed)
            .build();
        let mut outcomes = Vec::new();
        let (decision, _) = pipeline
            .run_with_events(clean_request(), |e| outcomes.push(e.outcome))
            .await
            .unwrap();
        assert_eq!(decision, Decision::Allow);
        assert_eq!(
            outcomes,
            vec![StageOutcome::OversizeAllowed(OversizeReason::OverLimit)]
        );
    }

    #[tokio::test]
    async fn test_fail_mode_is_per_stage() {
        use crate::test_helpers::ErrorStage;

        // A fail-open erroring stage followed by a fail-closed healthy one:
        // only the stage that errors has its fail mode applied.
        let pipeline = PipelineBuilder::default()
            .stage_with_fail_mode(ErrorStage, FailMode::Open)
            .stage_with_fail_mode(PassthroughStage, FailMode::Closed)
            .build();

        let (decision, _) = pipeline.run(clean_request()).await.unwrap();
        assert_eq!(decision, Decision::Allow);
    }

    #[tokio::test]
    async fn test_pipeline_new_uses_fail_open() {
        use crate::test_helpers::ErrorStage;

        let pipeline = Pipeline::new(vec![Arc::new(ErrorStage)]);
        let (decision, _) = pipeline.run(clean_request()).await.unwrap();
        assert_eq!(decision, Decision::Allow);
    }

    #[tokio::test]
    async fn test_run_with_observer_stops_after_block() {
        let pipeline = PipelineBuilder::default()
            .stage(BlockingStage)
            .stage(PassthroughStage)
            .build();

        let mut observed = Vec::new();
        let (decision, _) = pipeline
            .run_with_observer(clean_request(), |stage, elapsed| {
                observed.push((stage.to_string(), elapsed));
            })
            .await
            .unwrap();

        assert!(matches!(decision, Decision::Block { .. }));
        // Only the blocking stage should have been observed.
        assert_eq!(observed.len(), 1);
        assert_eq!(observed[0].0, "blocking");
    }
}
