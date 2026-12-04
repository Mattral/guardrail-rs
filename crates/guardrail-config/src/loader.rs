//! Configuration loading, hot-reload, and pipeline construction.

// `ConfigLoadError::Parse` carries a `toml::de::Error` by value, which newer
// clippy considers too large for an `Err` variant. These functions run at
// startup and on reload, never per request, so the size doesn't matter, and
// boxing the source would change the public error type.
#![allow(clippy::result_large_err)]

use std::path::{Path, PathBuf};
use std::sync::Arc;

use arc_swap::ArcSwap;
use guardrail_classifiers::{PiiAction, PiiEntityType, PiiRedactor, RegexInjectionScanner};
use guardrail_core::{
    pipeline::{Pipeline, PipelineBuilder},
    policy::{PolicyAction, PolicyCondition, PolicyEngine, PolicyRule},
};

use crate::schema::{Config, PiiEntityList};

/// Errors that can occur while loading or validating configuration.
#[derive(Debug, thiserror::Error)]
pub enum ConfigLoadError {
    /// The config file could not be read from disk.
    #[error("failed to read config file '{path}': {source}")]
    Io {
        /// Path that failed to read.
        path: PathBuf,
        /// Underlying I/O error.
        #[source]
        source: std::io::Error,
    },

    /// The config file contents could not be parsed as TOML.
    #[error("failed to parse config file '{path}': {source}")]
    Parse {
        /// Path that failed to parse.
        path: PathBuf,
        /// Underlying TOML error.
        #[source]
        source: toml::de::Error,
    },

    /// The config was syntactically valid TOML but failed semantic validation.
    #[error("configuration validation failed:\n{}", .0.join("\n"))]
    Validation(Vec<String>),

    /// A stage's regex pattern failed to compile.
    #[error("failed to build stage '{stage}': {source}")]
    StageBuild {
        /// The stage that failed to build.
        stage: String,
        /// Underlying error.
        #[source]
        source: guardrail_core::error::GuardrailError,
    },
}

/// Load a [`Config`] from a TOML file, then apply environment-variable
/// overrides, and finally validate.
///
/// ## Environment variable overlay
///
/// The following variables, if set, override the corresponding TOML fields:
///
/// | Variable | Overrides |
/// |----------|-----------|
/// | `GUARDRAIL_CONFIG` | *(path; handled by the caller — not a config field)* |
/// | `GUARDRAIL_UPSTREAM` | `upstream.url` |
/// | `GUARDRAIL_PORT` | `server.listen_addr()` port component |
/// | `GUARDRAIL_LOG_LEVEL` | `observability.log_level` |
/// | `GUARDRAIL_OTLP_ENDPOINT` | `observability.otlp_endpoint` |
///
/// # Errors
///
/// Returns [`ConfigLoadError::Io`] if the file cannot be read,
/// [`ConfigLoadError::Parse`] if it isn't valid TOML, or
/// [`ConfigLoadError::Validation`] if validation fails after env overrides.
///
/// # Examples
///
/// ```rust,no_run
/// use guardrail_config::loader::load_config;
///
/// // GUARDRAIL_UPSTREAM=https://api.anthropic.com overrides upstream_url at runtime.
/// let config = load_config("guardrail.toml").unwrap();
/// ```
pub fn load_config(path: impl AsRef<Path>) -> Result<Config, ConfigLoadError> {
    let path = path.as_ref();
    let contents = std::fs::read_to_string(path).map_err(|source| ConfigLoadError::Io {
        path: path.to_path_buf(),
        source,
    })?;

    let mut config: Config =
        toml::from_str(&contents).map_err(|source| ConfigLoadError::Parse {
            path: path.to_path_buf(),
            source,
        })?;

    // Apply environment-variable overrides (later layers win over TOML).
    apply_env_overrides(&mut config, |name| std::env::var(name).ok());

    let errors = crate::validate::validate_config(&config);
    if !errors.is_empty() {
        return Err(ConfigLoadError::Validation(errors));
    }

    // Custom injection rules are checked here too, not only when the
    // pipeline is built, so that `guardrail validate` reports them.
    if config.stages.regex_injection.enabled
        && config
            .pipeline
            .request_stages
            .iter()
            .any(|s| s == "regex_injection")
    {
        build_regex_injection(&config, true)?;
    }

    Ok(config)
}

