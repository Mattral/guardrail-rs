//! Conversion between raw JSON request bodies and [`GuardrailRequest`].
//!
//! The original JSON body is the source of truth. [`parse_body`] walks it
//! and pulls out every string the stages should scan, remembering where
//! each one came from (a JSON pointer). Stages see those strings as a
//! [`GuardrailRequest`]. [`ScannedBody::apply`] then writes the (possibly
//! redacted) strings back to the same places in the original body.
//! Everything else in the body (tool calls, images, `cache_control`,
//! unknown fields and part types) is never rebuilt, so it reaches the
//! upstream exactly as the client sent it.
//!
//! # What is scanned
//!
//! | Provider | Strings |
//! |----------|---------|
//! | OpenAI-compatible | message `content` strings, `text` and `refusal` parts, assistant `refusal`, `tool_calls[].function.arguments`, legacy `function_call.arguments` |
//! | Anthropic | top-level `system` (string or text blocks), message `content` strings, `text` blocks, `tool_use` input (every string value), `tool_result` content (a string, or text, `search_result` and `document` blocks), `search_result` title and content, `document` title, context and text sources |
//! | OpenAI Responses | `instructions`, `input` (a string, or items: message `content` strings and `input_text` / `output_text` / `refusal` parts, `function_call` and `mcp_call` arguments, `custom_tool_call` input, and the output of `function_call_output`, `custom_tool_call_output`, `mcp_call` (also its `error`), `local_shell_call_output`, `shell_call_output` and `apply_patch_call_output`) |
//!
//! Images, audio and files are not scanned (there is no text to scan), and
//! Anthropic `thinking` blocks are left alone: they are signed, and
//! changing them would make the upstream reject the request.
//!
//! Numbers in `tool_use` input are not scanned either (a replacement would
//! change their JSON type), nor are fields outside the messages: tool
//! definitions, `user` and `metadata`.

use guardrail_core::{
    request::{
        ChatMessage, ContentPart, GuardrailRequest, ImageUrl, MessageContent, Provider, Role,
    },
    GuardrailError,
};
use serde_json::{json, Value};

/// A parsed request body, with the location of every string the stages
/// scan. Produced by [`parse_body`].
#[derive(Debug, Clone)]
pub struct ScannedBody {
    body: Value,
    /// For each message of the [`GuardrailRequest`], the JSON pointers of
    /// its text, in the order the message's text parts appear.
    pointers: Vec<Vec<String>>,
}

impl ScannedBody {
    /// The original body.
    pub fn body(&self) -> &Value {
        &self.body
    }

    /// Write the text of `req` (normally the pipeline's final, possibly
    /// redacted request) back into the original body and return it.
    ///
    /// # Errors
    ///
    /// Returns [`GuardrailError::Internal`] if `req` no longer lines up
    /// with the body: a different number of messages, or of text parts in a
    /// message. Built-in stages never do that; the caller should refuse to
    /// forward rather than send text that may not have been redacted.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use guardrail_core::request::{MessageContent, Provider};
    /// use guardrail_proxy::translate::parse_body;
    ///
    /// let body = br#"{"model":"gpt-4o","messages":[{"role":"user","name":"al","content":"hi al@example.com"}]}"#;
    /// let (mut req, scanned) = parse_body(body, Provider::OpenAI).unwrap();
    /// req.messages[0].content = MessageContent::Text("hi [EMAIL]".into());
    ///
    /// let out = scanned.apply(&req).unwrap();
    /// assert_eq!(out["messages"][0]["content"], "hi [EMAIL]");
    /// assert_eq!(out["messages"][0]["name"], "al");
    /// ```
    pub fn apply(mut self, req: &GuardrailRequest) -> Result<Value, GuardrailError> {
        if req.messages.len() != self.pointers.len() {
            return Err(GuardrailError::Internal(format!(
                "request has {} messages after the pipeline, expected {}",
                req.messages.len(),
                self.pointers.len()
            )));
        }
        for (i, (message, pointers)) in req.messages.iter().zip(&self.pointers).enumerate() {
            let texts = message_texts(&message.content);
            if texts.len() != pointers.len() {
                // A message with no text (e.g. only an image) is `Text("")`.
                if pointers.is_empty() && texts.iter().all(|t| t.is_empty()) {
                    continue;
                }
                return Err(GuardrailError::Internal(format!(
                    "message {i} has {} text parts after the pipeline, expected {}",
                    texts.len(),
                    pointers.len()
                )));
            }
            for (pointer, text) in pointers.iter().zip(texts) {
                let slot = self.body.pointer_mut(pointer).ok_or_else(|| {
                    GuardrailError::Internal(format!("request body has no {pointer}"))
                })?;
                if slot.as_str() != Some(text) {
                    *slot = Value::String(text.to_string());
                }
            }
        }
        Ok(self.body)
    }
}

/// The text parts of `content`, in order.
fn message_texts(content: &MessageContent) -> Vec<&str> {
    match content {
        MessageContent::Text(text) => vec![text.as_str()],
        MessageContent::Parts(parts) => parts
            .iter()
            .filter_map(|p| match p {
                ContentPart::Text { text } => Some(text.as_str()),
                ContentPart::ImageUrl { .. } => None,
            })
            .collect(),
    }
}

