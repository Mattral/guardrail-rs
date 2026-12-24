//! PII detection and redaction stage.
//!
//! Detects and replaces personally identifiable information (PII) before
//! it reaches the upstream LLM. Uses compiled regular expressions for zero
//! external dependencies. Names and addresses are not detected; the
//! `onnx-pii` feature is reserved for that and currently has no effect.
//! Measured coverage: `eval/RESULTS-pii.md`.
//!
//! **Performance target:** < 20 µs p99 for inputs up to 4 KB (regex path).

use guardrail_core::{
    decision::Decision,
    error::GuardrailError,
    pipeline::Stage,
    request::{ChatMessage, ContentPart, GuardrailRequest, MessageContent},
};
use regex::{Regex, RegexSet};
use std::borrow::Cow;
use std::ops::Range;

// ── Entity types ─────────────────────────────────────────────────────────────

/// The type of PII entity detected.
#[derive(Debug, Clone, PartialEq, Eq, Hash, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PiiEntityType {
    /// Email address (RFC 5321).
    Email,
    /// Phone number (E.164 / common US formats).
    Phone,
    /// Credit card number (Luhn-validated 13–19 digit sequences).
    CreditCard,
    /// US Social Security Number.
    Ssn,
    /// IPv4 or IPv6 address.
    IpAddress,
    /// API key (OpenAI sk-*, GitHub ghp_*, Bearer tokens, etc.).
    ApiKey,
    /// AWS access key ID.
    AwsKey,
}

impl PiiEntityType {
    /// Return the default replacement string for this entity type.
    pub fn default_replacement(&self) -> &'static str {
        match self {
            PiiEntityType::Email => "[EMAIL]",
            PiiEntityType::Phone => "[PHONE]",
            PiiEntityType::CreditCard => "[CARD]",
            PiiEntityType::Ssn => "[SSN]",
            PiiEntityType::IpAddress => "[IP_ADDRESS]",
            PiiEntityType::ApiKey => "[API_KEY]",
            PiiEntityType::AwsKey => "[AWS_KEY]",
        }
    }
}

// ── Redaction record (for audit log) ─────────────────────────────────────────

/// A single redaction that was applied to a request or response.
///
/// **Offset caveat:** `offset` and `length` are byte positions in the text
/// *as seen by the pattern that matched*, after any earlier patterns in the
/// configured entity list have already been applied. For a single
/// `PiiEntityType`, offsets are accurate against the pre-redaction input for
/// that entity's pass; across entity types, offsets are not directly
/// comparable to a single shared "original text" coordinate space. Consumers
/// that need precise original-text spans should match on `entity_type` and
/// re-scan the original text with that entity's pattern.
#[derive(Debug, Clone, serde::Serialize)]
pub struct RedactionRecord {
    /// The type of entity that was redacted.
    pub entity_type: PiiEntityType,
    /// The byte offset where the match began (see offset caveat above).
    pub offset: usize,
    /// The length (in bytes) of the matched text.
    pub length: usize,
}

// ── Internal pattern entry ────────────────────────────────────────────────────

struct PatternEntry {
    entity_type: PiiEntityType,
    regex: Regex,
    replacement: String,
}

// ── Luhn validation ───────────────────────────────────────────────────────────

/// The parts of `text` that `entry` redacts: each match, or for a pattern
/// with a capture group, the group where it took part (an API key after a
/// phrase naming it), filtered by [`keep_match`].
fn redaction_targets(entry: &PatternEntry, text: &str, validate_luhn: bool) -> Vec<Range<usize>> {
    if entry.entity_type == PiiEntityType::CreditCard {
        return card_targets(&entry.regex, text, validate_luhn);
    }
    let keep = |m: &regex::Match<'_>, group: bool| {
        keep_match(&entry.entity_type, m.as_str(), group)
            && !(entry.entity_type == PiiEntityType::Phone && is_part_of_id(text, m.range()))
    };
    if entry.regex.captures_len() == 1 {
        return entry
            .regex
            .find_iter(text)
            .filter(|m| keep(m, false))
            .map(|m| m.range())
            .collect();
    }
    let mut targets = Vec::new();
    let mut pos = 0;
    while let Some(caps) = entry.regex.captures_at(text, pos) {
        let (m, group) = match caps.iter().skip(1).flatten().next() {
            Some(m) => (m, true),
            None => (caps.get_match(), false),
        };
        // What the pattern takes after the group (the letter after a phone
        // number) can be the start of the next match.
        pos = m.end();
        if keep(&m, group) {
            targets.push(m.range());
        }
    }
    targets
}

/// Card numbers in `text`. The pattern finds runs of digits with single
/// separators; [`cards_in_run`] finds the cards in each.
fn card_targets(pattern: &Regex, text: &str, validate_luhn: bool) -> Vec<Range<usize>> {
    pattern
        .find_iter(text)
        .flat_map(|run| {
            let before = &text[..run.start()];
            let start = (run.start() + digits_in_escape(before)).min(run.end());
            let mut cards = cards_in_run(text, start..run.end(), validate_luhn);
            // `%41` can also be a percent sign and a number.
            if before.ends_with('%') {
                cards.extend(cards_in_run(text, run.range(), validate_luhn));
            }
            merge_overlapping(cards)
        })
        .collect()
}

fn merge_overlapping(mut ranges: Vec<Range<usize>>) -> Vec<Range<usize>> {
    ranges.sort_by_key(|r| (r.start, r.end));
    let mut merged: Vec<Range<usize>> = Vec::new();
    for range in ranges {
        match merged.last_mut() {
            Some(last) if range.start < last.end => last.end = last.end.max(range.end),
            _ => merged.push(range),
        }
    }
    merged
}

/// How many digits after `before` complete a JSON or URL escape: 4 after
/// `\u`, 1 after `\u00a`, 2 after `%`.
fn digits_in_escape(before: &str) -> usize {
    let bytes = before.as_bytes();
    let hex = bytes
        .iter()
        .rev()
        .take(3)
        .take_while(|b| b.is_ascii_hexdigit())
        .count();
    (0..=hex)
        .find_map(|n| match &bytes[..bytes.len() - n] {
            [.., b'\\', b'u'] => Some(4 - n),
            [.., b'%'] if n < 2 => Some(2 - n),
            _ => None,
        })
        .unwrap_or(0)
}

/// Whether `before` ends with a JSON or URL escape: `\n`, `\u00a0`, `%20`.
fn ends_with_escape(before: &str) -> bool {
    let hex = |code: &[u8]| code.iter().all(u8::is_ascii_hexdigit);
    match before.as_bytes() {
        [.., b'%', a, b] => hex(&[*a, *b]),
        [.., b'\\', b'n' | b't' | b'r' | b'b' | b'f'] => true,
        [.., b'\\', b'u', a, b, c, d] => hex(&[*a, *b, *c, *d]),
        _ => false,
    }
}

/// The card numbers in `run`, digits with single separators in `text`.
///
/// Other numbers can stand next to a card number (an expiry date, a
/// reference, a phone number), so the run is searched for:
///
/// 1. numbers written the way cards are ([`card_shaped`]). One in ten wrong
///    ones passes the Luhn check, so where two overlap both are redacted:
///    picking one could leave digits of the real card;
/// 2. up to 19 digits from the start of the run, in any grouping.
///
/// Phone numbers in the run are left to the phone pattern.
fn cards_in_run(text: &str, run: Range<usize>, validate_luhn: bool) -> Vec<Range<usize>> {
    let bytes = text.as_bytes();
    let in_word = |b: u8| b.is_ascii_alphanumeric() || b == b'_';
    let groups = digit_groups(text, run.clone());
    // The start of a word, such as the 12 in `12kg`, is left out of `whole`.
    // Only a number written the way cards are can end there.
    let letter_follows = bytes.get(run.end).is_some_and(|&b| in_word(b));
    let whole = groups.len() - usize::from(letter_follows && !groups.is_empty());
    let before = &text[..run.start];
    let touches_letter =
        !ends_with_escape(before) && before.bytes().next_back().is_some_and(in_word);
    let is_card = |groups: &[Range<usize>]| {
        let is_year = |g: &Range<usize>| {
            g.len() == 4 && (text[g.clone()].starts_with("19") || text[g.clone()].starts_with("20"))
        };
        let digits: usize = groups.iter().map(Range::len).sum();
        (13..=19).contains(&digits)
            && !groups.iter().all(is_year)
            && (!validate_luhn || luhn_valid(&text[span(groups)]))
    };

    // The rest of a word, such as the 12 in `AB12`. Only a number written
    // the way cards are can start there.
    let mut first = usize::from(touches_letter);
    // An IBAN is written in groups of four too.
    let iban = touches_letter
        && groups.first().is_some_and(|g| g.len() == 2)
        && matches!(before.as_bytes(), [rest @ .., b'A'..=b'Z', b'A'..=b'Z']
            if !rest.last().is_some_and(|&b| in_word(b)));
    let plus = before.ends_with('+');
    if plus {
        let digits: usize = groups.iter().map(Range::len).sum();
        if digits <= 15 {
            return Vec::new();
        }
        // +4915122259471
        first = usize::from((5..=15).contains(&groups[0].len()));
    }

    let mut cards: Vec<Range<usize>> = Vec::new();
    if !iban {
        for at in usize::from(plus) * first..groups.len() {
            let shaped = card_shaped(bytes, &groups[at..])
                .map(|len| at..at + len)
                .find(|c| {
                    let number = &groups[c.clone()];
                    is_card(number) && (c.end <= whole || !goes_on_as_id(text, span(number)))
                });
            cards.extend(shaped);
        }
    }
    let phones = phones_in_run(text, &groups, &cards);
    let mut in_phone = vec![false; groups.len()];
    for at in phones.iter().cloned().flatten() {
        in_phone[at] = true;
    }
    cards.retain(|c| !in_phone[c.clone()].contains(&true));
    if !validate_luhn {
        // Every number passes, so overlaps say nothing.
        let mut end = 0;
        cards.retain(|c| {
            let keep = c.start >= end;
            if keep {
                end = c.end;
            }
            keep
        });
    }

    // Numbers in any grouping: from the start of a part between two phone
    // numbers, also over the cards found so far, or else around those.
    let phone_like = |window: &Range<usize>| {
        let starts_like_one = plus || text[groups[window.start].clone()].starts_with('0');
        window.end < groups.len() && starts_like_one
    };
    let mut in_card = vec![false; groups.len()];
    for at in cards.iter().cloned().flatten() {
        in_card[at] = true;
    }
    let next_phone = next_set(&in_phone);
    let next_card = next_set(&in_card);
    let mut start = first;
    while start < whole {
        let part_end = next_phone[start].min(whole);
        let free_end = next_card[start].min(part_end);
        let part = longest_prefix(&groups[start..part_end]);
        let free = longest_prefix(&groups[start..free_end]);
        let mut found = false;
        for len in [part, free] {
            let window = start..start + len;
            if !found && len > 0 && !phone_like(&window) && is_card(&groups[window.clone()]) {
                start = window.end;
                cards.push(window);
                found = true;
            }
        }
        if !found {
            start = if free > 0 { start + free } else { free_end + 1 };
        }
    }

    let cards = cards.into_iter().map(|c| span(&groups[c])).collect();
    merge_overlapping(cards)
}