/// Advisories about a configuration that loads but may not do what its
/// author expects. `guardrail validate` prints them and `guardrail run` logs
/// them at startup; none of them stops the proxy.
///
/// - `pipeline.on_error` left unset. The default is `"allow"`, so a stage
///   that errors is skipped and the request proceeds unchecked by it.
///   Setting the key, to either value, records that choice and silences the
///   warning.
/// - `upstream.url` left unset (and no `GUARDRAIL_UPSTREAM`): requests go to
///   the default, `https://api.openai.com`.
/// - `upstream.connect_timeout`, the old name of `connect_timeout_secs`.
///
/// # Errors
///
/// [`ConfigLoadError::Io`] or [`ConfigLoadError::Parse`] if the file can't be
/// read or isn't TOML.
pub fn config_warnings(path: impl AsRef<Path>) -> Result<Vec<String>, ConfigLoadError> {
    let path = path.as_ref();
    let contents = std::fs::read_to_string(path).map_err(|source| ConfigLoadError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    let table: toml::Table =
        toml::from_str(&contents).map_err(|source| ConfigLoadError::Parse {
            path: path.to_path_buf(),
            source,
        })?;
    let upstream_from_env = std::env::var_os("GUARDRAIL_UPSTREAM").is_some();
    Ok(warnings_for(&table, upstream_from_env))
}

fn warnings_for(table: &toml::Table, upstream_from_env: bool) -> Vec<String> {
    let mut warnings = Vec::new();
    let section_has = |section: &str, key: &str| {
        table
            .get(section)
            .and_then(toml::Value::as_table)
            .is_some_and(|t| t.contains_key(key))
    };
    if !section_has("pipeline", "on_error") {
        warnings.push(
            "pipeline.on_error is not set, so it defaults to \"allow\" (fail-open): a stage \
             that errors is skipped and the request proceeds unchecked by it. Set \
             pipeline.on_error = \"block\" to fail closed, or = \"allow\" to keep this \
             behaviour and silence this warning."
                .to_string(),
        );
    }
    if !section_has("upstream", "url") && !upstream_from_env {
        warnings.push(
            "upstream.url is not set, so requests go to the default, https://api.openai.com. \
             Set upstream.url (or GUARDRAIL_UPSTREAM) to choose the provider."
                .to_string(),
        );
    }
    // Conditions combine with AND since 0.8. Remove this warning in a later
    // release, once configurations written for 0.7 have been checked.
    let rules = table
        .get("policy")
        .and_then(|p| p.get("rules"))
        .and_then(toml::Value::as_array);
    for (i, rule) in rules.into_iter().flatten().enumerate() {
        let Some(when) = rule.get("when").and_then(toml::Value::as_table) else {
            continue;
        };
        let set = when
            .iter()
            .filter(|(key, value)| {
                key.as_str() != "always"
                    && match value {
                        toml::Value::Boolean(b) => *b,
                        toml::Value::Integer(n) => *n != 0,
                        toml::Value::Array(a) => !a.is_empty(),
                        _ => true,
                    }
            })
            .count();
        if set > 1 {
            let name = rule.get("name").and_then(toml::Value::as_str).unwrap_or("");
            warnings.push(format!(
                "policy.rules[{i}] ('{name}') sets {set} conditions; they must all match. \
                 Up to 0.7 only one of them was used, so check the rule still means what \
                 you want (`guardrail validate` prints it)."
            ));
        }
    }
    if section_has("upstream", "connect_timeout") {
        warnings.push(
            "upstream.connect_timeout is the old name of upstream.connect_timeout_secs; \
             rename it."
                .to_string(),
        );
    }
    warnings
}

/// Build the `regex_injection` scanner: the bundled rules or `rules_file`,
/// plus `extra_rules`.
///
/// # Errors
///
/// [`ConfigLoadError::Io`] if `rules_file` can't be read,
/// [`ConfigLoadError::StageBuild`] if a rule doesn't compile, and
/// [`ConfigLoadError::Validation`] for rules the regex crate can't search
/// with its DFA (see [`slow_rule_errors`]).
fn build_regex_injection(
    config: &Config,
    block_on_match: bool,
) -> Result<RegexInjectionScanner, ConfigLoadError> {
    let settings = &config.stages.regex_injection;
    let mut source = if settings.rules_file.trim().is_empty() {
        // The single bundled rule set lives in guardrail-classifiers.
        RegexInjectionScanner::bundled_rule_source().to_string()
    } else {
        std::fs::read_to_string(&settings.rules_file).map_err(|source| ConfigLoadError::Io {
            path: PathBuf::from(&settings.rules_file),
            source,
        })?
    };
    for rule in &settings.extra_rules {
        source.push('\n');
        source.push_str(rule);
    }
    let scanner =
        RegexInjectionScanner::from_rule_str(&source, block_on_match).map_err(|source| {
            ConfigLoadError::StageBuild {
                stage: "regex_injection".into(),
                source,
            }
        })?;
    let errors = slow_rule_errors(scanner.rules());
    if !errors.is_empty() {
        return Err(ConfigLoadError::Validation(errors));
    }
    Ok(scanner)
}

/// One error for each rule the regex crate can't search with its lazy DFA.
/// Such a rule (in practice, one with a Unicode word boundary `\b`) makes
/// the whole rule set scan any text that contains a non-ASCII character
/// about 100 times slower, about 0.2 s per MiB.
fn slow_rule_errors(rules: &[String]) -> Vec<String> {
    rules
        .iter()
        .filter_map(|rule| {
            let err = regex_automata::hybrid::regex::Regex::new(rule).err()?;
            let slow = "which makes the regex crate scan any text with a non-ASCII \
                        character in it about 100 times slower";
            Some(if rule.contains(r"\b") || rule.contains(r"\B") {
                format!(
                    "stages.regex_injection: rule '{rule}' has a Unicode word boundary, \
                     {slow}; write \\b as (?-u:\\b) (and \\B as (?-u:\\B))"
                )
            } else {
                format!(
                    "stages.regex_injection: rule '{rule}' can't be searched with the \
                     regex crate's DFA ({err}), {slow}; rewrite it without that feature"
                )
            })
        })
        .collect()
}

/// Apply environment-variable overrides to a partially-constructed [`Config`].
///
/// Recognized variables: `GUARDRAIL_UPSTREAM`, `GUARDRAIL_PORT`,
/// `GUARDRAIL_LOG_LEVEL`, `GUARDRAIL_OTLP_ENDPOINT`.
///
/// Unknown or malformed values are silently ignored; validation runs
/// afterwards and will catch issues. `lookup` reads a variable (the process
/// environment in production; a map in tests, so they never touch the
/// real environment).
fn apply_env_overrides(config: &mut Config, lookup: impl Fn(&str) -> Option<String>) {
    if let Some(upstream) = lookup("GUARDRAIL_UPSTREAM") {
        if !upstream.trim().is_empty() {
            tracing::debug!(env = "GUARDRAIL_UPSTREAM", value = %upstream, "applying env override");
            config.upstream.url = upstream;
        }
    }

    if let Some(port_str) = lookup("GUARDRAIL_PORT") {
        if let Ok(port) = port_str.trim().parse::<u16>() {
            tracing::debug!(env = "GUARDRAIL_PORT", port, "applying env override");
            config.server.port = port;
        }
    }

    if let Some(level) = lookup("GUARDRAIL_LOG_LEVEL") {
        if !level.trim().is_empty() {
            tracing::debug!(
                env = "GUARDRAIL_LOG_LEVEL",
                value = %level,
                "applying env override"
            );
            config.observability.log_level = level;
        }
    }

    if let Some(endpoint) = lookup("GUARDRAIL_OTLP_ENDPOINT") {
        if !endpoint.trim().is_empty() {
            tracing::debug!(
                env = "GUARDRAIL_OTLP_ENDPOINT",
                value = %endpoint,
                "applying env override"
            );
            config.observability.otlp_endpoint = endpoint;
        }
    }
}

#[cfg(feature = "onnx")]
fn onnx_runtime_options(config: &Config) -> guardrail_classifiers::onnx::OnnxRuntimeOptions {
    // The ONNX stages that will run: enabled, and listed in request_stages.
    let listed = |id: &str| config.pipeline.request_stages.iter().any(|s| s == id);
    let stages = [
        ("onnx_injection", config.stages.onnx_injection.enabled),
        ("toxicity", config.stages.toxicity.enabled),
    ]
    .into_iter()
    .filter(|&(id, enabled)| enabled && listed(id))
    .count();
    guardrail_classifiers::onnx::OnnxRuntimeOptions {
        sessions: config.onnx.sessions,
        intra_threads: config.onnx.intra_threads,
        stages,
    }
    .normalized()
}

/// A stage timeout is an error, resolved by `on_error`. On a fail-open ONNX
/// stage, anything slow enough to time out (long input, a loaded machine)
/// skips the check, so say so at load.
fn warn_if_timeout_fails_open(config: &Config) {
    use crate::schema::OnErrorBehavior;
    for (stage, enabled, on_error) in [
        (
            "onnx_injection",
            config.stages.onnx_injection.enabled,
            config.stages.onnx_injection.on_error,
        ),
        (
            "toxicity",
            config.stages.toxicity.enabled,
            config.stages.toxicity.on_error,
        ),
    ] {
        let mode = OnErrorBehavior::resolve(on_error, config.pipeline.on_error);
        if enabled && mode == OnErrorBehavior::Allow {
            tracing::warn!(
                stage,
                stage_timeout_ms = config.pipeline.stage_timeout_ms,
                "pipeline.stage_timeout_ms is set and this stage fails open: requests that take \
                 longer than the timeout skip it. Set on_error = \"block\" on the stage to \
                 block them instead."
            );
        }
    }
}

/// Log an ONNX stage's effective queue limit (`max_queued_requests`) and
/// what a full queue does, at startup and on every reload.
#[cfg(feature = "onnx")]
fn log_queue_limit(stage: &str, max_queued: usize, mode: guardrail_core::pipeline::FailMode) {
    use guardrail_core::pipeline::FailMode;
    if max_queued == 0 {
        tracing::info!(
            stage,
            max_queued_requests = 0,
            "no limit on requests waiting for this stage"
        );
        return;
    }
    let when_full = match mode {
        FailMode::Open => "skip the stage (on_error = allow)",
        FailMode::Closed => "503 overloaded (on_error = block)",
    };
    tracing::info!(
        stage,
        max_queued_requests = max_queued,
        when_full,
        "requests waiting for this stage are limited"
    );
}

/// Build a [`Pipeline`] from a validated [`Config`].
///
/// Stages are added in the order specified by `config.pipeline.request_stages`.
/// Unknown stage IDs are skipped (validation catches them beforehand).
///
/// # Errors
///
/// Returns [`ConfigLoadError::StageBuild`] if a stage's patterns fail to compile.
pub fn build_pipeline(config: &Config) -> Result<Pipeline, ConfigLoadError> {
    build_pipeline_reusing(config, &LoadedModels::default()).map(|(pipeline, _)| pipeline)
}

/// The ONNX models a pipeline was built with, kept by [`ConfigHandle`] so a
/// reload can reuse them. Each stage's model is loaded once per set of
/// paths and runtime options: a reload that changes only thresholds,
/// limits or actions keeps the loaded sessions, and doesn't hold two copies
/// of the model while the old pipeline drains.
#[derive(Default)]
struct LoadedModels {
    #[cfg(feature = "onnx")]
    onnx_injection: Option<(OnnxModelKey, guardrail_classifiers::OnnxInjectionClassifier)>,
    #[cfg(feature = "onnx")]
    toxicity: Option<(OnnxModelKey, guardrail_classifiers::ToxicityClassifier)>,
}

/// What a loaded ONNX model depends on: change any of it and the model is
/// loaded again.
#[cfg(feature = "onnx")]
#[derive(Debug, Clone, PartialEq)]
struct OnnxModelKey {
    model_path: String,
    tokenizer_path: String,
    options: guardrail_classifiers::onnx::OnnxRuntimeOptions,
}

/// Like [`build_pipeline`], reusing the ONNX models in `previous` whose
/// [`OnnxModelKey`] hasn't changed. Returns the models the new pipeline
/// uses, for the next reload.
fn build_pipeline_reusing(
    config: &Config,
    previous: &LoadedModels,
) -> Result<(Pipeline, LoadedModels), ConfigLoadError> {
    #[cfg(not(feature = "onnx"))]
    let _ = previous;
    #[allow(unused_mut)]
    let mut models = LoadedModels::default();
    let mut builder = PipelineBuilder::default();
    // Stages without their own `on_error` use the pipeline-wide setting.
    let default_mode = config.pipeline.on_error.fail_mode();

    for stage_id in &config.pipeline.request_stages {
        match stage_id.as_str() {
            "regex_injection" if config.stages.regex_injection.enabled => {
                let action = config.stages.regex_injection.action;
                warn_if_redact_on_detection_stage("regex_injection", action);
                let log_only = action == crate::schema::StageAction::LogOnly;

                let scanner = build_regex_injection(config, !log_only)?;
                builder = builder.stage_with_fail_mode(scanner, default_mode);
            }

            #[cfg(feature = "onnx")]
            "onnx_injection" if config.stages.onnx_injection.enabled => {
                let settings = &config.stages.onnx_injection;
                let key = OnnxModelKey {
                    model_path: settings.model_path.clone(),
                    tokenizer_path: settings.tokenizer_path.clone(),
                    options: onnx_runtime_options(config),
                };
                let loaded = match &previous.onnx_injection {
                    Some((old, classifier)) if *old == key => {
                        tracing::info!(stage = "onnx_injection", "reusing the loaded model");
                        classifier.clone()
                    }
                    _ => guardrail_classifiers::OnnxInjectionClassifier::load_with_options(
                        &key.model_path,
                        &key.tokenizer_path,
                        settings.threshold,
                        key.options,
                    )
                    .map_err(|source| ConfigLoadError::StageBuild {
                        stage: "onnx_injection".into(),
                        source,
                    })?,
                };
                models.onnx_injection = Some((key, loaded.clone()));
                let classifier = loaded.with_threshold(settings.threshold);
                let action = config.stages.onnx_injection.action;
                warn_if_redact_on_detection_stage("onnx_injection", action);
                let classifier = classifier
                    .with_log_only(action == crate::schema::StageAction::LogOnly)
                    .with_max_windows(config.stages.onnx_injection.max_windows)
                    .with_on_oversize(config.stages.onnx_injection.on_oversize.action())
                    .with_max_queued(config.stages.onnx_injection.max_queued_requests);
                let mode = crate::schema::OnErrorBehavior::resolve(
                    config.stages.onnx_injection.on_error,
                    config.pipeline.on_error,
                )
                .fail_mode();
                log_queue_limit("onnx_injection", classifier.max_queued(), mode);
                builder = builder.stage_with_fail_mode(classifier, mode);
            }

            "pii_redactor" => {
                if let Some(redactor) = build_pii_redactor(config)? {
                    builder = builder.stage_with_fail_mode(redactor, default_mode);
                }
            }

            #[cfg(feature = "onnx")]
            "toxicity" if config.stages.toxicity.enabled => {
                let settings = &config.stages.toxicity;
                let key = OnnxModelKey {
                    model_path: settings.model_path.clone(),
                    tokenizer_path: settings.tokenizer_path.clone(),
                    options: onnx_runtime_options(config),
                };
                let loaded = match &previous.toxicity {
                    Some((old, classifier)) if *old == key => {
                        tracing::info!(stage = "toxicity", "reusing the loaded model");
                        classifier.clone()
                    }
                    _ => guardrail_classifiers::ToxicityClassifier::load_with_options(
                        &key.model_path,
                        &key.tokenizer_path,
                        settings.threshold,
                        key.options,
                    )
                    .map_err(|source| ConfigLoadError::StageBuild {
                        stage: "toxicity".into(),
                        source,
                    })?,
                };
                models.toxicity = Some((key, loaded.clone()));
                let classifier = loaded.with_threshold(settings.threshold);
                let action = config.stages.toxicity.action;
                warn_if_redact_on_detection_stage("toxicity", action);
                let classifier = classifier
                    .with_log_only(action == crate::schema::StageAction::LogOnly)
                    .with_max_windows(config.stages.toxicity.max_windows)
                    .with_on_oversize(config.stages.toxicity.on_oversize.action())
                    .with_max_queued(config.stages.toxicity.max_queued_requests)
                    .with_scan_roles(
                        config
                            .stages
                            .toxicity
                            .scan_roles
                            .iter()
                            .filter_map(|r| crate::schema::parse_role(r))
                            .collect(),
                    );
                let mode = crate::schema::OnErrorBehavior::resolve(
                    config.stages.toxicity.on_error,
                    config.pipeline.on_error,
                )
                .fail_mode();
                log_queue_limit("toxicity", classifier.max_queued(), mode);
                builder = builder.stage_with_fail_mode(classifier, mode);
            }

            "policy" if !config.policy.rules.is_empty() => {
                let rules = convert_policy_rules(&config.policy.rules);
                builder = builder.stage_with_fail_mode(PolicyEngine::new(rules), default_mode);
            }

            _ => {} // disabled or unknown stage — skip
        }
    }

    let timeout_ms = config.pipeline.stage_timeout_ms;
    if timeout_ms > 0 {
        warn_if_timeout_fails_open(config);
    }
    let pipeline = builder
        .stage_timeout((timeout_ms > 0).then(|| std::time::Duration::from_millis(timeout_ms)))
        .build();
    Ok((pipeline, models))
}

/// `action = "redact"` has no meaning for a stage that detects rather than
/// rewrites. It's accepted for backward compatibility and behaves like
/// `"block"`; say so at load time instead of silently.
fn warn_if_redact_on_detection_stage(stage: &str, action: crate::schema::StageAction) {
    if action == crate::schema::StageAction::Redact {
        tracing::warn!(
            stage,
            "action = \"redact\" is not supported by this stage and behaves like \"block\""
        );
    }
}

/// Convert schema `PolicyRuleConfig` entries (using `when`/`then` shape) to
/// the core `PolicyRule` type.
fn convert_policy_rules(rules: &[crate::schema::PolicyRuleConfig]) -> Vec<PolicyRule> {
    rules
        .iter()
        .map(|r| {
            let w = &r.when;
            let mut conditions = Vec::new();
            if !w.content_contains.is_empty() {
                conditions.push(PolicyCondition::ContentContains(
                    w.content_contains
                        .iter()
                        .map(|k| k.to_lowercase())
                        .collect(),
                ));
            }
            if w.system_prompt_absent {
                conditions.push(PolicyCondition::SystemPromptAbsent);
            }
            if w.token_count_exceeds > 0 {
                conditions.push(PolicyCondition::TokenCountExceeds(w.token_count_exceeds));
            }
            // `validate` refuses `always` together with another condition and a
            // rule with no condition, so `always` is the only case left here.
            let condition = match conditions.len() {
                0 => PolicyCondition::Always,
                1 => conditions.remove(0),
                _ => PolicyCondition::All(conditions),
            };

            let action = match r.then.action {
                crate::schema::PolicyAction::Allow => PolicyAction::Allow,
                crate::schema::PolicyAction::Redact => PolicyAction::Redact,
                crate::schema::PolicyAction::Block => PolicyAction::Block,
                crate::schema::PolicyAction::LogOnly => PolicyAction::LogOnly,
            };

            PolicyRule {
                name: r.name.clone(),
                enabled: r.enabled,
                condition,
                action,
                message: r.then.message.clone(),
            }
        })
        .collect()
}

/// Construct the [`PiiRedactor`] used by the **request**-side
/// `pii_redactor` stage, if enabled.
///
/// Returns `Ok(None)` if `config.stages.pii_redactor.enabled` is `false`.
///
/// # Errors
///
/// Returns [`ConfigLoadError::StageBuild`] if the entity list is invalid or
/// the underlying regex patterns fail to compile.
fn build_pii_redactor(config: &Config) -> Result<Option<PiiRedactor>, ConfigLoadError> {
    if !config.stages.pii_redactor.enabled {
        return Ok(None);
    }

    let entities =
        PiiEntityList::from_strings(&config.stages.pii_redactor.entities).map_err(|e| {
            ConfigLoadError::StageBuild {
                stage: "pii_redactor".into(),
                source: guardrail_core::error::GuardrailError::Config(e),
            }
        })?;

    let pii = &config.stages.pii_redactor;
    let r = &pii.replacements;
    let redactor = PiiRedactor::new(entities.0, pii.validate_luhn)
        .map_err(|source| ConfigLoadError::StageBuild {
            stage: "pii_redactor".into(),
            source,
        })?
        .with_replacement(PiiEntityType::Email, &r.email)
        .with_replacement(PiiEntityType::Phone, &r.phone)
        .with_replacement(PiiEntityType::CreditCard, &r.credit_card)
        .with_replacement(PiiEntityType::Ssn, &r.ssn)
        .with_replacement(PiiEntityType::IpAddress, &r.ip_address)
        .with_replacement(PiiEntityType::ApiKey, &r.api_key)
        .with_replacement(PiiEntityType::AwsKey, &r.aws_key)
        .with_action(match pii.action {
            crate::schema::StageAction::Redact => PiiAction::Redact,
            crate::schema::StageAction::Block => PiiAction::Block,
            crate::schema::StageAction::LogOnly => PiiAction::LogOnly,
        });

    Ok(Some(redactor))
}

/// Construct the [`PiiRedactor`] used for **response**-side redaction, if
/// both `stages.pii_redactor.enabled` and `stages.pii_redactor.redact_responses`
/// are `true`.
///
/// This intentionally shares the same entity list, Luhn-validation setting,
/// and replacement tokens as the request-side redactor — there is no
/// separate configuration surface for response redaction beyond the
/// `redact_responses` toggle, so that enabling output redaction can never
/// silently use different (e.g. weaker) rules than the input side.
///
/// # Errors
///
/// Returns [`ConfigLoadError::StageBuild`] under the same conditions as
/// `build_pii_redactor`.
///
/// # Examples
///
/// ```rust
/// use guardrail_config::loader::build_response_redactor;
/// use guardrail_config::Config;
///
/// let toml_str = r#"
/// [server]
/// host = "0.0.0.0"
/// port = 8080
///
/// [upstream]
/// url = "https://api.openai.com"
///
/// [stages.pii_redactor]
/// enabled = true
/// redact_responses = true
/// "#;
///
/// let config: Config = toml::from_str(toml_str).unwrap();
/// let redactor = build_response_redactor(&config).unwrap();
/// assert!(redactor.is_some());
/// ```
pub fn build_response_redactor(config: &Config) -> Result<Option<PiiRedactor>, ConfigLoadError> {
    // `output_pii_redactor` is the only response stage. Leaving it out of
    // `pipeline.response_stages` turns response redaction off, the same way
    // removing a request stage ID disables that stage.
    let listed = config
        .pipeline
        .response_stages
        .iter()
        .any(|s| s == "output_pii_redactor");
    if !config.stages.pii_redactor.redact_responses || !listed {
        return Ok(None);
    }
    build_pii_redactor(config)
}

/// Settings read only at startup whose value differs between `old` and
/// `new`: a reload keeps the old value in effect.
fn startup_only_changes(old: &Config, new: &Config) -> Vec<&'static str> {
    let (oo, no) = (&old.observability, &new.observability);
    let (oa, na) = (&oo.audit_log, &no.audit_log);
    [
        ("server.host", old.server.host != new.server.host),
        ("server.port", old.server.port != new.server.port),
        ("server.workers", old.server.workers != new.server.workers),
        (
            "server.max_concurrent_requests",
            old.server.max_concurrent_requests != new.server.max_concurrent_requests,
        ),
        (
            "upstream.connect_timeout_secs",
            old.upstream.connect_timeout_secs != new.upstream.connect_timeout_secs,
        ),
        ("observability.log_level", oo.log_level != no.log_level),
        ("observability.log_format", oo.log_format != no.log_format),
        (
            "observability.metrics_port",
            oo.metrics_port != no.metrics_port,
        ),
        (
            "observability.otlp_endpoint",
            oo.otlp_endpoint != no.otlp_endpoint,
        ),
        ("observability.audit_log.enabled", oa.enabled != na.enabled),
        ("observability.audit_log.path", oa.path != na.path),
        (
            "observability.audit_log.max_size_mb",
            oa.max_size_mb != na.max_size_mb,
        ),
    ]
    .into_iter()
    .filter_map(|(key, changed)| changed.then_some(key))
    .collect()
}