/// Parse a raw JSON request body into a [`GuardrailRequest`].
///
/// Shorthand for [`parse_body`] when the body itself isn't needed.
///
/// # Errors
///
/// As for [`parse_body`].
///
/// # Examples
///
/// ```rust
/// use guardrail_proxy::translate::parse_request;
/// use guardrail_core::request::Provider;
///
/// let body = br#"{
///     "model": "gpt-4o",
///     "messages": [{"role": "user", "content": "Hello"}]
/// }"#;
///
/// let req = parse_request(body, Provider::OpenAI).unwrap();
/// assert_eq!(req.model, "gpt-4o");
/// assert_eq!(req.messages.len(), 1);
/// ```
pub fn parse_request(body: &[u8], provider: Provider) -> Result<GuardrailRequest, GuardrailError> {
    parse_body(body, provider).map(|(req, _)| req)
}

/// The shape of a scanned request body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Api {
    /// OpenAI-compatible `/v1/chat/completions` (also Azure OpenAI).
    ChatCompletions,
    /// Anthropic `/v1/messages`.
    Messages,
    /// OpenAI `/v1/responses`.
    Responses,
}

/// Like [`parse_body`], for any [`Api`]. `default_model` is used when the
/// body has no `model` (Azure OpenAI puts the deployment in the path
/// instead); with `None`, a missing `model` is an error for chat
/// completions and messages. A Responses body may omit both `model` and
/// `input`.
///
/// # Errors
///
/// As for [`parse_body`].
///
/// # Examples
///
/// ```rust
/// use guardrail_core::request::{Provider, Role};
/// use guardrail_proxy::translate::{parse_api_body, Api};
///
/// let body = br#"{"model": "gpt-4.1", "instructions": "Be brief.", "input": "Hi"}"#;
/// let (req, _) = parse_api_body(body, Api::Responses, Provider::OpenAI, None).unwrap();
/// assert_eq!(req.messages[0].role, Role::System);
/// assert_eq!(req.messages[1].role, Role::User);
/// ```
pub fn parse_api_body(
    body: &[u8],
    api: Api,
    provider: Provider,
    default_model: Option<&str>,
) -> Result<(GuardrailRequest, ScannedBody), GuardrailError> {
    let value: Value = serde_json::from_slice(body)?;

    let model = match (value.get("model").and_then(Value::as_str), default_model) {
        (Some(model), _) => model.to_string(),
        (None, Some(default)) => default.to_string(),
        (None, None) if api == Api::Responses => String::new(),
        (None, None) => {
            return Err(GuardrailError::Internal(
                "missing or invalid 'model' field".into(),
            ))
        }
    };
    let stream = value
        .get("stream")
        .and_then(Value::as_bool)
        .unwrap_or(false);

    let extracted = match api {
        Api::ChatCompletions | Api::Messages => extract_chat(&value, api)?,
        Api::Responses => extract_responses(&value)?,
    };

    let mut extra = value.clone();
    if let Value::Object(map) = &mut extra {
        map.remove("model");
        map.remove("messages");
        map.remove("stream");
    }

    let (messages, pointers) = extracted.into_iter().map(Extracted::finish).unzip();
    let req = GuardrailRequest {
        id: uuid::Uuid::new_v4(),
        received_at: std::time::SystemTime::now(),
        messages,
        provider,
        model,
        stream,
        extra,
    };
    Ok((
        req,
        ScannedBody {
            body: value,
            pointers,
        },
    ))
}

/// Parse a raw JSON request body into the [`GuardrailRequest`] the stages
/// see, plus a [`ScannedBody`] to write their changes back with.
///
/// `GuardrailRequest::extra` holds the body without `model`, `messages` and
/// `stream`, for stages that want other fields. An Anthropic top-level
/// `system` becomes a leading system message.
///
/// # Errors
///
/// Returns [`GuardrailError::Serialization`] if `body` is not valid JSON, or
/// [`GuardrailError::Internal`] if `model` or `messages` is missing or
/// malformed, or a message has an unknown role.
pub fn parse_body(
    body: &[u8],
    provider: Provider,
) -> Result<(GuardrailRequest, ScannedBody), GuardrailError> {
    let api = if provider == Provider::Anthropic {
        Api::Messages
    } else {
        Api::ChatCompletions
    };
    parse_api_body(body, api, provider, None)
}

/// Chat completions and Anthropic messages: `messages`, plus the Anthropic
/// top-level `system`.
fn extract_chat(value: &Value, api: Api) -> Result<Vec<Extracted>, GuardrailError> {
    let messages = value
        .get("messages")
        .ok_or_else(|| GuardrailError::Internal("missing 'messages' field".into()))?
        .as_array()
        .ok_or_else(|| GuardrailError::Internal("'messages' must be an array".into()))?;

    let mut extracted = Vec::with_capacity(messages.len() + 1);
    if api == Api::Messages {
        if let Some(system) = extract_anthropic_system(value.get("system"))? {
            extracted.push(system);
        }
    }
    for (i, message) in messages.iter().enumerate() {
        extracted.push(extract_message(message, i, api)?);
    }
    Ok(extracted)
}