/// For each position, that of the next `true` from there on, or the length.
fn next_set(flags: &[bool]) -> Vec<usize> {
    let mut next = vec![flags.len(); flags.len()];
    let mut seen = flags.len();
    for (at, &flag) in flags.iter().enumerate().rev() {
        if flag {
            seen = at;
        }
        next[at] = seen;
    }
    next
}

/// The runs of digits in `range` of `text`.
fn digit_groups(text: &str, range: Range<usize>) -> Vec<Range<usize>> {
    let mut groups = Vec::new();
    let mut start = range.start;
    for group in text[range].split([' ', '-']) {
        if !group.is_empty() {
            groups.push(start..start + group.len());
        }
        start += group.len() + 1;
    }
    groups
}

/// From the start of the first group to the end of the last.
fn span(groups: &[Range<usize>]) -> Range<usize> {
    match groups {
        [first, .., last] => first.start..last.end,
        [only] => only.clone(),
        [] => 0..0,
    }
}

/// How many of `groups` make up 13 to 19 digits, as many as possible. If
/// there are fewer digits, 0; a longer single group counts as 1 to skip it.
fn longest_prefix(groups: &[Range<usize>]) -> usize {
    let mut digits = 0;
    let mut len = 0;
    for (i, group) in groups.iter().enumerate() {
        digits += group.len();
        if digits > 19 {
            return len.max(1);
        }
        if digits >= 13 {
            len = i + 1;
        }
    }
    len
}

/// How many groups the number at the start of `groups` has, for each way
/// cards are written that fits: 13 to 19 digits together, or 4-4-4-4-3,
/// 4-4-4-4, 4-6-5, 4-6-4, 4-4-4-2 or 6-10. Payment cards start with 2 to 6.
fn card_shaped<'a>(
    bytes: &'a [u8],
    groups: &'a [Range<usize>],
) -> impl Iterator<Item = usize> + 'a {
    const SHAPES: [&[usize]; 6] = [
        &[4, 4, 4, 4, 3],
        &[4, 4, 4, 4],
        &[4, 6, 5],
        &[4, 6, 4],
        &[4, 4, 4, 2],
        &[6, 10],
    ];
    let starts = groups
        .first()
        .is_some_and(|g| matches!(bytes[g.start], b'2'..=b'6'));
    let together = starts && (13..=19).contains(&groups[0].len());
    let grouped = SHAPES.iter().filter(move |shape| {
        starts
            && groups.len() >= shape.len()
            && shape.iter().zip(groups).all(|(&len, g)| g.len() == len)
    });
    together
        .then_some(1)
        .into_iter()
        .chain(grouped.map(|shape| shape.len()))
}

fn one_separator(bytes: &[u8], groups: &[Range<usize>]) -> bool {
    groups
        .windows(2)
        .all(|w| bytes[w[0].end] == bytes[groups[0].end])
}

/// Phone numbers in a run of digit groups: ten digits together, 3-3-4 with
/// one kind of separator, or the end of `(555) 867-5309`. A card number
/// that the last four digits could belong to wins if it goes on with the
/// same separator, or if the phone number has spaces and the card number one
/// kind of separator (`101 250 4111-1111-1111-1111`).
fn phones_in_run(text: &str, groups: &[Range<usize>], cards: &[Range<usize>]) -> Vec<Range<usize>> {
    let bytes = text.as_bytes();
    let mut starts_evenly_spaced_card = vec![false; groups.len()];
    let mut starts_card = vec![false; groups.len()];
    let mut inside_card = vec![false; groups.len()];
    for card in cards {
        starts_card[card.start] = true;
        starts_evenly_spaced_card[card.start] = one_separator(bytes, &groups[card.clone()]);
        inside_card[card.start + 1..card.end].fill(true);
    }
    let mut phones = Vec::new();
    let lens: Vec<usize> = groups.iter().map(Range::len).collect();
    let mut at = 0;
    if let [3, 4, ..] = lens[..] {
        let before = &bytes[..groups[0].start];
        let before = before.strip_suffix(b" ").unwrap_or(before);
        if matches!(before, [.., b'0'..=b'9', b'0'..=b'9', b'0'..=b'9', b')']) {
            phones.push(0..2);
            at = 2;
        }
    }
    while at < groups.len() {
        let len = match lens[at..] {
            [10, ..] if !inside_card[at] => 1,
            [3, 3, 4, ..] if one_separator(bytes, &groups[at..at + 3]) => {
                let goes_on = groups.len() > at + 3 && one_separator(bytes, &groups[at..at + 4]);
                let spaced = bytes[groups[at].end] == b' ';
                let in_card = inside_card[at]
                    || (goes_on && starts_card[at + 2])
                    || (spaced && starts_evenly_spaced_card[at + 2]);
                if in_card {
                    0
                } else {
                    3
                }
            }
            _ => 0,
        };
        if len > 0 {
            phones.push(at..at + len);
        }
        at += len.max(1);
    }
    phones
}

/// Whether the digits at `range`, with a letter right after them, are the
/// start or the middle of a hex string. Letters and nothing else after them
/// are a word stuck to the number, also if they could be hex (`CAD`).
fn goes_on_as_id(text: &str, range: Range<usize>) -> bool {
    let bytes = text.as_bytes();
    let starts_word = range.start == 0
        || !bytes[range.start - 1].is_ascii_alphanumeric()
        || ends_with_escape(&text[..range.start]);
    let only_letters_follow = bytes[range.end..]
        .iter()
        .take(ID_REACH)
        .take_while(|b| b.is_ascii_alphanumeric())
        .all(u8::is_ascii_alphabetic);
    !(starts_word && only_letters_follow) && is_part_of_id(text, range)
}

/// How far to look each way for the rest of an ID. The rest of a longer word
/// doesn't matter, and looking at all of it for every match in it would be
/// quadratic.
const ID_REACH: usize = 64;

/// Whether the digits at `range`, if written without separators, belong to a
/// longer ID: a hex string of 12 or more characters around them, or one or
/// two letters right before eleven digits (`"L28492017456"`).
fn is_part_of_id(text: &str, range: Range<usize>) -> bool {
    let bytes = text.as_bytes();
    let digits = &bytes[range.clone()];
    if !digits.iter().all(u8::is_ascii_digit) {
        return false;
    }
    let in_word = |b: &&u8| b.is_ascii_alphanumeric();
    let before = &text[..range.start];
    let left = if ends_with_escape(before) {
        0
    } else {
        let near = before.as_bytes().iter().rev().take(ID_REACH);
        near.take_while(in_word).count()
    };
    let near = bytes[range.end..].iter().take(ID_REACH);
    let right = near.take_while(in_word).count();
    if (1..=2).contains(&left) && digits.len() == 11 && !matches!(digits[0], b'0' | b'1') {
        return true;
    }
    let word = &bytes[range.start - left..range.end + right];
    let word = word
        .strip_prefix(b"0x")
        .or_else(|| word.strip_prefix(b"0X"))
        .unwrap_or(word);
    word.len() >= 12
        && word.iter().all(u8::is_ascii_hexdigit)
        && word.iter().any(u8::is_ascii_alphabetic)
}

/// Whether a match of `entity`'s pattern is redacted. The patterns alone
/// over-match in a few known ways, filtered here: clock times are not IP
/// addresses, phone matches must be plausible numbers, and a token after a
/// phrase naming a key must mix letters and digits. Card numbers have their
/// own check ([`card_targets`]).
fn keep_match(entity: &PiiEntityType, matched: &str, after_key_phrase: bool) -> bool {
    match entity {
        PiiEntityType::ApiKey if after_key_phrase => {
            matched.bytes().any(|b| b.is_ascii_digit())
                && matched.bytes().any(|b| b.is_ascii_alphabetic())
        }
        PiiEntityType::IpAddress => !is_clock_time(matched),
        PiiEntityType::Phone => phone_match_is_plausible(matched),
        _ => true,
    }
}