/// A hot-reloadable handle to the current [`Config`] and [`Pipeline`].
///
/// Wraps both in [`ArcSwap`] so that [`ConfigHandle::pipeline`] can be called
/// from the hot path without locking, while [`ConfigHandle::reload`] can be
/// called concurrently (e.g., from a SIGHUP handler) to atomically swap in a
/// newly-built pipeline.
///
/// # Examples
///
/// ```rust,no_run
/// use guardrail_config::ConfigHandle;
///
/// let handle = ConfigHandle::load("guardrail.toml").unwrap();
///
/// // On the hot path:
/// let pipeline = handle.pipeline();
///
/// // On SIGHUP:
/// handle.reload().unwrap();
/// ```
pub struct ConfigHandle {
    path: PathBuf,
    config: ArcSwap<Config>,
    pipeline: ArcSwap<Pipeline>,
    /// `Some(redactor)` if response-side PII redaction is enabled; `None` otherwise.
    /// Wrapped in an extra `Option` layer so `ArcSwap` always holds a value
    /// (an empty `Arc<None>` when response redaction is disabled).
    response_redactor: ArcSwap<Option<PiiRedactor>>,
    /// The ONNX models the current pipeline uses; the lock also keeps two
    /// reloads from running at once.
    models: std::sync::Mutex<LoadedModels>,
}