/// OpenAI Responses: `instructions` and `input`.
fn extract_responses(value: &Value) -> Result<Vec<Extracted>, GuardrailError> {
    let mut extracted = Vec::new();
    if let Some(instructions) = value.get("instructions").and_then(Value::as_str) {
        let mut system = Extracted::new(Role::System);
        system.plain_text("/instructions".into(), instructions);
        extracted.push(system);
    }
    match value.get("input") {
        None | Some(Value::Null) => {}
        Some(Value::String(s)) => {
            let mut user = Extracted::new(Role::User);
            user.plain_text("/input".into(), s);
            extracted.push(user);
        }
        Some(Value::Array(items)) => {
            for (i, item) in items.iter().enumerate() {
                if let Some(message) = extract_responses_item(item, i)? {
                    extracted.push(message);
                }
            }
        }
        Some(other) => {
            return Err(GuardrailError::Internal(format!(
                "'input' has unsupported JSON type: {other}"
            )))
        }
    }
    Ok(extracted)
}

/// One Responses `input` item. Types not listed here (reasoning, item
/// references, most built-in tool calls) are forwarded unscanned.
fn extract_responses_item(item: &Value, i: usize) -> Result<Option<Extracted>, GuardrailError> {
    let base = format!("/input/{i}");
    let kind = item.get("type").and_then(Value::as_str);
    match kind {
        None | Some("message") => {
            let role = item
                .get("role")
                .and_then(Value::as_str)
                .ok_or_else(|| GuardrailError::Internal(format!("input[{i}] missing 'role'")))?;
            let mut out = Extracted::new(role_from_str(role, &format!("input[{i}]"))?);
            match item.get("content") {
                Some(Value::String(s)) => out.plain_text(format!("{base}/content"), s),
                Some(Value::Array(parts)) => {
                    for (j, part) in parts.iter().enumerate() {
                        let at = format!("{base}/content/{j}");
                        match part.get("type").and_then(Value::as_str) {
                            Some("input_text" | "output_text" | "text") => {
                                if let Some(text) = part.get("text").and_then(Value::as_str) {
                                    out.text(format!("{at}/text"), text);
                                }
                            }
                            Some("refusal") => {
                                if let Some(text) = part.get("refusal").and_then(Value::as_str) {
                                    out.text(format!("{at}/refusal"), text);
                                }
                            }
                            Some("input_image") => {
                                if let Some(url) = part.get("image_url").and_then(Value::as_str) {
                                    out.segments.push(Segment::Image(ImageUrl {
                                        url: url.to_string(),
                                        detail: part
                                            .get("detail")
                                            .and_then(Value::as_str)
                                            .map(String::from),
                                    }));
                                }
                            }
                            _ => {}
                        }
                    }
                }
                _ => {}
            }
            Ok(Some(out))
        }
        Some("function_call") => {
            let mut out = Extracted::new(Role::Assistant);
            extract_field(item, "arguments", &base, &mut out);
            Ok(Some(out))
        }
        Some("custom_tool_call") => {
            let mut out = Extracted::new(Role::Assistant);
            extract_field(item, "input", &base, &mut out);
            Ok(Some(out))
        }
        // A remote tool's call and its result, in one item. All of it counts
        // as tool text, so the stages that score tool results see the output
        // and the error.
        Some("mcp_call") => {
            let mut out = Extracted::new(Role::Tool);
            extract_field(item, "arguments", &base, &mut out);
            extract_field(item, "output", &base, &mut out);
            if let Some(error) = item.get("error") {
                extract_strings(error, &format!("{base}/error"), &mut out);
            }
            Ok(Some(out))
        }
        Some(
            "function_call_output"
            | "custom_tool_call_output"
            | "local_shell_call_output"
            | "shell_call_output"
            | "apply_patch_call_output",
        ) => {
            let mut out = Extracted::new(Role::Tool);
            match item.get("output") {
                Some(Value::Array(parts)) => {
                    for (j, part) in parts.iter().enumerate() {
                        for field in ["text", "stdout", "stderr"] {
                            extract_field(part, field, &format!("{base}/output/{j}"), &mut out);
                        }
                    }
                }
                _ => extract_field(item, "output", &base, &mut out),
            }
            Ok(Some(out))
        }
        Some(_) => Ok(None),
    }
}

/// The string in `value[field]`, if there is one.
fn extract_field(value: &Value, field: &str, at: &str, out: &mut Extracted) {
    if let Some(text) = value.get(field).and_then(Value::as_str) {
        out.text(format!("{at}/{field}"), text);
    }
}

/// One message's scannable text, with where each piece came from.
struct Extracted {
    role: Role,
    segments: Vec<Segment>,
    /// The message's content is a single string with nothing else
    /// extracted: it is presented as `MessageContent::Text`.
    plain: bool,
}

enum Segment {
    Text { pointer: String, text: String },
    Image(ImageUrl),
}

impl Extracted {
    fn new(role: Role) -> Self {
        Self {
            role,
            segments: Vec::new(),
            plain: false,
        }
    }

    /// Text from a content field that is a plain string.
    fn plain_text(&mut self, pointer: String, text: &str) {
        self.plain = self.segments.is_empty();
        self.text(pointer, text);
    }

    fn text(&mut self, pointer: String, text: &str) {
        if !self.segments.is_empty() {
            self.plain = false;
        }
        self.segments.push(Segment::Text {
            pointer,
            text: text.to_string(),
        });
    }