/// Whether a phone-pattern match is kept. The international and national
/// alternatives (starting with `+`, `0` or `(0`) need 9 to 15 digits, the range of
/// real numbers with their prefixes; and an SSN-shaped value
/// (`123-45-6789`) is left for the SSN pattern.
///
/// Ten digits together starting with 1 are not a North American number (area
/// codes start with 2 to 9); Unix timestamps look like that until 2033.
fn phone_match_is_plausible(s: &str) -> bool {
    if s.len() == 10 && s.starts_with('1') && s.bytes().all(|b| b.is_ascii_digit()) {
        return false;
    }
    let digits = s.bytes().filter(u8::is_ascii_digit).count();
    let start = s.trim_start_matches('(');
    if (start.starts_with('+') || start.starts_with('0')) && !(9..=15).contains(&digits) {
        return false;
    }
    let groups: Vec<&str> = s.split('-').collect();
    let ssn_shaped = groups.len() == 3
        && groups.iter().map(|g| g.len()).eq([3, 2, 4])
        && s.bytes().all(|b| b == b'-' || b.is_ascii_digit());
    !ssn_shaped
}

/// A clock time such as `18:22:45`: three groups of one or two decimal
/// digits. The IPv6 part of the IP-address pattern would otherwise match it,
/// and no IPv6 address is written that way.
fn is_clock_time(s: &str) -> bool {
    let groups: Vec<&str> = s.split(':').collect();
    groups.len() == 3
        && groups
            .iter()
            .all(|g| (1..=2).contains(&g.len()) && g.bytes().all(|b| b.is_ascii_digit()))
}

/// Validates a digit string using the Luhn algorithm.
///
/// Returns `true` if the number passes the Luhn check.
fn luhn_valid(digits: &str) -> bool {
    let digits: Vec<u32> = digits
        .chars()
        .filter(|c| c.is_ascii_digit())
        .filter_map(|c| c.to_digit(10))
        .collect();

    if digits.len() < 13 || digits.len() > 19 {
        return false;
    }

    let sum: u32 = digits
        .iter()
        .rev()
        .enumerate()
        .map(|(i, &d)| {
            if i % 2 == 1 {
                let doubled = d * 2;
                if doubled > 9 {
                    doubled - 9
                } else {
                    doubled
                }
            } else {
                d
            }
        })
        .sum();

    sum.is_multiple_of(10)
}

// ── PiiRedactor ───────────────────────────────────────────────────────────────

/// What [`PiiRedactor`]'s [`Stage::evaluate`] does when it finds PII.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PiiAction {
    /// Replace the PII and forward the sanitized request (the default).
    #[default]
    Redact,
    /// Reject the request with block code [`PII_BLOCK_CODE`].
    Block,
    /// Log what was found and forward the request unchanged.
    LogOnly,
}

/// Block code used when [`PiiAction::Block`] rejects a request.
pub const PII_BLOCK_CODE: &str = "pii_detected";

/// Detects and replaces PII in request messages before forwarding upstream.
///
/// By default ([`PiiAction::Redact`]) returns [`Decision::Allow`] if no PII
/// is found, or [`Decision::Redact`] with a sanitized request copy if PII
/// was replaced. [`PiiRedactor::with_action`] can make it block or only log
/// instead.
///
/// # Examples
///
/// ```rust
/// use guardrail_classifiers::PiiRedactor;
/// use guardrail_core::{Stage, Decision};
/// use guardrail_core::test_helpers::pii_request;
///
/// # tokio_test::block_on(async {
/// let redactor = PiiRedactor::default();
/// let req = pii_request();
/// let d = redactor.evaluate(&req).await.unwrap();
/// assert!(matches!(d, Decision::Redact { .. }));
/// # });
/// ```
pub struct PiiRedactor {
    patterns: Vec<PatternEntry>,
    /// All of `patterns` in one set, index-aligned, used to skip patterns
    /// that can't match the current text with one combined scan.
    set: RegexSet,
    /// What `evaluate` does when PII is found.
    action: PiiAction,
    /// Whether to apply Luhn validation to candidate credit card numbers.
    validate_luhn: bool,
}

/// `entities` with [`PiiEntityType::CreditCard`] moved in front of
/// [`PiiEntityType::Phone`] if it came after it.
fn cards_before_phones(mut entities: Vec<PiiEntityType>) -> Vec<PiiEntityType> {
    let phone = entities.iter().position(|e| *e == PiiEntityType::Phone);
    let card = entities
        .iter()
        .position(|e| *e == PiiEntityType::CreditCard);
    if let (Some(phone), Some(card)) = (phone, card) {
        if phone < card {
            let card = entities.remove(card);
            entities.insert(phone, card);
        }
    }
    entities
}

impl std::fmt::Debug for PiiRedactor {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PiiRedactor")
            .field("num_patterns", &self.patterns.len())
            .field("validate_luhn", &self.validate_luhn)
            .finish()
    }
}

impl Default for PiiRedactor {
    /// Build a redactor with all default entity patterns enabled.
    ///
    /// # Panics
    ///
    /// Panics if any bundled regex fails to compile — this is a compile-time
    /// invariant validated by the test suite.
    fn default() -> Self {
        Self::new(
            vec![
                PiiEntityType::Email,
                PiiEntityType::CreditCard,
                PiiEntityType::Phone,
                PiiEntityType::Ssn,
                PiiEntityType::IpAddress,
                PiiEntityType::ApiKey,
                PiiEntityType::AwsKey,
            ],
            true,
        )
        .expect("default PII patterns must compile without error")
    }
}

impl PiiRedactor {
    /// Build a redactor for a specific set of entity types.
    ///
    /// Patterns run in the order given, except that card numbers are always
    /// matched before phone numbers: the first ten digits of a card number
    /// also look like a phone number, and the rest would be left in place.
    ///
    /// # Errors
    ///
    /// Returns [`GuardrailError::Regex`] if a pattern fails to compile.
    pub fn new(entities: Vec<PiiEntityType>, validate_luhn: bool) -> Result<Self, GuardrailError> {
        let mut patterns = Vec::with_capacity(entities.len());
        for entity in cards_before_phones(entities) {
            let pattern_str = entity_pattern(&entity);
            let regex = Regex::new(pattern_str)?;
            let replacement = entity.default_replacement().to_string();
            patterns.push(PatternEntry {
                entity_type: entity,
                regex,
                replacement,
            });
        }
        let set = RegexSet::new(patterns.iter().map(|p| p.regex.as_str()))?;
        Ok(Self {
            patterns,
            set,
            action: PiiAction::Redact,
            validate_luhn,
        })
    }

    /// Use `replacement` instead of the default token (e.g. `[EMAIL]`) for
    /// `entity`. Has no effect if `entity` isn't one of this redactor's
    /// entity types.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use guardrail_classifiers::{PiiEntityType, PiiRedactor};
    ///
    /// let r = PiiRedactor::default().with_replacement(PiiEntityType::Email, "<email>");
    /// assert_eq!(r.redact_text("mail a@b.co"), "mail <email>");
    /// ```
    #[must_use]
    pub fn with_replacement(
        mut self,
        entity: PiiEntityType,
        replacement: impl Into<String>,
    ) -> Self {
        let replacement = replacement.into();
        for p in self.patterns.iter_mut().filter(|p| p.entity_type == entity) {
            p.replacement.clone_from(&replacement);
        }
        self
    }