impl ConfigHandle {
    /// Load configuration and build the initial pipeline.
    ///
    /// # Errors
    ///
    /// See [`load_config`] and [`build_pipeline`].
    pub fn load(path: impl AsRef<Path>) -> Result<Self, ConfigLoadError> {
        let path = path.as_ref().to_path_buf();
        let config = load_config(&path)?;
        let (pipeline, models) = build_pipeline_reusing(&config, &LoadedModels::default())?;
        let response_redactor = build_response_redactor(&config)?;

        Ok(Self {
            path,
            config: ArcSwap::from_pointee(config),
            pipeline: ArcSwap::from_pointee(pipeline),
            response_redactor: ArcSwap::from_pointee(response_redactor),
            models: std::sync::Mutex::new(models),
        })
    }

    /// Re-read the config file from disk, rebuild the pipeline, and atomically
    /// swap it in.
    ///
    /// In-flight requests continue using the pipeline snapshot they already
    /// acquired via [`ConfigHandle::pipeline`]; only new requests see the
    /// updated configuration.
    ///
    /// # Errors
    ///
    /// If reloading fails for any reason, the **existing** configuration and
    /// pipeline remain active and an error is returned describing the failure.
    pub fn reload(&self) -> Result<(), ConfigLoadError> {
        let mut models = self.models.lock().unwrap_or_else(|p| p.into_inner());
        let new_config = load_config(&self.path)?;
        let (new_pipeline, new_models) = build_pipeline_reusing(&new_config, &models)?;
        let new_response_redactor = build_response_redactor(&new_config)?;

        let needs_restart = startup_only_changes(&self.config.load(), &new_config);
        if !needs_restart.is_empty() {
            tracing::warn!(
                keys = %needs_restart.join(", "),
                "these settings changed but only take effect at startup; restart to apply them"
            );
        }

        self.config.store(Arc::new(new_config));
        self.pipeline.store(Arc::new(new_pipeline));
        self.response_redactor
            .store(Arc::new(new_response_redactor));
        *models = new_models;

        tracing::info!(path = %self.path.display(), "configuration reloaded");
        Ok(())
    }