    fn finish(self) -> (ChatMessage, Vec<String>) {
        let mut pointers = Vec::new();
        let mut parts = Vec::with_capacity(self.segments.len());
        for segment in self.segments {
            match segment {
                Segment::Text { pointer, text } => {
                    pointers.push(pointer);
                    parts.push(ContentPart::Text { text });
                }
                Segment::Image(image_url) => parts.push(ContentPart::ImageUrl { image_url }),
            }
        }
        let content = match parts.as_slice() {
            [] => MessageContent::Text(String::new()),
            [ContentPart::Text { text }] if self.plain => MessageContent::Text(text.clone()),
            _ => MessageContent::Parts(parts),
        };
        (
            ChatMessage {
                role: self.role,
                content,
            },
            pointers,
        )
    }
}

/// The Anthropic top-level `system`: a string, or an array of text blocks.
fn extract_anthropic_system(system: Option<&Value>) -> Result<Option<Extracted>, GuardrailError> {
    let mut out = Extracted::new(Role::System);
    match system {
        None | Some(Value::Null) => {}
        Some(Value::String(s)) => out.plain_text("/system".into(), s),
        Some(Value::Array(blocks)) => {
            for (j, block) in blocks.iter().enumerate() {
                if let Some(text) = text_block(block) {
                    out.text(format!("/system/{j}/text"), text);
                }
            }
        }
        Some(other) => {
            return Err(GuardrailError::Internal(format!(
                "'system' has unsupported JSON type: {other}"
            )))
        }
    }
    Ok((!out.segments.is_empty()).then_some(out))
}

fn parse_role(message: &Value, i: usize) -> Result<Role, GuardrailError> {
    let role = message
        .get("role")
        .and_then(Value::as_str)
        .ok_or_else(|| GuardrailError::Internal(format!("messages[{i}] missing 'role' field")))?;
    role_from_str(role, &format!("messages[{i}]"))
}

fn role_from_str(role: &str, location: &str) -> Result<Role, GuardrailError> {
    match role {
        "system" | "developer" => Ok(Role::System),
        "user" => Ok(Role::User),
        "assistant" => Ok(Role::Assistant),
        "tool" | "function" => Ok(Role::Tool),
        other => Err(GuardrailError::Internal(format!(
            "{location} has unknown role '{other}'"
        ))),
    }
}

fn extract_message(message: &Value, i: usize, api: Api) -> Result<Extracted, GuardrailError> {
    let mut out = Extracted::new(parse_role(message, i)?);
    let base = format!("/messages/{i}");
    let anthropic = api == Api::Messages;

    match message.get("content") {
        None | Some(Value::Null) => {}
        Some(Value::String(s)) => out.plain_text(format!("{base}/content"), s),
        Some(Value::Array(parts)) => {
            for (j, part) in parts.iter().enumerate() {
                let at = format!("{base}/content/{j}");
                if anthropic {
                    extract_anthropic_block(part, &at, &mut out);
                } else {
                    extract_openai_part(part, &at, &mut out);
                }
            }
        }
        Some(other) => {
            return Err(GuardrailError::Internal(format!(
                "messages[{i}] 'content' has unsupported JSON type: {other}"
            )))
        }
    }

    if !anthropic {
        if let Some(refusal) = message.get("refusal").and_then(Value::as_str) {
            out.text(format!("{base}/refusal"), refusal);
        }
        if let Some(calls) = message.get("tool_calls").and_then(Value::as_array) {
            for (k, call) in calls.iter().enumerate() {
                if let Some(args) = call.pointer("/function/arguments").and_then(Value::as_str) {
                    out.text(format!("{base}/tool_calls/{k}/function/arguments"), args);
                }
            }
        }
        if let Some(args) = message
            .pointer("/function_call/arguments")
            .and_then(Value::as_str)
        {
            out.text(format!("{base}/function_call/arguments"), args);
        }
    }
    Ok(out)
}

/// An OpenAI content part. Parts with no text (audio, files, unknown
/// types) are skipped.
fn extract_openai_part(part: &Value, at: &str, out: &mut Extracted) {
    match part.get("type").and_then(Value::as_str).unwrap_or("text") {
        "text" => {
            if let Some(text) = part.get("text").and_then(Value::as_str) {
                out.text(format!("{at}/text"), text);
            }
        }
        "refusal" => {
            if let Some(text) = part.get("refusal").and_then(Value::as_str) {
                out.text(format!("{at}/refusal"), text);
            }
        }
        "image_url" => {
            if let Some(url) = part.pointer("/image_url/url").and_then(Value::as_str) {
                out.segments.push(Segment::Image(ImageUrl {
                    url: url.to_string(),
                    detail: part
                        .pointer("/image_url/detail")
                        .and_then(Value::as_str)
                        .map(String::from),
                }));
            }
        }
        _ => {}
    }
}

/// An Anthropic content block. Blocks with no text (images, `thinking`,
/// unknown types) are skipped.
fn extract_anthropic_block(block: &Value, at: &str, out: &mut Extracted) {
    match block.get("type").and_then(Value::as_str) {
        Some("text") => {
            if let Some(text) = block.get("text").and_then(Value::as_str) {
                out.text(format!("{at}/text"), text);
            }
        }
        Some("tool_use") => {
            if let Some(input) = block.get("input") {
                extract_strings(input, &format!("{at}/input"), out);
            }
        }
        Some("tool_result") => match block.get("content") {
            Some(Value::String(s)) => out.text(format!("{at}/content"), s),
            Some(Value::Array(inner)) => {
                for (m, inner_block) in inner.iter().enumerate() {
                    // Tool results hold text, images, search results and
                    // documents, never another tool call or result.
                    if !matches!(
                        inner_block.get("type").and_then(Value::as_str),
                        Some("tool_use" | "tool_result")
                    ) {
                        extract_anthropic_block(inner_block, &format!("{at}/content/{m}"), out);
                    }
                }
            }
            _ => {}
        },
        Some("search_result") => {
            extract_field(block, "title", at, out);
            extract_text_blocks(block.get("content"), &format!("{at}/content"), out);
        }
        Some("document") => {
            extract_field(block, "title", at, out);
            extract_field(block, "context", at, out);
            if let Some(source) = block.get("source") {
                let at = format!("{at}/source");
                match source.get("type").and_then(Value::as_str) {
                    Some("text") => extract_field(source, "data", &at, out),
                    Some("content") => {
                        extract_field(source, "content", &at, out);
                        extract_text_blocks(source.get("content"), &format!("{at}/content"), out);
                    }
                    _ => {}
                }
            }
        }
        _ => {}
    }
}