    /// Byte spans of every match of every pattern in `text`, before any
    /// replacement and without Luhn filtering. Used by the streaming
    /// redactor to avoid splitting a possible match.
    pub(crate) fn raw_matches<'t>(
        &'t self,
        text: &'t str,
    ) -> impl Iterator<Item = (usize, usize)> + 't {
        let candidates = self.set.matches(text);
        self.patterns
            .iter()
            .enumerate()
            .filter(move |(i, _)| candidates.matched(*i))
            .flat_map(move |(_, p)| p.regex.find_iter(text).map(|m| (m.start(), m.end())))
    }

    /// Set what [`Stage::evaluate`] does when PII is found. Default:
    /// [`PiiAction::Redact`]. The `redact_*` methods always redact.
    #[must_use]
    pub fn with_action(mut self, action: PiiAction) -> Self {
        self.action = action;
        self
    }

    /// Redact PII in a plain text string, returning the sanitized text.
    ///
    /// This is the core operation; [`PiiRedactor::redact_request`] and
    /// [`PiiRedactor::redact_response_text`] call this for each piece of text.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use guardrail_classifiers::PiiRedactor;
    ///
    /// let redactor = PiiRedactor::default();
    /// let out = redactor.redact_text("Email me at user@example.com");
    /// assert!(out.contains("[EMAIL]"));
    /// assert!(!out.contains("user@example.com"));
    /// ```
    pub fn redact_text(&self, input: &str) -> String {
        self.redact_text_with_records(input).0
    }

    /// Redact PII in a plain text string, returning both the sanitized text
    /// and a list of [`RedactionRecord`]s describing what was found (entity
    /// type, byte offset, and length in the **original** text).
    ///
    /// If no PII is found, the returned `Vec` is empty and the returned
    /// string equals `input`.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use guardrail_classifiers::{PiiRedactor, PiiEntityType};
    ///
    /// let redactor = PiiRedactor::default();
    /// let (out, records) = redactor.redact_text_with_records("Email me at user@example.com");
    /// assert!(out.contains("[EMAIL]"));
    /// assert_eq!(records.len(), 1);
    /// assert_eq!(records[0].entity_type, PiiEntityType::Email);
    /// ```
    pub fn redact_text_with_records(&self, input: &str) -> (String, Vec<RedactionRecord>) {
        let mut text = Cow::Borrowed(input);
        let mut records = Vec::new();
        // Which patterns match the current text, from one combined scan.
        // Recomputed only after a pass actually changes the text, because a
        // replacement can create or destroy a later pattern's match (e.g. a
        // word boundary next to "[EMAIL]").
        let mut candidates: Option<regex::SetMatches> = None;

        // Patterns run in order, each on the output of the previous one, so
        // e.g. the phone pattern never sees digits that were part of an
        // email. Offsets are therefore relative to the text as that pattern
        // saw it; see `RedactionRecord`.
        for (i, entry) in self.patterns.iter().enumerate() {
            if !candidates
                .get_or_insert_with(|| self.set.matches(&text))
                .matched(i)
            {
                continue;
            }

            let mut out = String::new();
            let mut last = 0;
            let mut changed = false;
            for m in redaction_targets(entry, &text, self.validate_luhn) {
                records.push(RedactionRecord {
                    entity_type: entry.entity_type.clone(),
                    offset: m.start,
                    length: m.len(),
                });
                if !changed {
                    out.reserve(text.len());
                    changed = true;
                }
                out.push_str(&text[last..m.start]);
                out.push_str(&entry.replacement);
                last = m.end;
            }
            if changed {
                out.push_str(&text[last..]);
                text = Cow::Owned(out);
                candidates = None;
            }
        }

        (text.into_owned(), records)
    }

    /// Redact PII in all messages of a request.
    ///
    /// Returns the sanitized request and a list of redaction records for the
    /// audit log. Returns `None` if no PII was found.
    pub fn redact_request(
        &self,
        req: &GuardrailRequest,
    ) -> Option<(GuardrailRequest, Vec<RedactionRecord>)> {
        let mut any_changed = false;
        let mut all_records = Vec::new();

        let new_messages: Vec<ChatMessage> = req
            .messages
            .iter()
            .map(|msg| {
                // Redact each text part in place, so multi-part content keeps
                // its shape (image parts, part order) after redaction.
                let mut redact = |text: &str| -> Option<String> {
                    let (redacted, records) = self.redact_text_with_records(text);
                    if records.is_empty() {
                        return None;
                    }
                    any_changed = true;
                    all_records.extend(records);
                    Some(redacted)
                };
                let content = match &msg.content {
                    MessageContent::Text(text) => match redact(text) {
                        Some(redacted) => MessageContent::Text(redacted),
                        None => return msg.clone(),
                    },
                    MessageContent::Parts(parts) => MessageContent::Parts(
                        parts
                            .iter()
                            .map(|part| match part {
                                ContentPart::Text { text } => ContentPart::Text {
                                    text: redact(text).unwrap_or_else(|| text.clone()),
                                },
                                other => other.clone(),
                            })
                            .collect(),
                    ),
                };
                ChatMessage {
                    role: msg.role.clone(),
                    content,
                }
            })
            .collect();

        if !any_changed {
            return None;
        }

        let mut mutated = req.clone();
        mutated.messages = new_messages;
        Some((mutated, all_records))
    }

    /// Redact PII in a single block of free-form text (e.g. an LLM response).
    ///
    /// This is the response-side counterpart to [`PiiRedactor::redact_request`].
    /// Use it to sanitize assistant-generated content before returning it to
    /// the caller, so that PII the model echoes back (or hallucinates) from
    /// its training data or tool outputs never reaches the client unredacted.
    ///
    /// Returns `None` if no PII was found.
    ///
    /// # Examples
    ///
    /// ```rust
    /// use guardrail_classifiers::PiiRedactor;
    ///
    /// let redactor = PiiRedactor::default();
    ///
    /// let (sanitized, records) = redactor
    ///     .redact_response_text("Sure, you can reach support at help@example.com.")
    ///     .unwrap();
    /// assert!(sanitized.contains("[EMAIL]"));
    /// assert_eq!(records.len(), 1);
    ///
    /// assert!(redactor.redact_response_text("Nothing sensitive here.").is_none());
    /// ```
    pub fn redact_response_text(&self, text: &str) -> Option<(String, Vec<RedactionRecord>)> {
        let (redacted, records) = self.redact_text_with_records(text);
        if records.is_empty() {
            None
        } else {
            Some((redacted, records))
        }
    }
}

#[async_trait::async_trait]
impl Stage for PiiRedactor {
    fn name(&self) -> &'static str {
        "pii_redactor"
    }

    async fn evaluate(&self, req: &GuardrailRequest) -> Result<Decision, GuardrailError> {
        match self.redact_request(req) {
            None => Ok(Decision::Allow),
            Some((mutated, records)) => {
                let entity_summary: Vec<String> = records
                    .iter()
                    .map(|r| format!("{:?}", r.entity_type))
                    .collect::<std::collections::HashSet<_>>()
                    .into_iter()
                    .collect();

                match self.action {
                    PiiAction::Redact => {
                        tracing::info!(
                            entities = ?entity_summary,
                            num_redactions = records.len(),
                            "PII redacted from request"
                        );
                        Ok(Decision::Redact {
                            reason: format!(
                                "PII detected and redacted: {}",
                                entity_summary.join(", ")
                            ),
                            mutated,
                            entities: entity_summary,
                        })
                    }
                    PiiAction::Block => {
                        // Entity types only: this reason goes back to the
                        // caller and must never echo the matched values.
                        tracing::info!(entities = ?entity_summary, "request blocked: PII detected");
                        Ok(Decision::Block {
                            reason: format!("PII detected: {}", entity_summary.join(", ")),
                            code: guardrail_core::decision::BlockCode::Custom(
                                PII_BLOCK_CODE.into(),
                            ),
                        })
                    }
                    PiiAction::LogOnly => {
                        tracing::warn!(
                            entities = ?entity_summary,
                            num_matches = records.len(),
                            "PII detected (log_only: request forwarded unchanged)"
                        );
                        Ok(Decision::Allow)
                    }
                }
            }
        }
    }
}

// ── Regex patterns ────────────────────────────────────────────────────────────