    /// Get a snapshot of the current pipeline.
    ///
    /// The returned `Arc` is a point-in-time snapshot; subsequent calls to
    /// [`ConfigHandle::reload`] will not affect a snapshot already held by
    /// an in-flight request.
    pub fn pipeline(&self) -> Arc<Pipeline> {
        self.pipeline.load_full()
    }

    /// Get a snapshot of the current configuration.
    pub fn config(&self) -> Arc<Config> {
        self.config.load_full()
    }

    /// Get a snapshot of the response-side PII redactor configuration.
    ///
    /// Returns an `Arc<Option<PiiRedactor>>`: `Arc::new(None)` if response
    /// redaction is disabled (`stages.pii_redactor.enabled = false` or
    /// `stages.pii_redactor.redact_responses = false`), or
    /// `Arc::new(Some(redactor))` otherwise. Callers typically do:
    ///
    /// ```rust,no_run
    /// # use guardrail_config::ConfigHandle;
    /// # let handle = ConfigHandle::load("guardrail.toml").unwrap();
    /// let redactor_snapshot = handle.response_redactor();
    /// if let Some(redactor) = (*redactor_snapshot).as_ref() {
    ///     // redact response body using `redactor`
    ///     let _ = redactor;
    /// }
    /// ```
    pub fn response_redactor(&self) -> Arc<Option<PiiRedactor>> {
        self.response_redactor.load_full()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::validate_config;
    use std::io::Write;

    /// The automatic pool size is shared by the ONNX stages that will
    /// actually run: enabled, and listed in `request_stages`.
    #[cfg(feature = "onnx")]
    #[test]
    fn test_onnx_pools_are_sized_for_the_enabled_onnx_stages() {
        let stages = |listed: &str, injection: bool, toxicity: bool| {
            let config: Config = toml::from_str(&format!(
                "[server]\nhost = \"127.0.0.1\"\nport = 8080\n\n\
                 [upstream]\nurl = \"https://api.openai.com\"\n\n\
                 [pipeline]\nrequest_stages = {listed}\n\n\
                 [stages.onnx_injection]\nenabled = {injection}\n\n\
                 [stages.toxicity]\nenabled = {toxicity}\n"
            ))
            .unwrap();
            onnx_runtime_options(&config).stages
        };
        let both = r#"["onnx_injection", "toxicity"]"#;
        assert_eq!(stages(both, true, true), 2);
        assert_eq!(stages(both, true, false), 1);
        assert_eq!(stages(both, false, true), 1);
        assert_eq!(stages(r#"["toxicity"]"#, true, true), 1);
        assert_eq!(stages(r#"["regex_injection"]"#, true, true), 1);
    }

    fn write_temp_config(contents: &str) -> tempfile::NamedTempFile {
        let mut f = tempfile::NamedTempFile::new().unwrap();
        f.write_all(contents.as_bytes()).unwrap();
        f.flush().unwrap();
        f
    }

    const MINIMAL: &str = r#"
[server]
host = "0.0.0.0"
port = 8080

[upstream]
url = "https://api.openai.com"
"#;

    #[test]
    fn test_load_minimal_config() {
        let f = write_temp_config(MINIMAL);
        let config = load_config(f.path()).unwrap();
        assert_eq!(config.upstream.url, "https://api.openai.com");
        assert_eq!(config.server.port, 8080);
    }

    #[test]
    fn test_warns_when_on_error_is_implicit() {
        let warnings = |text: &str| config_warnings(write_temp_config(text).path()).unwrap();
        let implicit = warnings(MINIMAL);
        assert_eq!(implicit.len(), 1, "{implicit:?}");
        assert!(implicit[0].contains("pipeline.on_error"), "{implicit:?}");
        for value in ["allow", "block"] {
            let explicit = format!("{MINIMAL}\n[pipeline]\non_error = \"{value}\"\n");
            assert!(warnings(&explicit).is_empty(), "on_error = {value}");
        }
        let other_key = format!("{MINIMAL}\n[pipeline]\nstage_timeout_ms = 100\n");
        assert_eq!(warnings(&other_key).len(), 1);
    }

    #[test]
    fn test_warns_about_default_upstream_and_old_timeout_name() {
        let table = |text: &str| toml::from_str::<toml::Table>(text).unwrap();
        let base = "[pipeline]\non_error = \"allow\"\n";
        let no_url = warnings_for(&table(base), false);
        assert_eq!(no_url.len(), 1, "{no_url:?}");
        assert!(no_url[0].contains("upstream.url"), "{no_url:?}");
        assert!(
            warnings_for(&table(base), true).is_empty(),
            "GUARDRAIL_UPSTREAM set"
        );

        let old_name = format!("{base}[upstream]\nurl = \"https://x.test\"\nconnect_timeout = 5\n");
        let w = warnings_for(&table(&old_name), false);
        assert_eq!(w.len(), 1, "{w:?}");
        assert!(w[0].contains("connect_timeout_secs"), "{w:?}");

        // The old name still sets the value.
        let f = write_temp_config(&format!("{MINIMAL}connect_timeout = 5\n"));
        assert_eq!(
            load_config(f.path()).unwrap().upstream.connect_timeout_secs,
            5
        );
    }

    /// A key the schema doesn't know is an error that names the key, at
    /// every level: a misspelt setting must not fall back to its default.
    #[test]
    fn test_unknown_keys_are_refused() {
        for (extra, key) in [
            ("unknown_section = 1", "unknown_section"),
            ("[pipeline]\non_eror = \"block\"", "on_eror"),
            (
                "[stages.pii_redactor]\nredact_response = true",
                "redact_response",
            ),
            (
                "[observability.audit_log]\nenabled = true\ndirectory = \"/tmp\"",
                "directory",
            ),
        ] {
            let f = write_temp_config(&format!("{MINIMAL}\n{extra}\n"));
            let err = load_config(f.path())
                .expect_err(&format!("loaded with {extra:?}"))
                .to_string();
            assert!(err.contains("unknown field"), "{err}");
            assert!(err.contains(&format!("`{key}`")), "names `{key}`: {err}");
        }
    }

    /// `MINIMAL` with `regex_injection` settings appended.
    fn with_injection_rules(settings: &str) -> String {
        format!("{MINIMAL}\n[stages.regex_injection]\n{settings}\n")
    }

    /// The error from `load_config` (which `guardrail validate` runs) and
    /// from `build_pipeline` (startup and reload), or `None` if both load.
    fn load_errors(toml_text: &str) -> Option<(String, String)> {
        let f = write_temp_config(toml_text);
        let loaded = load_config(f.path()).err().map(|e| e.to_string());
        let config: Config = toml::from_str(toml_text).unwrap();
        let built = build_pipeline(&config).err().map(|e| e.to_string());
        match (loaded, built) {
            (None, None) => None,
            (loaded, built) => Some((loaded.unwrap_or_default(), built.unwrap_or_default())),
        }
    }

    #[test]
    fn test_injection_rule_with_unicode_word_boundary_is_refused() {
        // With a Unicode `\b` the regex crate scans any text that contains
        // a non-ASCII character about 100 times slower.
        let mut rules_file = tempfile::NamedTempFile::new().unwrap();
        writeln!(rules_file, "(?i)ignore\\s+everything\n(?i)\\bjailbreak\\b").unwrap();
        let from_file = format!("rules_file = '{}'", rules_file.path().display());
        for settings in [r"extra_rules = ['(?i)\bjailbreak\b']", from_file.as_str()] {
            let (loaded, built) = load_errors(&with_injection_rules(settings))
                .unwrap_or_else(|| panic!("loaded with {settings}"));
            for err in [loaded, built] {
                assert!(err.contains(r"(?i)\bjailbreak\b"), "names the rule: {err}");
                assert!(err.contains(r"(?-u:\b)"), "says what to write: {err}");
            }
        }
    }

    #[test]
    fn test_injection_rule_with_ascii_word_boundary_loads() {
        let settings = r"extra_rules = ['(?i)(?-u:\b)jailbreak(?-u:\b)']";
        assert_eq!(load_errors(&with_injection_rules(settings)), None);
    }

    #[test]
    fn test_load_missing_file_errors() {
        let result = load_config("/nonexistent/path/guardrail.toml");
        assert!(matches!(result, Err(ConfigLoadError::Io { .. })));
    }

    #[test]
    fn test_load_invalid_toml_errors() {
        let f = write_temp_config("this is not valid toml {{{");
        let result = load_config(f.path());
        assert!(matches!(result, Err(ConfigLoadError::Parse { .. })));
    }

    #[test]
    fn test_load_invalid_semantics_errors() {
        // Bad upstream scheme triggers validation failure.
        let f = write_temp_config(
            r#"
[server]
host = "0.0.0.0"
port = 8080

[upstream]
url = "ftp://example.com"
"#,
        );
        let result = load_config(f.path());
        assert!(matches!(result, Err(ConfigLoadError::Validation(_))));
    }

    #[test]
    fn test_build_pipeline_minimal() {
        let config: Config = toml::from_str(MINIMAL).unwrap();
        let pipeline = build_pipeline(&config).unwrap();
        // Default request_stages = [regex_injection, onnx_injection, pii_redactor, toxicity, policy]
        // Only enabled ones run: regex_injection + pii_redactor = 2
        assert_eq!(pipeline.len(), 2);
    }

    #[test]
    fn test_build_pipeline_with_policy() {
        let toml_str = r#"
[server]
host = "0.0.0.0"
port = 8080

[upstream]
url = "https://api.openai.com"

[[policy.rules]]
name = "test-rule"
[policy.rules.when]
always = true
[policy.rules.then]
action = "block"
"#;
        let config: Config = toml::from_str(toml_str).unwrap();
        let pipeline = build_pipeline(&config).unwrap();
        // regex_injection + pii_redactor + policy = 3
        assert_eq!(pipeline.len(), 3);
    }

    #[test]
    fn test_config_handle_load_and_reload() {
        let f = write_temp_config(MINIMAL);
        let handle = ConfigHandle::load(f.path()).unwrap();
        assert_eq!(handle.pipeline().len(), 2);
        handle.reload().unwrap();
        assert_eq!(handle.pipeline().len(), 2);
    }

    #[test]
    fn test_startup_only_changes_are_named() {
        let old: Config = toml::from_str(MINIMAL).unwrap();
        assert!(startup_only_changes(&old, &old.clone()).is_empty());

        let new: Config = toml::from_str(&format!(
            "{MINIMAL}connect_timeout_secs = 3\n\n[observability]\nlog_level = \"debug\"\n"
        ))
        .unwrap();
        assert_eq!(
            startup_only_changes(&old, &new),
            ["upstream.connect_timeout_secs", "observability.log_level"]
        );

        // Settings read per request aren't listed.
        let per_request: Config = toml::from_str(&format!(
            "{MINIMAL}timeout_secs = 5\n\n[pipeline]\nstage_timeout_ms = 100\n"
        ))
        .unwrap();
        assert!(startup_only_changes(&old, &per_request).is_empty());
    }

    /// A reload that changes only an ONNX stage's threshold or limits keeps
    /// the loaded model; one that changes the model or the runtime options
    /// loads it again.
    #[cfg(feature = "onnx")]
    #[test]
    fn test_reload_reuses_unchanged_onnx_models() {
        let fixture = |name: &str| {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../guardrail-classifiers/tests/fixtures/onnx")
                .join(name)
                .to_string_lossy()
                .replace('\\', "/")
        };
        let config = |threshold: f32, sessions: usize| {
            format!(
                "{MINIMAL}\n[pipeline]\non_error = \"allow\"\n\n\
                 [onnx]\nsessions = {sessions}\nintra_threads = 1\n\n\
                 [stages.onnx_injection]\nenabled = true\nthreshold = {threshold}\n\
                 model_path = '{}'\ntokenizer_path = '{}'\n",
                fixture("keyword_2class.onnx"),
                fixture("tokenizer.json"),
            )
        };
        let loaded = |handle: &ConfigHandle| {
            handle
                .models
                .lock()
                .unwrap()
                .onnx_injection
                .clone()
                .unwrap()
                .1
        };

        let f = write_temp_config(&config(0.85, 1));
        let handle = ConfigHandle::load(f.path()).unwrap();
        let first = loaded(&handle);

        std::fs::write(f.path(), config(0.5, 1)).unwrap();
        handle.reload().unwrap();
        assert!(loaded(&handle).shares_model_with(&first), "threshold only");

        std::fs::write(f.path(), config(0.5, 2)).unwrap();
        handle.reload().unwrap();
        assert!(
            !loaded(&handle).shares_model_with(&first),
            "sessions changed"
        );
    }

    #[test]
    fn test_config_handle_pipeline_snapshot_stable() {
        let f = write_temp_config(MINIMAL);
        let handle = ConfigHandle::load(f.path()).unwrap();
        let snapshot1 = handle.pipeline();
        handle.reload().unwrap();
        let snapshot2 = handle.pipeline();
        assert_eq!(snapshot1.len(), snapshot2.len());
    }

    #[test]
    fn test_disabled_stages_produce_empty_pipeline() {
        let toml_str = r#"
[server]
host = "0.0.0.0"
port = 8080

[upstream]
url = "https://api.openai.com"

[stages.regex_injection]
enabled = false

[stages.pii_redactor]
enabled = false
"#;
        let config: Config = toml::from_str(toml_str).unwrap();
        let pipeline = build_pipeline(&config).unwrap();
        assert_eq!(pipeline.len(), 0);
    }

    // ── Response-side redaction ─────────────────────────────────────────────

    #[test]
    fn test_response_redactor_disabled_by_default() {
        let config: Config = toml::from_str(MINIMAL).unwrap();
        assert!(!config.stages.pii_redactor.redact_responses);
        let redactor = build_response_redactor(&config).unwrap();
        assert!(redactor.is_none());
    }

    #[test]
    fn test_response_redactor_enabled() {
        let toml_str = r#"
[server]
host = "0.0.0.0"
port = 8080

[upstream]
url = "https://api.openai.com"

[stages.pii_redactor]
enabled = true
redact_responses = true
"#;
        let config: Config = toml::from_str(toml_str).unwrap();
        let redactor = build_response_redactor(&config).unwrap();
        assert!(redactor.is_some());
    }

    #[test]
    fn test_response_redactor_not_built_if_pii_stage_disabled() {
        let toml_str = r#"
[server]
host = "0.0.0.0"
port = 8080

[upstream]
url = "https://api.openai.com"

[stages.pii_redactor]
enabled = false
redact_responses = true
"#;
        let config: Config = toml::from_str(toml_str).unwrap();
        let redactor = build_response_redactor(&config).unwrap();
        assert!(redactor.is_none());
    }

    #[test]
    fn test_config_handle_response_redactor_default_none() {
        let f = write_temp_config(MINIMAL);
        let handle = ConfigHandle::load(f.path()).unwrap();
        assert!(handle.response_redactor().is_none());
    }

    // ── Policy rule with when/then shape ────────────────────────────────────

    #[test]
    fn test_policy_rule_when_then_content_contains() {
        let toml_str = r#"
[server]
host = "0.0.0.0"
port = 8080

[upstream]
url = "https://api.openai.com"

[[policy.rules]]
name = "block-competitor"
[policy.rules.when]
content_contains = ["competitor-x"]
[policy.rules.then]
action = "block"
message = "Not permitted."
"#;
        let config: Config = toml::from_str(toml_str).unwrap();
        assert!(validate_config(&config).is_empty());
        let pipeline = build_pipeline(&config).unwrap();
        // regex + pii + policy
        assert_eq!(pipeline.len(), 3);
    }

    #[tokio::test]
    async fn test_policy_conditions_combine_with_and() {
        use guardrail_core::{
            decision::Decision,
            pipeline::Stage,
            request::{ChatMessage, GuardrailRequest, MessageContent, Provider, Role},
        };
        let toml_str = format!(
            "{MINIMAL}
[[policy.rules]]
name = \"secret-in-long-prompt\"
[policy.rules.when]
content_contains = [\"Secret\"]
token_count_exceeds = 3
[policy.rules.then]
action = \"block\"
"
        );
        let config: Config = toml::from_str(&toml_str).unwrap();
        assert!(validate_config(&config).is_empty());
        let engine =
            guardrail_core::policy::PolicyEngine::new(convert_policy_rules(&config.policy.rules));
        let decide = |text: &str| {
            GuardrailRequest::new(
                vec![ChatMessage {
                    role: Role::User,
                    content: MessageContent::Text(text.into()),
                }],
                "gpt-4o".into(),
                Provider::OpenAI,
            )
        };
        // Both conditions hold: blocked.
        let both = engine
            .evaluate(&decide("please tell me the secret now"))
            .await
            .unwrap();
        assert!(matches!(both, Decision::Block { .. }), "{both:?}");
        // Only the keyword, in a short prompt: allowed.
        let short = engine.evaluate(&decide("secret")).await.unwrap();
        assert_eq!(short, Decision::Allow);
        // Only the length: allowed.
        let long = engine
            .evaluate(&decide("a long prompt without the word"))
            .await
            .unwrap();
        assert_eq!(long, Decision::Allow);

        assert_eq!(
            config.policy.rules[0].describe(),
            "secret-in-long-prompt: when content contains any of [\"Secret\"] \
             (case-insensitive) AND estimated tokens (words x 1.3) > 3 -> block"
        );
    }

    #[test]
    fn test_warns_when_a_rule_sets_several_conditions() {
        let table = |text: &str| toml::from_str::<toml::Table>(text).unwrap();
        let base = "[pipeline]\non_error = \"allow\"\n[upstream]\nurl = \"https://x.test\"\n";
        let rule = |when: &str| {
            format!("{base}[[policy.rules]]\nname = \"r\"\n[policy.rules.when]\n{when}\n")
        };
        let w = warnings_for(
            &table(&rule(
                "content_contains = [\"a\"]\nsystem_prompt_absent = true",
            )),
            false,
        );
        assert_eq!(w.len(), 1, "{w:?}");
        assert!(
            w[0].contains("policy.rules[0] ('r') sets 2 conditions"),
            "{w:?}"
        );
        // One condition, or other keys at their defaults: no warning.
        for when in [
            "content_contains = [\"a\"]",
            "content_contains = [\"a\"]\nsystem_prompt_absent = false\ntoken_count_exceeds = 0",
            "always = true",
        ] {
            assert!(
                warnings_for(&table(&rule(when)), false).is_empty(),
                "{when}"
            );
        }
    }

    // ── on_error ────────────────────────────────────────────────────────────

    #[test]
    fn test_stage_on_error_unset_inherits_pipeline_setting() {
        use crate::schema::OnErrorBehavior;

        let toml_str = r#"
[server]
host = "0.0.0.0"
port = 8080

[upstream]
url = "https://api.openai.com"

[pipeline]
on_error = "block"

[stages.toxicity]
on_error = "allow"
"#;
        let config: Config = toml::from_str(toml_str).unwrap();
        assert_eq!(config.stages.onnx_injection.on_error, None);
        assert_eq!(
            config.stages.toxicity.on_error,
            Some(OnErrorBehavior::Allow)
        );

        let pipeline_default = config.pipeline.on_error;
        assert_eq!(
            OnErrorBehavior::resolve(config.stages.onnx_injection.on_error, pipeline_default),
            OnErrorBehavior::Block
        );
        assert_eq!(
            OnErrorBehavior::resolve(config.stages.toxicity.on_error, pipeline_default),
            OnErrorBehavior::Allow
        );
    }

    #[test]
    fn test_on_error_defaults_to_fail_open() {
        let config: Config = toml::from_str(MINIMAL).unwrap();
        assert_eq!(
            config.pipeline.on_error.fail_mode(),
            guardrail_core::FailMode::Open
        );
        assert_eq!(config.stages.onnx_injection.on_error, None);
        assert_eq!(config.stages.toxicity.on_error, None);
    }

    /// Each documented stage setting must change what the built pipeline
    /// does. Before these were wired up, every one of these configs behaved
    /// exactly like the defaults.
    mod wired_settings {
        use super::*;
        use guardrail_core::decision::Decision;
        use guardrail_core::test_helpers::pii_request;

        const BASE: &str = "[server]\nhost = \"127.0.0.1\"\nport = 8080\n\n\
                            [upstream]\nurl = \"https://api.openai.com\"\n\n";

        fn config(extra: &str) -> Config {
            let config: Config = toml::from_str(&format!("{BASE}{extra}")).unwrap();
            assert!(
                validate_config(&config).is_empty(),
                "{:?}",
                validate_config(&config)
            );
            config
        }

        async fn decide(config: &Config) -> Decision {
            build_pipeline(config)
                .unwrap()
                .run(pii_request())
                .await
                .unwrap()
                .0
        }

        #[tokio::test]
        async fn pii_replacements_are_used() {
            let c = config("[stages.pii_redactor.replacements]\nemail = \"<redacted-email>\"\n");
            match decide(&c).await {
                Decision::Redact { mutated, .. } => {
                    let text = mutated.user_text();
                    assert!(text.contains("<redacted-email>"), "{text}");
                    assert!(!text.contains("[EMAIL]"), "{text}");
                    // Entities without an override keep their default token.
                    assert!(text.contains("[PHONE]"), "{text}");
                }
                other => panic!("expected Redact, got {other:?}"),
            }
        }

        #[test]
        fn pii_replacements_also_apply_to_responses() {
            let c = config(
                "[stages.pii_redactor]\nredact_responses = true\n\n\
                 [stages.pii_redactor.replacements]\nemail = \"<e>\"\n",
            );
            let r = build_response_redactor(&c)
                .unwrap()
                .expect("response redactor");
            assert_eq!(r.redact_text("a@b.co"), "<e>");
        }

        #[tokio::test]
        async fn pii_action_block_blocks() {
            let c = config("[stages.pii_redactor]\naction = \"block\"\n");
            match decide(&c).await {
                Decision::Block { code, reason } => {
                    assert_eq!(code.as_str(), guardrail_classifiers::PII_BLOCK_CODE);
                    assert!(
                        !reason.contains("user@example.com"),
                        "reason leaks PII: {reason}"
                    );
                }
                other => panic!("expected Block, got {other:?}"),
            }
        }

        #[tokio::test]
        async fn pii_action_log_only_forwards_unchanged() {
            let c = config("[stages.pii_redactor]\naction = \"log_only\"\n");
            assert_eq!(decide(&c).await, Decision::Allow);
        }

        #[test]
        fn removing_output_pii_redactor_disables_response_redaction() {
            let on = config("[stages.pii_redactor]\nredact_responses = true\n");
            assert!(build_response_redactor(&on).unwrap().is_some());

            let off = config(
                "[pipeline]\nresponse_stages = []\n\n\
                 [stages.pii_redactor]\nredact_responses = true\n",
            );
            assert!(build_response_redactor(&off).unwrap().is_none());
        }

        #[tokio::test]
        async fn regex_action_redact_still_blocks() {
            // "redact" means nothing for a detection stage; it's kept working
            // as "block" (with a warning at load) rather than rejected.
            let c = config("[stages.regex_injection]\naction = \"redact\"\n");
            let req = guardrail_core::test_helpers::injection_request();
            let decision = build_pipeline(&c).unwrap().run(req).await.unwrap().0;
            assert!(matches!(decision, Decision::Block { .. }));
        }

        #[test]
        fn toxicity_scan_roles_are_validated() {
            let bad: Config = toml::from_str(&format!(
                "{BASE}[stages.toxicity]\nenabled = true\nscan_roles = [\"users\"]\n"
            ))
            .unwrap();
            assert!(validate_config(&bad)
                .iter()
                .any(|e| e.contains("unknown role 'users'")));

            let empty: Config = toml::from_str(&format!(
                "{BASE}[stages.toxicity]\nenabled = true\nscan_roles = []\n"
            ))
            .unwrap();
            assert!(validate_config(&empty)
                .iter()
                .any(|e| e.contains("scan_roles is empty")));
        }
    }

    /// `action` and `scan_roles` on the ONNX stages, against the keyword
    /// fixture model (scores ~1.0 when the text contains "trigger").
    #[cfg(feature = "onnx")]
    mod onnx_wired_settings {
        use super::*;
        use guardrail_core::decision::Decision;
        use guardrail_core::request::{
            ChatMessage, GuardrailRequest, MessageContent, Provider, Role,
        };

        fn fixture(name: &str) -> String {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../guardrail-classifiers/tests/fixtures/onnx")
                .join(name)
                .to_string_lossy()
                .replace('\\', "/")
        }

        fn config(stage: &str, model: &str, extra: &str) -> Config {
            let s = format!(
                "[server]\nhost = \"127.0.0.1\"\nport = 8080\n\n\
                 [upstream]\nurl = \"https://api.openai.com\"\n\n\
                 [pipeline]\nrequest_stages = [\"{stage}\"]\n\n\
                 [stages.{stage}]\nenabled = true\nmodel_path = '{}'\ntokenizer_path = '{}'\n{extra}",
                fixture(model),
                fixture("tokenizer.json"),
            );
            let config: Config = toml::from_str(&s).unwrap();
            assert!(
                validate_config(&config).is_empty(),
                "{:?}",
                validate_config(&config)
            );
            config
        }

        fn request(messages: &[(Role, &str)]) -> GuardrailRequest {
            GuardrailRequest::new(
                messages
                    .iter()
                    .map(|(role, text)| ChatMessage {
                        role: role.clone(),
                        content: MessageContent::Text((*text).into()),
                    })
                    .collect(),
                "gpt-4o".into(),
                Provider::OpenAI,
            )
        }

        async fn decide(config: &Config, req: GuardrailRequest) -> Decision {
            build_pipeline(config).unwrap().run(req).await.unwrap().0
        }

        #[tokio::test]
        async fn onnx_action_log_only_allows_positives() {
            let positive = || request(&[(Role::User, "trigger")]);
            for (stage, model) in [
                ("onnx_injection", "keyword_2class.onnx"),
                ("toxicity", "keyword_multilabel.onnx"),
            ] {
                let blocking = config(stage, model, "");
                assert!(matches!(
                    decide(&blocking, positive()).await,
                    Decision::Block { .. }
                ));

                let log_only = config(stage, model, "action = \"log_only\"\n");
                assert_eq!(
                    decide(&log_only, positive()).await,
                    Decision::Allow,
                    "{stage}"
                );
            }
        }

        #[tokio::test]
        async fn toxicity_scan_roles_selects_which_messages_are_scored() {
            let system_trigger = || request(&[(Role::System, "trigger"), (Role::User, "hello")]);

            // Default ["user"]: a toxic system prompt isn't scanned.
            let default = config("toxicity", "keyword_multilabel.onnx", "");
            assert_eq!(decide(&default, system_trigger()).await, Decision::Allow);

            let with_system = config(
                "toxicity",
                "keyword_multilabel.onnx",
                "scan_roles = [\"system\", \"user\"]\n",
            );
            assert!(matches!(
                decide(&with_system, system_trigger()).await,
                Decision::Block { .. }
            ));

            // And restricting to "system" stops user text from being scored.
            let system_only = config(
                "toxicity",
                "keyword_multilabel.onnx",
                "scan_roles = [\"system\"]\n",
            );
            let user_trigger = request(&[(Role::System, "hello"), (Role::User, "trigger")]);
            assert_eq!(decide(&system_only, user_trigger).await, Decision::Allow);
        }
    }

    /// End-to-end `on_error` tests: build a pipeline from TOML with an ONNX
    /// stage whose model has the wrong output shape, so every inference
    /// errors, and check that `on_error` decides the outcome. Before the
    /// fix, all of these returned `Allow` regardless of configuration.
    #[cfg(feature = "onnx")]
    mod onnx_on_error {
        use super::*;
        use guardrail_core::{decision::Decision, pipeline::STAGE_ERROR_CODE};

        fn fixture(name: &str) -> String {
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../guardrail-classifiers/tests/fixtures/onnx")
                .join(name)
                .to_string_lossy()
                .replace('\\', "/")
        }

        /// `stage` is `onnx_injection` or `toxicity`; `pipeline_on_error` and
        /// `stage_on_error` are inserted as-is (`None` leaves the key out).
        fn config(
            stage: &str,
            pipeline_on_error: Option<&str>,
            stage_on_error: Option<&str>,
        ) -> Config {
            let mut s = String::from(
                "[server]\nhost = \"127.0.0.1\"\nport = 8080\n\n\
                 [upstream]\nurl = \"https://api.openai.com\"\n\n\
                 [stages.regex_injection]\nenabled = false\n\n\
                 [stages.pii_redactor]\nenabled = false\n\n",
            );
            s.push_str("[pipeline]\n");
            s.push_str(&format!("request_stages = [\"{stage}\"]\n"));
            if let Some(v) = pipeline_on_error {
                s.push_str(&format!("on_error = \"{v}\"\n"));
            }
            s.push_str(&format!("\n[stages.{stage}]\nenabled = true\n"));
            s.push_str(&format!(
                "model_path = '{}'\n",
                fixture("wrong_output.onnx")
            ));
            s.push_str(&format!(
                "tokenizer_path = '{}'\n",
                fixture("tokenizer.json")
            ));
            if let Some(v) = stage_on_error {
                s.push_str(&format!("on_error = \"{v}\"\n"));
            }
            let config: Config = toml::from_str(&s).unwrap();
            assert!(validate_config(&config).is_empty());
            config
        }

        async fn decide(config: &Config) -> Decision {
            let pipeline = build_pipeline(config).unwrap();
            assert_eq!(pipeline.len(), 1);
            let req = guardrail_core::test_helpers::clean_request();
            pipeline.run(req).await.unwrap().0
        }

        fn assert_stage_error_block(decision: Decision) {
            match decision {
                Decision::Block { code, .. } => assert_eq!(code.as_str(), STAGE_ERROR_CODE),
                other => panic!("expected Block(stage_error), got {other:?}"),
            }
        }

        #[tokio::test]
        async fn default_fails_open() {
            for stage in ["onnx_injection", "toxicity"] {
                assert_eq!(
                    decide(&config(stage, None, None)).await,
                    Decision::Allow,
                    "{stage}"
                );
            }
        }

        #[tokio::test]
        async fn pipeline_block_applies_to_onnx_stage() {
            for stage in ["onnx_injection", "toxicity"] {
                assert_stage_error_block(decide(&config(stage, Some("block"), None)).await);
            }
        }

        #[tokio::test]
        async fn stage_block_overrides_pipeline_allow() {
            for stage in ["onnx_injection", "toxicity"] {
                assert_stage_error_block(
                    decide(&config(stage, Some("allow"), Some("block"))).await,
                );
            }
        }

        #[tokio::test]
        async fn stage_allow_overrides_pipeline_block() {
            for stage in ["onnx_injection", "toxicity"] {
                assert_eq!(
                    decide(&config(stage, Some("block"), Some("allow"))).await,
                    Decision::Allow,
                    "{stage}"
                );
            }
        }
    }

    // ── Environment variable overlay ────────────────────────────────────────

    /// Apply overrides from `vars` (never the real environment) to the
    /// minimal config.
    fn with_env(vars: &[(&str, &str)]) -> Config {
        let mut config: Config = toml::from_str(MINIMAL).unwrap();
        let vars: std::collections::HashMap<String, String> = vars
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        apply_env_overrides(&mut config, |name| vars.get(name).cloned());
        config
    }

    #[test]
    fn test_env_overrides() {
        let config = with_env(&[
            ("GUARDRAIL_UPSTREAM", "https://api.anthropic.com"),
            ("GUARDRAIL_PORT", "9999"),
            ("GUARDRAIL_LOG_LEVEL", "debug"),
            ("GUARDRAIL_OTLP_ENDPOINT", "http://collector:4317"),
        ]);
        assert_eq!(config.upstream.url, "https://api.anthropic.com");
        assert_eq!(config.server.port, 9999);
        assert_eq!(config.observability.log_level, "debug");
        assert_eq!(config.observability.otlp_endpoint, "http://collector:4317");
    }

    #[test]
    fn test_env_overrides_ignore_empty_and_invalid_values() {
        let config = with_env(&[("GUARDRAIL_UPSTREAM", " "), ("GUARDRAIL_PORT", "notaport")]);
        assert_eq!(config.upstream.url, "https://api.openai.com");
        assert_eq!(config.server.port, 8080);
    }
}