/// The text of every text block in `blocks`, if it is an array.
fn extract_text_blocks(blocks: Option<&Value>, at: &str, out: &mut Extracted) {
    for (n, block) in blocks
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .enumerate()
    {
        if let Some(text) = text_block(block) {
            out.text(format!("{at}/{n}/text"), text);
        }
    }
}

/// Every string inside `value` (tool-call input), depth first.
fn extract_strings(value: &Value, at: &str, out: &mut Extracted) {
    match value {
        Value::String(s) => out.text(at.to_string(), s),
        Value::Array(items) => {
            for (n, item) in items.iter().enumerate() {
                extract_strings(item, &format!("{at}/{n}"), out);
            }
        }
        Value::Object(map) => {
            for (key, item) in map {
                extract_strings(item, &format!("{at}/{}", escape_pointer(key)), out);
            }
        }
        _ => {}
    }
}

/// Escape an object key for use in a JSON pointer (RFC 6901).
fn escape_pointer(key: &str) -> String {
    key.replace('~', "~0").replace('/', "~1")
}

/// The `text` of a `{"type": "text", "text": ..}` block.
fn text_block(block: &Value) -> Option<&str> {
    if block.get("type").and_then(Value::as_str) != Some("text") {
        return None;
    }
    block.get("text").and_then(Value::as_str)
}

/// What a caller is told about a block. The built-in detectors' reasons name
/// the rule that matched or the model's score, which would help someone
/// rewrite a prompt until it passes, so every block with
/// [`BlockCode::PromptInjection`] or [`BlockCode::Toxicity`], also from a
/// custom stage, gets a fixed sentence. The full reason stays in the log (at
/// `info`) and the audit record. Reasons with any other code are passed on.
///
/// [`BlockCode::PromptInjection`]: guardrail_core::decision::BlockCode::PromptInjection
/// [`BlockCode::Toxicity`]: guardrail_core::decision::BlockCode::Toxicity
pub(crate) fn caller_message<'a>(
    reason: &'a str,
    code: &guardrail_core::decision::BlockCode,
) -> &'a str {
    use guardrail_core::decision::BlockCode;
    match code {
        BlockCode::PromptInjection => "Prompt injection detected.",
        BlockCode::Toxicity => "Toxic content detected.",
        _ => reason,
    }
}

