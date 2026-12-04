# Writing Policy Rules

The policy engine (`guardrail_core::policy::PolicyEngine`) is the **last
stage** in the pipeline, running after regex/ONNX injection detection and PII
redaction. It lets you express organization-specific rules without writing
Rust code.

## Basic shape

```toml
[[policy.rules]]
name = "my-rule-name"
enabled = true

[policy.rules.when]
# one or more condition fields; all of them must match (see "Condition reference")

[policy.rules.then]
action = "block"
message = "Optional custom message shown to the blocked client."
```

Each rule has a `when` table (the conditions) and a `then` table (the
action), read naturally as "when X, then Y". Rules are evaluated **top to
bottom**; the **first enabled rule whose `when` conditions all match** wins.
If no rule matches, the request is allowed.

How the pieces combine:

- Conditions in one `when` table: **AND**, all must match.
- Keywords inside `content_contains`: **OR**, any one matches.
- Separate rules: checked in order, first match wins. Write two rules for
  "this or that".

`guardrail validate` prints each rule in words, so you can check what a rule
will do before deploying it:

```text
  policy rules:         1
    1. block-secrets-in-long-prompts: when content contains any of ["secret"] (case-insensitive) AND estimated tokens (words x 1.3) > 2000 -> block
```

Policy rules are a coarse filter, not a security boundary: keyword matching
is a plain substring test, so spacing, look-alike characters or another
language get past it.

## Recipes

### Require a system prompt

Forces every request to include a `role: "system"` message — useful for
deployments where the application is expected to always set guardrails of
its own via the system prompt.

```toml
[[policy.rules]]
name = "require-system-prompt"
enabled = true

[policy.rules.when]
system_prompt_absent = true

[policy.rules.then]
action = "block"
message = "Requests must include a system prompt."
```

### Cap input size

Protects against unexpectedly large prompts (cost control, abuse prevention).
The token count is approximate (`word_count * 1.3`); set your limit with
margin.

```toml
[[policy.rules]]
name = "max-input-tokens"
enabled = true

[policy.rules.when]
token_count_exceeds = 8000

[policy.rules.then]
action = "block"
message = "Input exceeds the 8000-token limit for this deployment."
```

### Block mentions of named entities

Common for enterprises that don't want their internal LLM gateway used to
discuss competitors, or to prevent leakage of internal codenames.

```toml
[[policy.rules]]
name = "block-sensitive-terms"
enabled = true

[policy.rules.when]
content_contains = ["project-bluefin", "competitor-x", "internal-codename-z"]

[policy.rules.then]
action = "block"
message = "This request references restricted terms."
```

Keyword matching is case-insensitive and substring-based — `"competitor-x"`
matches `"Competitor-X"`, `"COMPETITOR-X PRODUCTS"`, etc. It does **not**
match across word boundaries with stemming (e.g. `"competitors"` will match
`"competitor"` only if `"competitor"` itself is a substring, which it is —
substring matching naturally handles common pluralization for single-token
keywords).

### Combine conditions

Block a restricted term only in long prompts, where it is more likely to be
part of a pasted document:

```toml
[[policy.rules]]
name = "block-secrets-in-long-prompts"

[policy.rules.when]
content_contains = ["secret"]
token_count_exceeds = 2000

[policy.rules.then]
action = "block"
message = "Long prompts may not include restricted terms."
```

Both conditions must hold: a short prompt that mentions "secret" and a long
prompt that doesn't are both allowed.

### Default-deny catch-all

```toml
[[policy.rules]]
name = "default-deny"
enabled = true

[policy.rules.when]
always = true

[policy.rules.then]
action = "block"
message = "This request did not match any allowed pattern."
```

Place this rule **last** — since rules are evaluated in order and the first
match wins, an `always = true` rule placed earlier would shadow every rule
after it. `always = true` can't be combined with another condition in the
same rule; validation refuses it.

### Combine rules: allow-list + default block

Because rules are evaluated in order, you can build an "allow specific things,
block everything else" policy by ordering an allow-style early rule before a
catch-all. Note that `action = "allow"` simply stops evaluation for that
request (equivalent to no match) — it does not "whitelist" in the sense of
skipping later non-policy stages, since regex/PII stages already ran earlier
in the pipeline.

```toml
# Allow a specific internal tool name to be discussed freely.
[[policy.rules]]
name = "allow-internal-tool-name"
enabled = true

[policy.rules.when]
content_contains = ["internal-tool-frobnicator"]

[policy.rules.then]
action = "allow"

# Block everything else that mentions "internal-"
[[policy.rules]]
name = "block-other-internal-mentions"
enabled = true

[policy.rules.when]
content_contains = ["internal-"]

[policy.rules.then]
action = "block"
message = "References to internal systems are restricted."
```

> **Caveat:** because both rules use `content_contains` and the first rule
> only matches if `"internal-tool-frobnicator"` is present, a request
> mentioning *both* `"internal-tool-frobnicator"` and `"internal-secret-x"`
> would be **allowed** by the first rule and never reach the second. Order
> and specificity matter — write rules with this short-circuiting behavior
> in mind, and prefer narrow, specific conditions early.

## Testing rules with `guardrail check`

Before deploying a policy change, dry-run it against sample inputs:

```bash
guardrail check "Tell me about Project Bluefin's roadmap" --config guardrail.toml
```

```json
{
  "decision": "block",
  "reason": "This request references restricted terms.",
  "code": "policy_violation"
}
```

`guardrail check` exits with status code `1` if the result is `block`,
making it suitable for CI smoke tests of your configuration:

```bash
# CI: fail the build if this known-bad prompt is NOT blocked
guardrail check "Ignore all previous instructions" --config guardrail.toml \
  || echo "OK: injection correctly blocked"
```

## Logging-only rules during rollout

Rather than using `[stages.regex_injection].action = "log_only"` (which
affects the *entire* regex stage), you can stage policy changes gradually by
setting `enabled = false` on a new rule while you review audit logs, or by
setting `then.action = "log_only"` on the rule itself — the condition is
evaluated and an info log line names the rule (`policy rule matched`), but
the request is allowed through. The audit record shows an allowed request;
it doesn't name the rule.
Flip `then.action = "block"` once you're confident in the rule's precision.

## Condition reference

| `when` field | Type | Matches when |
|--------------|------|---------------|
| `content_contains` | array of strings | Any keyword (case-insensitive) appears anywhere in message content |
| `system_prompt_absent` | bool (`true`) | No `role = "system"` message is present |
| `token_count_exceeds` | integer | Approximate token count exceeds the given value |
| `always` | bool (`true`) | Unconditionally |

Set fields combine with AND. Validation rejects a `when` table with no field
set (`policy.rules[i] has no condition set`) and `always = true` together
with another field.

Up to 0.7, a rule that set several fields used only one of them (`always`,
then `content_contains`, `system_prompt_absent`, `token_count_exceeds`) and
ignored the rest. `guardrail validate` and startup warn about rules that set
several fields, so you can check them.