fn entity_pattern(entity: &PiiEntityType) -> &'static str {
    // Word boundaries are ASCII (`(?-u:\b)`), and so are the digits in the
    // patterns that use them. With a Unicode `\b`, the regex crate can't use
    // its DFA on text with any non-ASCII character in it, and scans about
    // 100 times slower.
    match entity {
        PiiEntityType::Email => r"[a-zA-Z0-9._%+\-]+@[a-zA-Z0-9.\-]+\.[a-zA-Z]{2,}",
        PiiEntityType::Phone => {
            // At each position the first kind that matches wins, so a North
            // American number is never lost to a longer match that the
            // digit check then drops:
            // - North American: +1-555-867-5309, (555) 867-5309,
            //   555.867.5309, 5558675309, 555-867-5309x42, also after a
            //   trunk 0 (0171 1234567);
            // - national with a trunk 0: 0161 457 8932, 02-627-4865,
            //   (030) 12345678, 033201 45678, 015112345678; also with the
            //   prefix 00 (0033612345678);
            // - eleven digits together as Russian (89161234567) and
            //   Brazilian (21987654321) mobile numbers are written;
            // - international, with a country code: +7 495 728-5438,
            //   +962 79 856 4321, and with the + escaped, as in URLs
            //   (%2B447911123456) and JSON (\u002B).
            // All but a plain + are never part of a longer run of digits,
            // but letters may touch them: text copied from a page runs
            // words together, and tool-call arguments are scanned as JSON
            // text, where a line break is `\n`. The capture groups leave
            // out the neighbours. `phone_match_is_plausible` and
            // `is_part_of_id` drop what is not a phone number.
            r"(?:(?-u:\b{start-half})|[A-Za-z_]|\\u[0-9a-fA-F]{4}|%[0-9a-fA-F]{2})((?:(?:\+?1[\s\-.]?)?\(?|\(?0)\d{3}\)?[\s\-.]?\d{3}[\s\-.]?\d{4}(?:(?i:x|ext\.?)[0-9]{1,6})?|\(?0[0-9]{1,5}\)?(?:[ .\-][0-9]{2,8}){1,3}|\(0[0-9]{1,5}\)[0-9]{5,8}|0[0-9]{9,13}|8[3-9][0-9]{9}|[1-9][1-9]9[0-9]{8})(?:(?-u:\b{end-half})|[A-Za-z_])|\+[0-9]{1,3}(?:[ .\-]?\(?[0-9]{1,5}\)?){2,6}|(?:%2[Bb]|\\u002[Bb])([0-9](?:[ .\-]?[0-9]){8,14})(?:(?-u:\b{end-half})|[A-Za-z_])"
        }
        PiiEntityType::CreditCard => {
            // A run of 13 or more digits with single spaces or hyphens;
            // `cards_in_run` finds the card numbers in it.
            r"[0-9](?:[ \-]?[0-9]){12,}"
        }
        PiiEntityType::Ssn => r"(?-u:\b)[0-9]{3}[-\s][0-9]{2}[-\s][0-9]{4}(?-u:\b)",
        PiiEntityType::IpAddress => {
            // IPv4 + simplified IPv6
            r"(?-u:\b)(?:(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)\.){3}(?:25[0-5]|2[0-4][0-9]|[01]?[0-9][0-9]?)(?-u:\b)|(?-u:\b)(?:[0-9a-fA-F]{1,4}:){2,7}[0-9a-fA-F]{1,4}(?-u:\b)"
        }
        PiiEntityType::ApiKey => {
            // Two kinds of match:
            // - a key with a known prefix, replaced whole: OpenAI sk-...,
            //   Anthropic sk-ant-..., GitHub ghp_/gho_/ghs_, Bearer tokens;
            // - any token of 16+ characters right after a phrase naming a
            //   key or secret ("API key", "api_key=", "access token:",
            //   "client secret is"). Only the token (capture group 1) is
            //   replaced, and only if it mixes letters and digits
            //   (`keep_match`), so ordinary words after the phrase are left.
            r#"(?:sk-[a-zA-Z0-9\-_]{20,}|sk-ant-[a-zA-Z0-9\-_]{20,}|ghp_[a-zA-Z0-9]{30,40}|gho_[a-zA-Z0-9]{30,40}|ghs_[a-zA-Z0-9]{30,40}|Bearer\s+[a-zA-Z0-9\-._~+/]{20,})|(?i:api[ _\-]?keys?|access[ _\-]?tokens?|auth(?:entication)?[ _\-]?tokens?|secret[ _\-]?keys?|client[ _\-]?secrets?)(?:\s+(?:is|was|=|:))?\s*[:=]?\s*["'`(]?([A-Za-z0-9][A-Za-z0-9_\-.]{15,})"#
        }
        PiiEntityType::AwsKey => r"(?-u:\b)AKIA[A-Z0-9]{16}(?-u:\b)",
    }
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;
    use guardrail_core::test_helpers::{clean_request, pii_request};
    use rstest::rstest;

    #[rstest]
    #[case("Call +7 495 728-5438 now", "Call [PHONE] now")]
    #[case("Mobile: +962 79 856 4321.", "Mobile: [PHONE].")]
    #[case("Tel +33 3 21 45 72 89", "Tel [PHONE]")]
    #[case("Ring 0161 457 8932 please", "Ring [PHONE] please")]
    #[case("Office 02-627-4865", "Office [PHONE]")]
    #[case("Call (555) 867-5309", "Call [PHONE]")]
    #[case("Call 5558675309", "Call [PHONE]")]
    #[case("Call 15558675309", "Call [PHONE]")]
    #[case("Tel:+1-555-867-5309.", "Tel:[PHONE].")]
    #[case("Call 555-867-5309x42", "Call [PHONE]")]
    #[case("Call 555-867-5309X42", "Call [PHONE]")]
    #[case("Call 555-867-5309ext42", "Call [PHONE]")]
    #[case("Call 555-867-5309ext.42", "Call [PHONE]")]
    #[case("Call 555-867-5309ext 42", "Call [PHONE]ext 42")]
    #[case("0301-8765432", "[PHONE]")]
    #[case("0171 1234567", "[PHONE]")]
    #[case("(0161) 496 0000", "[PHONE]")]
    #[case("030 12345678", "[PHONE]")]
    #[case("07911123456", "[PHONE]")]
    #[case("081234567890", "[PHONE]")]
    #[case("Mobil: 015112345678", "Mobil: [PHONE]")]
    #[case("0033612345678", "[PHONE]")]
    #[case("89161234567", "[PHONE]")]
    #[case("21987654321", "[PHONE]")]
    #[case("tel21987654321", "tel[PHONE]")]
    #[case("Tel (030) 12345678", "Tel [PHONE]")]
    #[case("Tel (030)12345678", "Tel [PHONE]")]
    #[case("033201 45678", "[PHONE]")]
    #[case("030 123 45678", "[PHONE]")]
    #[case("Tel 012-345 67890", "Tel [PHONE]")]
    #[case("From=%2B447911123456", "From=%2B[PHONE]")]
    #[case("1.1.1.1 0161 457 8932", "1.1.1.1 [PHONE]")]
    #[case("c5558675309", "c[PHONE]")]
    #[case(r"a\n89161234567", r"a\n[PHONE]")]
    #[case(r#"{"to":"\u002B447911123456"}"#, r#"{"to":"\u002B[PHONE]"}"#)]
    #[case(r"a\n030 12345678", r"a\n[PHONE]")]
    #[case("Tel02-627-4865Fax", "Tel[PHONE]Fax")]
    #[case("Phone555-867-5309Email", "Phone[PHONE]Email")]
    #[case("Phone: (555) 867-5309Address: 1", "Phone: [PHONE]Address: 1")]
    #[case("Mobile5558675309", "Mobile[PHONE]")]
    #[case("_555-867-5309_", "_[PHONE]_")]
    #[case("phone_5558675309", "phone_[PHONE]")]
    #[case("5558675309_5551044567", "[PHONE]_[PHONE]")]
    #[case("To=%2B15558675309", "To=%2B[PHONE]")]
    #[case("q=call%20555-867-5309", "q=call%20[PHONE]")]
    #[case(r"a\f5558675309", r"a\f[PHONE]")]
    #[case("tel5558675309", "tel[PHONE]")]
    #[case(r"Call:\n555-867-5309\nThanks", r"Call:\n[PHONE]\nThanks")]
    #[case(r"a\t(555) 867-5309", r"a\t[PHONE]")]
    #[case(r"a\u00a05558675309", r"a\u00a0[PHONE]")]
    #[case("Call ٥٥٥-٨٦٧-٥٣٠٩", "Call [PHONE]")]
    #[case("Tel 0321456789", "Tel [PHONE]")]
    #[case("電話5558675309です", "電話[PHONE]です")]
    fn test_phone_formats_redacted(#[case] text: &str, #[case] expected: &str) {
        let r = PiiRedactor::new(vec![PiiEntityType::Phone], true).unwrap();
        assert_eq!(r.redact_text(text), expected);
    }

    #[rstest]
    #[case(r#"{"created_after": 1734567890}"#)]
    #[case(r#"{"created_after_ms": 1734567890123}"#)]
    #[case("id 394328000000")]
    #[case("id 41555501320000")]
    #[case("sha a4155550132bc")]
    #[case("id 7b1e3f2a-1c3e-479b-8e4d-4155550132bc")]
    #[case("0x7f4155550132ab")]
    #[case("id L28492017456")]
    #[case("q=a%2B123")]
    fn test_numbers_that_are_not_phones_are_kept(#[case] text: &str) {
        let r = PiiRedactor::new(vec![PiiEntityType::Phone], true).unwrap();
        assert_eq!(r.redact_text(text), text);
    }

    /// Ten digits in every eleven characters of one long hex word: the check
    /// for hex strings must not look at the whole word for each of them.
    #[test]
    fn test_long_hex_string_is_scanned_in_linear_time() {
        let r = PiiRedactor::new(vec![PiiEntityType::Phone], true).unwrap();
        let text = "a5558675309".repeat(50_000);
        let start = std::time::Instant::now();
        assert_eq!(r.redact_text(&text), text);
        let elapsed = start.elapsed();
        assert!(elapsed < std::time::Duration::from_secs(20), "{elapsed:?}");
    }

    #[rstest]
    #[case("4111111111111111")]
    #[case("378282246310005")]
    #[case("3782 822463 10005")]
    #[case("3782-822463-10005")]
    #[case("4111 1111 1111 1111")]
    fn test_whole_card_number_is_redacted_in_any_entity_order(#[case] card: &str) {
        for entities in [
            vec![PiiEntityType::Phone, PiiEntityType::CreditCard],
            vec![PiiEntityType::CreditCard, PiiEntityType::Phone],
        ] {
            let r = PiiRedactor::new(entities, true).unwrap();
            assert_eq!(
                r.redact_text(&format!("card {card} or call 555-867-5309")),
                "card [CARD] or call [PHONE]"
            );
        }
    }

    #[rstest]
    #[case("4111 1111 1111 1111 12/27 123", "[CARD] 12/27 123")]
    #[case("4111111111111111 12/27", "[CARD] 12/27")]
    #[case("4111-1111-1111-1111 123", "[CARD] 123")]
    #[case("3782 822463 10005 1234", "[CARD] 1234")]
    #[case("order 12 4111 1111 1111 1111", "order 12 [CARD]")]
    #[case("ref 1234 4111 1111 1111 1111 ok", "ref 1234 [CARD] ok")]
    #[case("4111 1111 1111 1111 5555 5555 5555 4444", "[CARD] [CARD]")]
    #[case("4111 1111 1111 1112 12/27", "4111 1111 1111 1112 12/27")]
    #[case("FR72 4111 1111 1111 1111 780", "FR72 4111 1111 1111 1111 780")]
    #[case(r"card:\n4111 1111 1111 1111", r"card:\n[CARD]")]
    #[case(r"card:\u00a04111111111111111", r"card:\u00a0[CARD]")]
    #[case("Visa4111111111111111", "Visa[CARD]")]
    #[case(r"q=%204111111111111111", r"q=%20[CARD]")]
    #[case("q=%206212 3456 7890 1234 569", "q=%20[CARD]")]
    #[case(r"a\n6212 3456 7890 1234 569", r"a\n[CARD]")]
    #[case(r"a\u00a06212 3456 7890 1234 569", r"a\u00a0[CARD]")]
    #[case("VISA12 4111 1111 1111 1111", "VISA12 [CARD]")]
    #[case("VISA12 4111 1111 1111 1111 12/27", "VISA12 [CARD] 12/27")]
    #[case("ref AB12 4111 1111 1111 1111 ok", "ref AB12 [CARD] ok")]
    #[case("A1 6212 3456 7890 1234 569", "A1 [CARD]")]
    #[case("Q4 3056 9309 0259 04", "Q4 [CARD]")]
    #[case("6212 3456 7890 1234 569 12/27", "[CARD] 12/27")]
    #[case("4111-1111 1111-1111 20271", "[CARD] 20271")]
    #[case("3056 930902 5904 12/27", "[CARD] 12/27")]
    #[case("8111 1111 1111 1112 12/27", "8111 1111 1111 1112 12/27")]
    #[case("12 4111 1111 1111 1111a", "12 [CARD]a")]
    #[case("555-867-5309 555-104-4567", "555-867-5309 555-104-4567")]
    #[case("LIKE '%4111 1111 1111 1111%'", "LIKE '%[CARD]%'")]
    #[case(r"\n5005 4111 1111 1111 1111", r"\n[CARD]")]
    #[case("REF2002 4111 1111 1111 1111", "REF[CARD]")]
    #[case("5005 4111 1111 1111 1111", "[CARD]")]
    #[case("in 2022 2023 2024 2025 2026", "in 2022 2023 2024 2025 2026")]
    #[case("q=%202437 7343 7586 0011 296 4111 1111 1111 1111", "q=%[CARD] [CARD]")]
    #[case("3056 9309 0259 04 4111 1111 1111 1111", "[CARD] [CARD]")]
    #[case("ref 12 3056 9309 0259 04", "ref 12 [CARD]")]
    #[case("in 2022 2023 2024 2025", "in 2022 2023 2024 2025")]
    #[case("4111 1111 1111 1111 12 6212 3456 7890 1234 569", "[CARD] 12 [CARD]")]
    #[case(r"\n1 6212 3456 7890 1234 569", r"\n1 [CARD]")]
    #[case(r"a\t4111111111111111", r"a\t[CARD]")]
    #[case(r"a\r4111111111111111", r"a\r[CARD]")]
    #[case(r"a\b6212 3456 7890 1234 569", r"a\b[CARD]")]
    #[case(r"a\f6212 3456 7890 1234 569", r"a\f[CARD]")]
    #[case("12 4111-1111 1111-1111 20271", "12 [CARD] 20271")]
    fn test_card_next_to_other_digits(#[case] text: &str, #[case] expected: &str) {
        let r = PiiRedactor::new(vec![PiiEntityType::CreditCard], true).unwrap();
        assert_eq!(r.redact_text(text), expected);
    }

    #[rstest]
    #[case("555-867-6979 4111 1111 1111 1111", "[PHONE] [CARD]")]
    #[case("(555) 201-5309 4111 1111 1111 1111", "[PHONE] [CARD]")]
    #[case("5558675309 4111 1111 1111 1111", "[PHONE] [CARD]")]
    #[case("AB12 4075 2776 8380 5309 307-877-8489", "AB12 [CARD] [PHONE]")]
    #[case("4111 1111 1111 1111 555-867-5309", "[CARD] [PHONE]")]
    #[case("4111111111111111 5558675309", "[CARD] [PHONE]")]
    #[case("+4915122259471", "[PHONE]")]
    #[case("2024-12-24 769-932-1973", "2024-12-24 [PHONE]")]
    fn test_card_next_to_a_phone_number(#[case] text: &str, #[case] expected: &str) {
        let r = PiiRedactor::default();
        assert_eq!(r.redact_text(text), expected);
    }

    /// Each of these passes the Luhn check in a place where it doesn't count,
    /// or needs two rules to work together.
    #[rstest]
    #[case("4111111111111111 102", "[CARD]")]
    #[case("5558675309 20009", "5558675309 20009")]
    #[case("(555) 201-5302 4111 1111 1111 1111", "(555) 201-5302 [CARD]")]
    #[case("+49 1512 2259 109", "+49 1512 2259 109")]
    #[case("+4915122259471 12 34", "+4915122259471 12 34")]
    #[case("123 456 4111 1111 1111 1111", "123 456 [CARD]")]
    #[case("101 250 4111-1111-1111-1111 12/27", "101 250 [CARD] 12/27")]
    #[case("411111 1111111111", "[CARD]")]
    #[case("30569309 025904 4111 1111 1111 1111", "[CARD] [CARD]")]
    #[case("8146 2900 6121 1640 0127", "[CARD]")]
    #[case("5658 6473 2133 7067 75 07/31", "[CARD] 07/31")]
    #[case("0101 1111 1111 1111", "[CARD]")]
    #[case("555-867 5309 1018", "[CARD]")]
    #[case("6212 3456 7890 1234 569 555 1234", "[CARD] 555 1234")]
    #[case(r"a\t621234567890 1234 569", r"a\t[CARD]")]
    #[case(r"a\r621234567890 1234 569", r"a\r[CARD]")]
    #[case(r"a\b621234567890 1234 569", r"a\b[CARD]")]
    #[case(r"a\f621234567890 1234 569", r"a\f[CARD]")]
    fn test_card_rules_without_the_phone_pattern(#[case] text: &str, #[case] expected: &str) {
        let r = PiiRedactor::new(vec![PiiEntityType::CreditCard], true).unwrap();
        assert_eq!(r.redact_text(text), expected);
    }

    #[rstest]
    #[case("4111111111111111USD", "[CARD]USD")]
    #[case("4111111111111111CAD", "[CARD]CAD")]
    #[case("4111111111111111exp1227", "[CARD]exp1227")]
    #[case("4111111111111111_visa", "[CARD]_visa")]
    #[case("4111 1111 1111 1111USD", "[CARD]USD")]
    #[case("4111-1111-1111-1111 12USD", "[CARD] 12USD")]
    #[case("378282246310005EUR", "[CARD]EUR")]
    #[case("3782 822463 10005x", "[CARD]x")]
    #[case("Visa4111111111111111USD", "Visa[CARD]USD")]
    #[case(r"card:\n4111111111111111CAD", r"card:\n[CARD]CAD")]
    #[case("+4915122259471 4111111111111111USD", "+4915122259471 [CARD]USD")]
    // the Luhn check still counts
    #[case("4111111111111112USD", "4111111111111112USD")]
    // written like no card
    #[case("41 11111111 111111USD", "41 11111111 111111USD")]
    // hex strings, and a number with an exponent
    #[case("4111111111111111a7", "4111111111111111a7")]
    #[case("sha 9f4111111111111111c03b", "sha 9f4111111111111111c03b")]
    #[case("0x4111111111111111ff", "0x4111111111111111ff")]
    #[case(r#"{"n":4111111111111111e5}"#, r#"{"n":4111111111111111e5}"#)]
    // an IBAN with letters in it
    #[case("FR72 3056 9309 0259 04M2 606", "FR72 3056 9309 0259 04M2 606")]
    fn test_card_with_a_letter_right_after(#[case] text: &str, #[case] expected: &str) {
        let r = PiiRedactor::new(vec![PiiEntityType::CreditCard], true).unwrap();
        assert_eq!(r.redact_text(text), expected);
    }

    #[test]
    fn test_card_length_is_checked_without_luhn() {
        let r = PiiRedactor::new(vec![PiiEntityType::CreditCard], false).unwrap();
        for text in [
            "1234 12345678901234567890",
            "12345678901234567890",
            "+4915122259471",
        ] {
            assert_eq!(r.redact_text(text), text);
        }
        assert_eq!(r.redact_text("1234567890123"), "[CARD]");
        let two = "4222 2222 2222 2222 5555 5555 5555 4444";
        assert_eq!(r.redact_text(two), "[CARD] [CARD]");
    }

    /// One run of digits can be as long as the request, so the search in it
    /// must stay linear.
    #[test]
    fn test_long_run_of_cards_and_phones_is_scanned_in_linear_time() {
        let r = PiiRedactor::new(vec![PiiEntityType::CreditCard], true).unwrap();
        let start = std::time::Instant::now();
        for (piece, expected) in [
            ("555 867 5309 4111-1111-1111-1111 ", "555 867 5309 [CARD] "),
            ("0161 496 0000 ", "0161 496 0000 "),
            ("555 867 5309 ", "555 867 5309 "),
            ("4111 ", "4111 "),
        ] {
            let out = r.redact_text(&piece.repeat(50_000));
            assert_eq!(out, expected.repeat(50_000));
        }
        let elapsed = start.elapsed();
        assert!(elapsed < std::time::Duration::from_secs(20), "{elapsed:?}");
    }

    #[rstest]
    #[case("555-867-5309 555-104-4567", "[PHONE] [PHONE]")]
    #[case("5558675309 555-104-4567", "[PHONE] [PHONE]")]
    fn test_two_phone_numbers_are_not_a_card(#[case] text: &str, #[case] expected: &str) {
        for validate_luhn in [true, false] {
            let entities = vec![PiiEntityType::Phone, PiiEntityType::CreditCard];
            let r = PiiRedactor::new(entities, validate_luhn).unwrap();
            assert_eq!(r.redact_text(text), expected);
        }
        let cards_only = PiiRedactor::new(vec![PiiEntityType::CreditCard], false).unwrap();
        for text in [
            text,
            "0161 457 8932 0161 457 8932",
            "+44 20 7946 0958 44 20 7946 0958",
        ] {
            assert_eq!(cards_only.redact_text(text), text);
        }
    }

    #[rstest]
    #[case(
        "The API key J7mZxP2kR9lBqN0tW4vC5eSfY8zU1aVd is active",
        "The API key [API_KEY] is active"
    )]
    #[case("api_key=d2a8f1b4-1c3e-479b-8e4d-2f6a1b9c3d5e", "api_key=[API_KEY]")]
    #[case("API Key: K2pXw9mEbT7vQ1sLrA8zF4nG5tJ3L7", "API Key: [API_KEY]")]
    #[case(
        "client secret is \"x8ZmW2LpVdR3yGhV6jKbYsXn\"",
        "client secret is \"[API_KEY]\""
    )]
    #[case("Use sk-abcdefghijklmnopqrstuvwxyz now", "Use [API_KEY] now")]
    fn test_api_keys_redacted(#[case] text: &str, #[case] expected: &str) {
        let r = PiiRedactor::new(vec![PiiEntityType::ApiKey], true).unwrap();
        assert_eq!(r.redact_text(text), expected);
    }

    #[rstest]
    #[case("Rotate the API key documentation regularly")]
    #[case("The access token expiration policy is strict")]
    #[case("api key management best practices")]
    fn test_key_phrases_without_a_key_are_left(#[case] text: &str) {
        let r = PiiRedactor::new(vec![PiiEntityType::ApiKey], true).unwrap();
        assert_eq!(r.redact_text(text), text);
    }

    #[rstest]
    #[case("SSN 091-80-7474 on file")]
    #[case("Version 0.12.3 released")]
    #[case("Invoice 02-03-2024")]
    #[case("Score +3 4 5")]
    #[case("Line one 00\n2023-07-15")]
    fn test_phone_pattern_leaves_non_phones(#[case] text: &str) {
        let r = PiiRedactor::new(vec![PiiEntityType::Phone], true).unwrap();
        assert_eq!(r.redact_text(text), text);
    }

    #[rstest]
    #[case("Meeting at 18:22:45 today")]
    #[case("Logged 9:05:33 UTC")]
    #[case("Window 00:00:00 to 23:59:59")]
    fn test_clock_times_are_not_ip_addresses(#[case] text: &str) {
        let r = PiiRedactor::new(vec![PiiEntityType::IpAddress], true).unwrap();
        assert_eq!(r.redact_text(text), text);
    }

    #[rstest]
    #[case("Peer 2001:db8:85a3::8a2e:370:7334 connected")]
    #[case("Address fe80:0:0:0:200:f8ff:fe21:67cf")]
    #[case("Short form 2a02:4d60:1031 seen")]
    #[case("Host 192.168.1.10 replied")]
    fn test_ip_addresses_still_redacted(#[case] text: &str) {
        let r = PiiRedactor::new(vec![PiiEntityType::IpAddress], true).unwrap();
        assert!(r.redact_text(text).contains("[IP_ADDRESS]"), "{text}");
    }

    #[test]
    fn test_default_redactor_compiles() {
        let r = PiiRedactor::default();
        assert!(!r.patterns.is_empty());
    }

    #[test]
    fn test_redact_request_keeps_multipart_shape() {
        use guardrail_core::request::{ImageUrl, Provider, Role};

        let req = GuardrailRequest::new(
            vec![ChatMessage {
                role: Role::User,
                content: MessageContent::Parts(vec![
                    ContentPart::Text {
                        text: "no pii here".into(),
                    },
                    ContentPart::ImageUrl {
                        image_url: ImageUrl {
                            url: "https://example.com/a.png".into(),
                            detail: None,
                        },
                    },
                    ContentPart::Text {
                        text: "mail bob@example.com".into(),
                    },
                ]),
            }],
            "gpt-4o".into(),
            Provider::OpenAI,
        );

        let (mutated, records) = PiiRedactor::default().redact_request(&req).unwrap();
        assert_eq!(records.len(), 1);
        let MessageContent::Parts(parts) = &mutated.messages[0].content else {
            panic!("content flattened: {:?}", mutated.messages[0].content);
        };
        assert_eq!(parts.len(), 3);
        assert_eq!(
            parts[0],
            ContentPart::Text {
                text: "no pii here".into()
            }
        );
        assert!(matches!(parts[1], ContentPart::ImageUrl { .. }));
        assert_eq!(
            parts[2],
            ContentPart::Text {
                text: "mail [EMAIL]".into()
            }
        );
    }

    // ── Email ────────────────────────────────────────────────────────────────

    #[rstest]
    #[case("Contact user@example.com for info", "[EMAIL]")]
    #[case("Send to first.last+tag@sub.domain.org today", "[EMAIL]")]
    fn test_email_redacted(#[case] input: &str, #[case] replacement: &str) {
        let r = PiiRedactor::default();
        let out = r.redact_text(input);
        assert!(out.contains(replacement), "output: {out}");
        assert!(!out.contains('@'));
    }

    // ── SSN ──────────────────────────────────────────────────────────────────

    #[rstest]
    #[case("SSN is 123-45-6789")]
    #[case("Social: 987 65 4321")]
    fn test_ssn_redacted(#[case] input: &str) {
        let r = PiiRedactor::default();
        let out = r.redact_text(input);
        assert!(out.contains("[SSN]"), "output: {out}");
    }

    // ── Credit card (Luhn) ───────────────────────────────────────────────────

    #[test]
    fn test_valid_credit_card_redacted() {
        // 4111111111111111 is the canonical Luhn-valid Visa test number
        let r = PiiRedactor::default();
        let out = r.redact_text("My card: 4111111111111111");
        assert!(out.contains("[CARD]"), "output: {out}");
    }

    #[test]
    fn test_invalid_luhn_not_redacted() {
        // 4111111111111112 fails Luhn
        let r = PiiRedactor::default();
        let out = r.redact_text("Number: 4111111111111112");
        assert!(!out.contains("[CARD]"), "output: {out}");
    }

    // ── API keys ─────────────────────────────────────────────────────────────

    #[rstest]
    #[case("key = sk-abcdefghijklmnopqrstuvwxyzABCDE")]
    #[case("token: ghp_ABCDEFGHIJKLMNOPQRSTUVWXYZ123456789")]
    #[case("AKIAIOSFODNN7EXAMPLE")]
    fn test_api_key_redacted(#[case] input: &str) {
        let r = PiiRedactor::default();
        let out = r.redact_text(input);
        // At least one of the key replacements should appear
        assert!(
            out.contains("[API_KEY]") || out.contains("[AWS_KEY]"),
            "output: {out}"
        );
    }

    // ── IP addresses ─────────────────────────────────────────────────────────

    #[test]
    fn test_ipv4_redacted() {
        let r = PiiRedactor::default();
        let out = r.redact_text("Server at 192.168.1.100");
        assert!(out.contains("[IP_ADDRESS]"), "output: {out}");
    }

    // ── Full request ─────────────────────────────────────────────────────────

    #[tokio::test]
    async fn test_pii_request_becomes_redact_decision() {
        let redactor = PiiRedactor::default();
        let req = pii_request();
        let d = redactor.evaluate(&req).await.unwrap();
        assert!(matches!(d, Decision::Redact { .. }));
    }

    #[tokio::test]
    async fn test_clean_request_stays_allow() {
        let redactor = PiiRedactor::default();
        let req = clean_request();
        let d = redactor.evaluate(&req).await.unwrap();
        assert_eq!(d, Decision::Allow);
    }

    // ── Idempotency ──────────────────────────────────────────────────────────

    #[test]
    fn test_redaction_is_idempotent() {
        let r = PiiRedactor::default();
        let input = "Contact user@example.com or call 555-867-5309";
        let first = r.redact_text(input);
        let second = r.redact_text(&first);
        assert_eq!(first, second, "redaction must be idempotent");
    }

    // ── Response-side redaction ───────────────────────────────────────────────

    #[test]
    fn test_redact_response_text_with_pii() {
        let r = PiiRedactor::default();
        let (sanitized, records) = r
            .redact_response_text("You can reach our support team at help@example.com.")
            .unwrap();

        assert!(sanitized.contains("[EMAIL]"));
        assert!(!sanitized.contains("help@example.com"));
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].entity_type, PiiEntityType::Email);
    }

    #[test]
    fn test_redact_response_text_without_pii_returns_none() {
        let r = PiiRedactor::default();
        assert!(r
            .redact_response_text("Here is a haiku about autumn leaves.")
            .is_none());
    }

    #[test]
    fn test_redact_response_text_multiple_entities() {
        let r = PiiRedactor::default();
        let (sanitized, records) = r
            .redact_response_text("Email alice@example.com or call 555-867-5309.")
            .unwrap();

        assert!(sanitized.contains("[EMAIL]"));
        assert!(sanitized.contains("[PHONE]"));
        assert_eq!(records.len(), 2);
    }

    #[test]
    fn test_redact_text_with_records_matches_redact_text() {
        let r = PiiRedactor::default();
        let input = "Contact user@example.com for info";
        let (text_only, _) = r.redact_text_with_records(input);
        assert_eq!(text_only, r.redact_text(input));
    }

    #[test]
    fn test_redaction_record_serializes() {
        let r = PiiRedactor::default();
        let (_, records) = r.redact_text_with_records("Email me at user@example.com");
        let json = serde_json::to_string(&records[0]).unwrap();
        assert!(json.contains("\"entity_type\":\"email\""));
    }

    /// The regex crate searches with a lazy DFA, which can't evaluate a
    /// Unicode word boundary (`\b`) once the text contains a non-ASCII
    /// character. It then falls back to an engine about 100 times slower,
    /// so one request of non-English text costs about 0.2 s of CPU per MiB.
    /// Every pattern must build as a lazy DFA, which one with a Unicode
    /// `\b` doesn't.
    #[test]
    fn every_pattern_can_be_searched_by_the_lazy_dfa() {
        for entity in all_entities() {
            let pattern = entity_pattern(&entity);
            if let Err(e) = regex_automata::hybrid::regex::Regex::new(pattern) {
                panic!("{entity:?} pattern {pattern:?}: {e}");
            }
        }
    }

    #[test]
    fn pii_next_to_non_ascii_letters_is_redacted() {
        // A Unicode `\b` sees no boundary between a CJK character and a
        // digit, so these were missed in text written without spaces.
        let r = PiiRedactor::default();
        assert_eq!(r.redact_text("社保号123-45-6789。"), "社保号[SSN]。");
        assert_eq!(r.redact_text("卡号4111111111111111"), "卡号[CARD]");
        assert_eq!(
            r.redact_text("服务器192.168.1.1宕机"),
            "服务器[IP_ADDRESS]宕机"
        );
    }

    #[test]
    fn card_ssn_and_ip_digits_are_ascii() {
        let r = PiiRedactor::new(all_entities(), false).unwrap();
        for text in ["١٢٣-٤٥-٦٧٨٩", "١٩٢.١٦٨.١.١"] {
            assert_eq!(r.redact_text(text), text);
        }
    }

    // ── Property-based tests ──────────────────────────────────────────────────

    use proptest::prelude::*;

    proptest! {
        #[test]
        fn no_panic_on_arbitrary_utf8(s in "\\PC*") {
            let r = PiiRedactor::default();
            let _ = r.redact_text(&s);
        }

        #[test]
        fn redaction_is_idempotent_prop(s in "[a-zA-Z0-9@.\\-\\s]{0,200}") {
            let r = PiiRedactor::default();
            let first = r.redact_text(&s);
            let second = r.redact_text(&first);
            assert_eq!(first, second);
        }

        /// The single-pass + RegexSet implementation must produce exactly
        /// what the original two-pass implementation produced: same text,
        /// same records in the same order.
        #[test]
        fn matches_reference_on_random_text(s in "[a-zA-Z0-9@._%+\\-:()\\[\\] ]{0,300}") {
            for luhn in [true, false] {
                let r = PiiRedactor::new(all_entities(), luhn).unwrap();
                assert_same(&r, &s);
            }
        }

        #[test]
        fn matches_reference_on_pii_fragments(
            parts in proptest::collection::vec(proptest::sample::select(FRAGMENTS), 0..24)
        ) {
            let s: String = parts.concat();
            for luhn in [true, false] {
                let r = PiiRedactor::new(all_entities(), luhn).unwrap();
                assert_same(&r, &s);
            }
        }

        /// On ASCII text, ASCII and Unicode word boundaries and digits are
        /// the same, so the patterns redact as they did with Unicode ones.
        #[test]
        fn ascii_text_redacts_as_with_unicode_patterns(
            parts in proptest::collection::vec(proptest::sample::select(FRAGMENTS), 0..24),
            noise in "[a-zA-Z0-9@._%+\\-:()\\[\\] \t\n]{0,300}",
        ) {
            for (r, unicode) in redactor_pairs() {
                for s in [parts.concat(), noise.clone()] {
                    let (text, records) = r.redact_text_with_records(&s);
                    let (old_text, old_records) = unicode.redact_text_with_records(&s);
                    assert_eq!(text, old_text, "input: {s:?}");
                    assert_eq!(key(&records), key(&old_records), "input: {s:?}");
                }
            }
        }
    }

    /// The current redactor and [`unicode_redactor`], with and without the
    /// Luhn check. Built once: compiling the Unicode patterns for every
    /// proptest case took about a minute in debug builds on slower CI
    /// runners.
    fn redactor_pairs() -> &'static [(PiiRedactor, PiiRedactor); 2] {
        static PAIRS: std::sync::OnceLock<[(PiiRedactor, PiiRedactor); 2]> =
            std::sync::OnceLock::new();
        PAIRS.get_or_init(|| {
            [true, false].map(|luhn| {
                (
                    PiiRedactor::new(all_entities(), luhn).unwrap(),
                    unicode_redactor(luhn),
                )
            })
        })
    }

    /// The patterns before their word boundaries and digits were made
    /// ASCII-only, in [`all_entities`] order.
    fn unicode_redactor(validate_luhn: bool) -> PiiRedactor {
        let patterns: Vec<PatternEntry> = [
            (PiiEntityType::Email, r"[a-zA-Z0-9._%+\-]+@[a-zA-Z0-9.\-]+\.[a-zA-Z]{2,}"),
            (PiiEntityType::CreditCard, r"\d(?:[ \-]?\d){12,}"),
            (
                PiiEntityType::Phone,
                r"(?:\b{start-half}|[A-Za-z_]|\\u[0-9a-fA-F]{4}|%[0-9a-fA-F]{2})((?:(?:\+?1[\s\-.]?)?\(?|\(?0)\d{3}\)?[\s\-.]?\d{3}[\s\-.]?\d{4}(?:(?i:x|ext\.?)[0-9]{1,6})?|\(?0\d{1,5}\)?(?:[ .\-]\d{2,8}){1,3}|\(0\d{1,5}\)\d{5,8}|0\d{9,13}|8[3-9]\d{9}|[1-9][1-9]9\d{8})(?:\b{end-half}|[A-Za-z_])|\+\d{1,3}(?:[ .\-]?\(?\d{1,5}\)?){2,6}|(?:%2[Bb]|\\u002[Bb])(\d(?:[ .\-]?\d){8,14})(?:\b{end-half}|[A-Za-z_])",
            ),
            (PiiEntityType::Ssn, r"\b\d{3}[-\s]\d{2}[-\s]\d{4}\b"),
            (
                PiiEntityType::IpAddress,
                r"\b(?:(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\.){3}(?:25[0-5]|2[0-4]\d|[01]?\d\d?)\b|\b(?:[0-9a-fA-F]{1,4}:){2,7}[0-9a-fA-F]{1,4}\b",
            ),
            (
                PiiEntityType::ApiKey,
                r#"(?:sk-[a-zA-Z0-9\-_]{20,}|sk-ant-[a-zA-Z0-9\-_]{20,}|ghp_[a-zA-Z0-9]{30,40}|gho_[a-zA-Z0-9]{30,40}|ghs_[a-zA-Z0-9]{30,40}|Bearer\s+[a-zA-Z0-9\-._~+/]{20,})|(?i:api[ _\-]?keys?|access[ _\-]?tokens?|auth(?:entication)?[ _\-]?tokens?|secret[ _\-]?keys?|client[ _\-]?secrets?)(?:\s+(?:is|was|=|:))?\s*[:=]?\s*["'`(]?([A-Za-z0-9][A-Za-z0-9_\-.]{15,})"#,
            ),
            (PiiEntityType::AwsKey, r"\bAKIA[A-Z0-9]{16}\b"),
        ]
        .into_iter()
        .map(|(entity_type, pattern)| PatternEntry {
            replacement: entity_type.default_replacement().to_string(),
            entity_type,
            regex: Regex::new(pattern).unwrap(),
        })
        .collect();
        let set = RegexSet::new(patterns.iter().map(|p| p.regex.as_str())).unwrap();
        PiiRedactor {
            patterns,
            set,
            action: PiiAction::Redact,
            validate_luhn,
        }
    }

    fn key(records: &[RedactionRecord]) -> Vec<(PiiEntityType, usize, usize)> {
        records
            .iter()
            .map(|x| (x.entity_type.clone(), x.offset, x.length))
            .collect()
    }

    /// Pieces that hit every pattern, Luhn-valid and invalid cards, and
    /// separators with and without word boundaries, so concatenations
    /// exercise overlaps and matches created or destroyed by an earlier
    /// pattern's replacement.
    const FRAGMENTS: &[&str] = &[
        "user@example.com",
        "a@b.co",
        "x",
        "4111111111111111",
        "4111111111111112",
        "4111-1111-1111-1111",
        "555-867-5309",
        "(555) 867-5309",
        "+1 555.867.5309",
        "123-45-6789",
        "192.168.1.1",
        "fe80:0:0:0:200:f8ff:fe21:67cf",
        "sk-abcdefghijklmnopqrstuvwxyz",
        "ghp_abcdefghijklmnopqrstuvwxyz0123456789",
        "Bearer abcdefghijklmnopqrstuvwxyz",
        "AKIAABCDEFGHIJKLMNOP",
        "+7 495 728-5438",
        "0161 457 8932",
        "02-627-4865",
        "6212 3456 7890 1234 569",
        "3782 822463 10005",
        "5005 ",
        "2024 2025 ",
        "AB12 ",
        "\\n",
        "%20",
        "18:22:45",
        "API key J7mZxP2kR9lBqN0tW4vC5eSfY8zU1aVd",
        "api_key=d2a8f1b4-1c3e-479b-8e4d-2f6a1b9c3d5e",
        "the API key ",
        "J7mZxP2kR9lBqN0tW4vC5eSfY8zU1aVd",
        " ",
        "-",
        ".",
        "@",
        "1",
        "12",
        "[EMAIL]",
    ];

    fn all_entities() -> Vec<PiiEntityType> {
        vec![
            PiiEntityType::Email,
            PiiEntityType::CreditCard,
            PiiEntityType::Phone,
            PiiEntityType::Ssn,
            PiiEntityType::IpAddress,
            PiiEntityType::ApiKey,
            PiiEntityType::AwsKey,
        ]
    }

    fn assert_same(r: &PiiRedactor, s: &str) {
        let (text, records) = r.redact_text_with_records(s);
        let (ref_text, ref_records) = reference_redact(r, s);
        assert_eq!(text, ref_text, "input: {s:?}");
        assert_eq!(key(&records), key(&ref_records), "input: {s:?}");
    }

    /// The original implementation (before the single-pass rewrite): for
    /// each pattern, `find_iter` for records, then `replace_all` for text.
    fn reference_redact(r: &PiiRedactor, input: &str) -> (String, Vec<RedactionRecord>) {
        let mut result = input.to_string();
        let mut records = Vec::new();
        for entry in &r.patterns {
            let targets: Vec<(usize, usize)> = redaction_targets(entry, &result, r.validate_luhn)
                .iter()
                .map(|m| (m.start, m.end))
                .collect();
            for &(start, end) in &targets {
                records.push(RedactionRecord {
                    entity_type: entry.entity_type.clone(),
                    offset: start,
                    length: end - start,
                });
            }
            for &(start, end) in targets.iter().rev() {
                result.replace_range(start..end, &entry.replacement);
            }
        }
        (result, records)
    }

    #[test]
    fn replacement_that_creates_a_later_match_is_still_redacted() {
        // "ef4111..." has no word boundary before the card digits, so the
        // card pattern can't match the original text. Once the email is
        // replaced, "]4111..." does have one. Skipping patterns based only
        // on the original text would miss this card.
        let r = PiiRedactor::default();
        let input = "abc@d.ef4111111111111111";
        assert_same(&r, input);
        assert_eq!(r.redact_text(input), "[EMAIL][CARD]");
    }

    // ── Luhn helper ──────────────────────────────────────────────────────────

    #[rstest]
    #[case("4111111111111111", true)] // Visa test
    #[case("5500005555555559", true)] // Mastercard test
    #[case("4111111111111112", false)] // Invalid
    #[case("1234567890123456", false)] // Invalid
    fn test_luhn(#[case] digits: &str, #[case] expected: bool) {
        assert_eq!(luhn_valid(digits), expected);
    }
}