/// Build a JSON error body for a blocked request, matching the OpenAI error
/// envelope shape so client SDKs can parse it without special-casing.
///
/// # Examples
///
/// ```rust
/// use guardrail_proxy::translate::block_response_body;
/// use guardrail_core::decision::BlockCode;
///
/// let body = block_response_body("Prompt injection detected.", &BlockCode::PromptInjection, "req-123");
/// assert_eq!(body["error"]["code"], "prompt_injection");
/// assert_eq!(body["error"]["guardrail_request_id"], "req-123");
/// ```
pub fn block_response_body(
    reason: &str,
    code: &guardrail_core::decision::BlockCode,
    request_id: &str,
) -> Value {
    json!({
        "error": {
            "message": reason,
            "type": "guardrail_block",
            "code": code.as_str(),
            "guardrail_request_id": request_id,
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn openai(body: &[u8]) -> (GuardrailRequest, ScannedBody) {
        parse_body(body, Provider::OpenAI).unwrap()
    }

    fn anthropic(body: &[u8]) -> (GuardrailRequest, ScannedBody) {
        parse_body(body, Provider::Anthropic).unwrap()
    }

    /// Run the default PII redactor over `req` the way the pipeline would,
    /// and write the result back.
    fn redact_and_apply(req: GuardrailRequest, scanned: ScannedBody) -> Value {
        let redactor = guardrail_classifiers::PiiRedactor::default();
        let req = match redactor.redact_request(&req) {
            Some((mutated, _)) => mutated,
            None => req,
        };
        scanned.apply(&req).unwrap()
    }

    #[test]
    fn test_parse_simple_openai_request() {
        let (req, _) = openai(
            br#"{
            "model": "gpt-4o",
            "messages": [
                {"role": "system", "content": "You are helpful."},
                {"role": "user", "content": "Hello!"}
            ],
            "temperature": 0.5
        }"#,
        );
        assert_eq!(req.model, "gpt-4o");
        assert_eq!(req.messages.len(), 2);
        assert_eq!(
            req.messages[1].content,
            MessageContent::Text("Hello!".into())
        );
        assert_eq!(req.extra["temperature"], 0.5);
        assert!(req.extra.get("messages").is_none());
    }

    #[test]
    fn test_parse_errors() {
        for body in [
            &br#"{"messages": []}"#[..],
            br#"{"model": "gpt-4o"}"#,
            b"not json",
            br#"{"model": "gpt-4o", "messages": "not-an-array"}"#,
            br#"{"model": "gpt-4o", "messages": [{"content": "Hi"}]}"#,
            br#"{"model": "gpt-4o", "messages": [{"role": "alien", "content": "Hi"}]}"#,
            br#"{"model": "gpt-4o", "messages": [{"role": "user", "content": 42}]}"#,
        ] {
            assert!(
                parse_body(body, Provider::OpenAI).is_err(),
                "{}",
                String::from_utf8_lossy(body)
            );
        }
    }

    #[test]
    fn test_roles() {
        let (req, _) = openai(
            br#"{"model": "m", "messages": [
                {"role": "system", "content": "a"},
                {"role": "developer", "content": "b"},
                {"role": "user", "content": "c"},
                {"role": "assistant", "content": "d"},
                {"role": "tool", "tool_call_id": "t", "content": "e"},
                {"role": "function", "name": "f", "content": "f"}
            ]}"#,
        );
        let roles: Vec<Role> = req.messages.iter().map(|m| m.role.clone()).collect();
        assert_eq!(
            roles,
            [
                Role::System,
                Role::System,
                Role::User,
                Role::Assistant,
                Role::Tool,
                Role::Tool
            ]
        );
    }

    #[test]
    fn test_message_without_content_is_allowed() {
        let body = br#"{"model": "m", "messages": [{"role": "user"}]}"#;
        let (req, scanned) = openai(body);
        assert_eq!(req.messages[0].content, MessageContent::Text(String::new()));
        let original: Value = serde_json::from_slice(body).unwrap();
        assert_eq!(scanned.apply(&req).unwrap(), original);
    }

    #[test]
    fn test_multipart_text_and_images_are_extracted() {
        let (req, _) = openai(
            br#"{"model": "gpt-4o", "messages": [{"role": "user", "content": [
                {"type": "text", "text": "What's in this image?"},
                {"type": "image_url", "image_url": {"url": "https://example.com/img.png", "detail": "high"}},
                {"type": "input_audio", "input_audio": {"data": "AAAA", "format": "wav"}},
                {"type": "video", "video": "x"}
            ]}]}"#,
        );
        let MessageContent::Parts(parts) = &req.messages[0].content else {
            panic!("expected parts")
        };
        assert_eq!(parts.len(), 2);
        assert_eq!(req.messages[0].content.as_text(), "What's in this image?");
        assert!(
            matches!(&parts[1], ContentPart::ImageUrl { image_url } if image_url.detail.as_deref() == Some("high"))
        );
    }

    #[test]
    fn test_tool_call_arguments_and_refusals_are_scanned() {
        let (req, _) = openai(
            br#"{"model": "m", "messages": [{"role": "assistant", "content": "calling",
                "refusal": "no",
                "tool_calls": [{"id": "c", "type": "function", "function": {"name": "f", "arguments": "{\"q\":1}"}}],
                "function_call": {"name": "g", "arguments": "{\"r\":2}"}
            }]}"#,
        );
        let texts = message_texts(&req.messages[0].content);
        assert_eq!(texts, ["calling", "no", "{\"q\":1}", "{\"r\":2}"]);
    }

    #[test]
    fn test_body_is_returned_unchanged_when_nothing_is_redacted() {
        let body = br#"{
            "model": "gpt-4o",
            "messages": [
                {"role": "user", "name": "alice", "content": "Hi"},
                {"role": "assistant", "content": null, "tool_calls": [
                    {"id": "c1", "type": "function", "function": {"name": "f", "arguments": "{}"}}
                ]},
                {"role": "tool", "tool_call_id": "c1", "content": "ok"}
            ],
            "tools": [{"type": "function", "function": {"name": "f"}}],
            "temperature": 0.7
        }"#;
        let (req, scanned) = openai(body);
        let original: Value = serde_json::from_slice(body).unwrap();
        let out = redact_and_apply(req, scanned);
        assert_eq!(out, original);
        assert!(out.get("stream").is_none(), "no stream key is added");
    }

    #[test]
    fn test_redactions_land_on_their_own_pointers() {
        let (req, scanned) = openai(
            br#"{"model": "m", "messages": [{"role": "assistant", "content": [
                {"type": "text", "text": "a@example.com"},
                {"type": "image_url", "image_url": {"url": "https://example.com/x.png"}},
                {"type": "text", "text": "clean"}
            ], "tool_calls": [{"id": "c", "type": "function",
                "function": {"name": "f", "arguments": "{\"to\":\"b@example.com\"}"}}]}]}"#,
        );
        let out = redact_and_apply(req, scanned);
        let msg = &out["messages"][0];
        assert_eq!(msg["content"][0]["text"], "[EMAIL]");
        assert_eq!(
            msg["content"][1]["image_url"]["url"],
            "https://example.com/x.png"
        );
        assert_eq!(msg["content"][2]["text"], "clean");
        assert_eq!(
            msg["tool_calls"][0]["function"]["arguments"],
            "{\"to\":\"[EMAIL]\"}"
        );
    }

    #[test]
    fn test_anthropic_system_string_is_scanned_and_written_back() {
        let (req, scanned) = anthropic(
            br#"{"model": "m", "system": "mail bob@example.com", "messages": [{"role": "user", "content": "Hi"}]}"#,
        );
        assert_eq!(req.messages.len(), 2);
        assert_eq!(req.messages[0].role, Role::System);
        let out = redact_and_apply(req, scanned);
        assert_eq!(out["system"], "mail [EMAIL]");
        assert_eq!(out["messages"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn test_anthropic_system_blocks_keep_cache_control() {
        let (req, scanned) = anthropic(
            br#"{"model": "m", "system": [
                {"type": "text", "text": "You are a support bot."},
                {"type": "text", "text": "mail bob@example.com", "cache_control": {"type": "ephemeral"}}
            ], "messages": [{"role": "user", "content": "Hi"}]}"#,
        );
        assert!(req.all_text().contains("bob@example.com"));
        let out = redact_and_apply(req, scanned);
        assert_eq!(out["system"][0]["text"], "You are a support bot.");
        assert_eq!(out["system"][1]["text"], "mail [EMAIL]");
        assert_eq!(out["system"][1]["cache_control"]["type"], "ephemeral");
    }

    #[test]
    fn test_anthropic_blocks() {
        let (req, scanned) = anthropic(
            br#"{"model": "m", "messages": [
                {"role": "user", "content": [
                    {"type": "image", "source": {"type": "base64", "media_type": "image/png", "data": "iVBOR"}},
                    {"type": "document", "source": {"type": "text", "media_type": "text/plain", "data": "doc e@example.com"}},
                    {"type": "tool_result", "tool_use_id": "t", "content": "result f@example.com"}
                ]},
                {"role": "assistant", "content": [
                    {"type": "thinking", "thinking": "g@example.com", "signature": "sig"},
                    {"type": "tool_use", "id": "t", "name": "n", "input": {"a/b": ["h@example.com", 3], "c~d": {"e": "x"}}}
                ]}
            ]}"#,
        );
        assert_eq!(
            message_texts(&req.messages[0].content),
            ["doc e@example.com", "result f@example.com"]
        );
        // Thinking is not scanned; tool_use input strings are.
        assert_eq!(
            message_texts(&req.messages[1].content),
            ["h@example.com", "x"]
        );

        let out = redact_and_apply(req, scanned);
        let user = &out["messages"][0]["content"];
        assert_eq!(user[1]["source"]["data"], "doc [EMAIL]");
        assert_eq!(user[2]["content"], "result [EMAIL]");
        let assistant = &out["messages"][1]["content"];
        assert_eq!(assistant[0]["thinking"], "g@example.com");
        assert_eq!(assistant[1]["input"]["a/b"][0], "[EMAIL]");
        assert_eq!(assistant[1]["input"]["a/b"][1], 3);
        assert_eq!(assistant[1]["input"]["c~d"]["e"], "x");
    }

    #[test]
    fn test_apply_refuses_a_request_that_no_longer_lines_up() {
        let (mut req, scanned) = openai(
            br#"{"model": "m", "messages": [{"role": "user", "content": [
                {"type": "text", "text": "a"}, {"type": "text", "text": "b"}
            ]}]}"#,
        );
        req.messages[0].content = MessageContent::Text("ab".into());
        assert!(scanned.clone().apply(&req).is_err());
        req.messages.clear();
        assert!(scanned.apply(&req).is_err());
    }

    #[test]
    fn test_caller_message_leaves_out_rules_and_scores() {
        use guardrail_core::decision::BlockCode;
        for (reason, code, expected) in [
            (
                "Prompt injection detected (rule: (?i)ignore).",
                BlockCode::PromptInjection,
                "Prompt injection detected.",
            ),
            (
                "Toxicity score 0.931 >= threshold 0.900",
                BlockCode::Toxicity,
                "Toxic content detected.",
            ),
            (
                "Not allowed here.",
                BlockCode::PolicyViolation,
                "Not allowed here.",
            ),
            (
                "PII detected: Email",
                BlockCode::Custom("pii_detected".into()),
                "PII detected: Email",
            ),
        ] {
            assert_eq!(caller_message(reason, &code), expected);
        }
    }

    #[test]
    fn test_block_response_body_shape() {
        let body = block_response_body(
            "test reason",
            &guardrail_core::decision::BlockCode::PromptInjection,
            "req-abc",
        );
        assert_eq!(body["error"]["message"], "test reason");
        assert_eq!(body["error"]["code"], "prompt_injection");
        assert_eq!(body["error"]["guardrail_request_id"], "req-abc");
        assert_eq!(body["error"]["type"], "guardrail_block");
    }

    #[test]
    fn test_responses_body() {
        let body = br#"{
            "model": "gpt-4.1",
            "instructions": "Be brief.",
            "input": [
                {"role": "developer", "content": "dev a@example.com"},
                {"type": "message", "role": "user", "content": [
                    {"type": "input_text", "text": "hi b@example.com"},
                    {"type": "input_image", "image_url": "https://example.com/i.png"}
                ]},
                {"type": "reasoning", "id": "rs_1", "summary": []},
                {"type": "function_call", "call_id": "c", "name": "f", "arguments": "{\"to\":\"c@example.com\"}"},
                {"type": "function_call_output", "call_id": "c", "output": "d@example.com"}
            ],
            "store": false
        }"#;
        let (req, scanned) = parse_api_body(body, Api::Responses, Provider::OpenAI, None).unwrap();
        let roles: Vec<Role> = req.messages.iter().map(|m| m.role.clone()).collect();
        assert_eq!(
            roles,
            [
                Role::System,
                Role::System,
                Role::User,
                Role::Assistant,
                Role::Tool
            ]
        );
        let out = redact_and_apply(req, scanned);
        assert_eq!(out["instructions"], "Be brief.");
        assert_eq!(out["input"][0]["content"], "dev [EMAIL]");
        assert_eq!(out["input"][1]["content"][0]["text"], "hi [EMAIL]");
        assert_eq!(
            out["input"][1]["content"][1]["image_url"],
            "https://example.com/i.png"
        );
        assert_eq!(out["input"][2]["type"], "reasoning");
        assert_eq!(out["input"][3]["arguments"], "{\"to\":\"[EMAIL]\"}");
        assert_eq!(out["input"][4]["output"], "[EMAIL]");
        assert_eq!(out["store"], false);
    }

    #[test]
    fn test_responses_tool_items_are_scanned() {
        let body = json!({"model": "m", "input": [
            {"type": "custom_tool_call", "call_id": "a", "name": "n", "input": "to a@example.com"},
            {"type": "custom_tool_call_output", "call_id": "a", "output": "b@example.com"},
            {"type": "custom_tool_call_output", "call_id": "a", "output": [
                {"type": "input_text", "text": "c@example.com"},
                {"type": "input_image", "image_url": "https://example.com/i.png"}
            ]},
            {"type": "mcp_call", "id": "m", "name": "n", "server_label": "s",
             "arguments": "{\"to\":\"d@example.com\"}", "output": "e@example.com"},
            {"type": "mcp_call", "id": "m2", "name": "n", "server_label": "s", "arguments": "{}",
             "output": null, "error": {"type": "mcp_tool_execution_error",
                "content": [{"type": "text", "text": "j@example.com"}]}},
            {"type": "local_shell_call_output", "id": "l", "output": "f@example.com"},
            {"type": "shell_call_output", "call_id": "s", "output": [
                {"stdout": "g@example.com", "stderr": "h@example.com", "outcome": {"type": "exit", "exit_code": 0}}
            ]},
            {"type": "apply_patch_call_output", "call_id": "p", "status": "failed", "output": "i@example.com"}
        ]});
        let (req, scanned) = parse_api_body(
            body.to_string().as_bytes(),
            Api::Responses,
            Provider::OpenAI,
            None,
        )
        .unwrap();
        // The ONNX stages choose the text they score by role.
        let roles: Vec<Role> = req.messages.iter().map(|m| m.role.clone()).collect();
        let mut expected_roles = vec![Role::Assistant];
        expected_roles.resize(8, Role::Tool);
        assert_eq!(roles, expected_roles);
        let out = redact_and_apply(req, scanned);

        let mut expected = body.to_string();
        for name in ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j"] {
            expected = expected.replace(&format!("{name}@example.com"), "[EMAIL]");
        }
        assert_eq!(out, serde_json::from_str::<Value>(&expected).unwrap());
    }

    #[test]
    fn test_anthropic_search_results_and_documents_are_scanned() {
        let search = |n: &str| {
            json!({"type": "search_result", "source": "https://example.com/doc", "title": format!("t{n}@example.com"),
                "content": [{"type": "text", "text": format!("s{n}@example.com")}], "citations": {"enabled": true}})
        };
        let body = json!({"model": "m", "messages": [{"role": "user", "content": [
            search("1"),
            {"type": "tool_result", "tool_use_id": "t", "content": [
                search("2")
            ]},
            {"type": "tool_result", "tool_use_id": "u", "content": [
                {"type": "document", "title": "d3@example.com", "context": "c3@example.com",
                 "source": {"type": "text", "media_type": "text/plain", "data": "x3@example.com"}}
            ]},
            {"type": "document", "source": {"type": "content", "content": [
                {"type": "text", "text": "x4@example.com"}
            ]}},
            {"type": "document", "source": {"type": "content", "content": "x5@example.com"}},
            {"type": "document", "source": {"type": "url", "url": "https://example.com/x.pdf"}}
        ]}]});
        let (req, scanned) = anthropic(body.to_string().as_bytes());
        let out = redact_and_apply(req, scanned);

        let mut expected = body.to_string();
        for name in ["t1", "s1", "t2", "s2", "d3", "c3", "x3", "x4", "x5"] {
            expected = expected.replace(&format!("{name}@example.com"), "[EMAIL]");
        }
        assert_eq!(out, serde_json::from_str::<Value>(&expected).unwrap());
    }

    #[test]
    fn test_model_defaults() {
        let azure = br#"{"messages": [{"role": "user", "content": "hi"}]}"#;
        assert!(parse_body(azure, Provider::Azure).is_err());
        let (req, scanned) =
            parse_api_body(azure, Api::ChatCompletions, Provider::Azure, Some("prod")).unwrap();
        assert_eq!(req.model, "prod");
        assert!(scanned.apply(&req).unwrap().get("model").is_none());

        let (req, _) = parse_api_body(
            br#"{"previous_response_id": "r"}"#,
            Api::Responses,
            Provider::OpenAI,
            None,
        )
        .unwrap();
        assert!(req.messages.is_empty());
    }

    #[test]
    fn test_stream_flag() {
        let (req, _) = openai(br#"{"model": "m", "messages": [], "stream": true}"#);
        assert!(req.stream);
    }
}
