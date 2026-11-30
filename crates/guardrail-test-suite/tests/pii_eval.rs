//! PII evaluation: how much labelled personal data the default PII redactor
//! removes, and what else its patterns match, measured on
//! nvidia/Nemotron-PII (see `eval/README.md`).
//!
//! Two measurements per record:
//!
//! - **Redacted.** The text goes through the default redactor (all seven
//!   entity types, Luhn check on). A labelled value counts as redacted when
//!   its exact text no longer appears anywhere in the output. This is the
//!   leak test: a value that survives anywhere in the request is counted as
//!   leaked.
//! - **What the patterns matched.** Each entity type runs on its own (so its
//!   match offsets refer to the original text) and every match is classed by
//!   what it overlaps: a labelled value of its own kind, some other labelled
//!   value, or unlabelled text. Unlabelled matches are likely false
//!   redactions, though the dataset's labels can be incomplete.
//!
//! The committed sample is compared with `eval/pii-baseline.json`; any change
//! fails until it is recorded:
//!
//! ```text
//! GUARDRAIL_EVAL_UPDATE=1 cargo test -p guardrail-test-suite --test pii_eval
//! ```
//!
//! The full test split (`eval/data/external/nemotron-pii-test.jsonl`, from
//! `eval/fetch-nemotron-pii.py`) is reported when present, not compared.
//!
//! To work on the patterns, use the train split instead, which prints its
//! results and nothing else:
//!
//! ```text
//! GUARDRAIL_EVAL_DEV=1 cargo test --release -p guardrail-test-suite --test pii_eval -- --nocapture
//! ```

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use guardrail_classifiers::{PiiEntityType, PiiRedactor};
use guardrail_test_suite::eval::rate;
use serde_json::{json, Value};

/// Dataset labels the redactor is meant to cover, and the entity type that
/// covers each.
const MAPPED: [(&str, PiiEntityType); 7] = [
    ("email", PiiEntityType::Email),
    ("phone_number", PiiEntityType::Phone),
    ("credit_debit_card", PiiEntityType::CreditCard),
    ("ssn", PiiEntityType::Ssn),
    ("ipv4", PiiEntityType::IpAddress),
    ("ipv6", PiiEntityType::IpAddress),
    ("api_key", PiiEntityType::ApiKey),
];

/// Rows of the "redacted" table. Card numbers are also reported for the
/// values that pass the Luhn check: real card numbers always do, the
/// redactor requires it, and most of the dataset's synthetic ones don't.
const CARDS_LUHN_VALID: &str = "credit_debit_card, Luhn-valid only";

const ENTITIES: [PiiEntityType; 7] = [
    PiiEntityType::Email,
    PiiEntityType::Phone,
    PiiEntityType::CreditCard,
    PiiEntityType::Ssn,
    PiiEntityType::IpAddress,
    PiiEntityType::ApiKey,
    PiiEntityType::AwsKey,
];

struct Span {
    start: usize,
    end: usize,
    label: String,
}

struct Record {
    locale: String,
    text: String,
    spans: Vec<Span>,
}

#[derive(Default, Clone, Copy)]
struct Redacted {
    spans: usize,
    redacted: usize,
}

#[derive(Default, Clone, Copy)]
struct Matches {
    total: usize,
    own_kind: usize,
    other_labelled: usize,
    unlabelled: usize,
}

#[derive(Default)]
struct Outcome {
    records: usize,
    /// label → locale → counts (locale "all" for the total).
    redacted: BTreeMap<String, BTreeMap<String, Redacted>>,
    /// entity name → match classes.
    matches: BTreeMap<String, Matches>,
}

fn eval_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../eval")
}

fn luhn_valid(value: &str) -> bool {
    let digits: Vec<u32> = value.chars().filter_map(|c| c.to_digit(10)).collect();
    if digits.len() < 12 {
        return false;
    }
    let sum: u32 = digits
        .iter()
        .rev()
        .enumerate()
        .map(|(i, &d)| match (i % 2, d * 2) {
            (0, _) => d,
            (_, doubled) if doubled > 9 => doubled - 9,
            (_, doubled) => doubled,
        })
        .sum();
    sum.is_multiple_of(10)
}

fn entity_name(entity: &PiiEntityType) -> String {
    format!("{entity:?}")
}

fn load(path: &Path) -> Vec<Record> {
    std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("reading {}: {e}", path.display()))
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            let r: Value = serde_json::from_str(l).unwrap();
            Record {
                locale: r["locale"].as_str().unwrap().to_string(),
                text: r["text"].as_str().unwrap().to_string(),
                spans: r["spans"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|s| Span {
                        start: s["start"].as_u64().unwrap() as usize,
                        end: s["end"].as_u64().unwrap() as usize,
                        label: s["label"].as_str().unwrap().to_string(),
                    })
                    .collect(),
            }
        })
        .collect()
}

fn evaluate(records: &[Record]) -> Outcome {
    let full = PiiRedactor::default();
    let single: Vec<(PiiEntityType, PiiRedactor)> = ENTITIES
        .iter()
        .map(|e| (e.clone(), PiiRedactor::new(vec![e.clone()], true).unwrap()))
        .collect();

    let mut outcome = Outcome {
        records: records.len(),
        ..Outcome::default()
    };
    for record in records {
        let output = full.redact_text(&record.text);
        for span in &record.spans {
            if !MAPPED.iter().any(|(label, _)| *label == span.label) {
                continue;
            }
            let value = &record.text[span.start..span.end];
            let gone = !output.contains(value);
            let mut rows = vec![span.label.as_str()];
            if span.label == "credit_debit_card" && luhn_valid(value) {
                rows.push(CARDS_LUHN_VALID);
            }
            for row in rows {
                for locale in ["all", record.locale.as_str()] {
                    let c = outcome
                        .redacted
                        .entry(row.to_string())
                        .or_default()
                        .entry(locale.to_string())
                        .or_default();
                    c.spans += 1;
                    c.redacted += usize::from(gone);
                }
            }
        }

        for (entity, redactor) in &single {
            let (_, found) = redactor.redact_text_with_records(&record.text);
            let m = outcome.matches.entry(entity_name(entity)).or_default();
            for hit in found {
                let (start, end) = (hit.offset, hit.offset + hit.length);
                let overlapping: Vec<&Span> = record
                    .spans
                    .iter()
                    .filter(|s| s.start < end && start < s.end)
                    .collect();
                m.total += 1;
                if overlapping.iter().any(|s| {
                    MAPPED
                        .iter()
                        .any(|(label, kind)| *label == s.label && kind == entity)
                }) {
                    m.own_kind += 1;
                } else if overlapping.is_empty() {
                    m.unlabelled += 1;
                } else {
                    m.other_labelled += 1;
                }
            }
        }
    }
    outcome
}

fn to_json(outcome: &Outcome) -> Value {
    let redacted: BTreeMap<_, _> = outcome
        .redacted
        .iter()
        .map(|(label, by_locale)| {
            let v: BTreeMap<_, _> = by_locale
                .iter()
                .map(|(locale, c)| (locale.clone(), json!([c.spans, c.redacted])))
                .collect();
            (label.clone(), v)
        })
        .collect();
    let matches: BTreeMap<_, _> = outcome
        .matches
        .iter()
        .map(|(entity, m)| {
            (
                entity.clone(),
                json!({
                    "total": m.total,
                    "own_kind": m.own_kind,
                    "other_labelled": m.other_labelled,
                    "unlabelled": m.unlabelled,
                }),
            )
        })
        .collect();
    json!({ "records": outcome.records, "redacted": redacted, "matches": matches })
}

fn section(title: &str, note: &str, outcome: &Outcome) -> String {
    let cell = |label: &str, locale: &str| {
        outcome
            .redacted
            .get(label)
            .and_then(|m| m.get(locale))
            .map_or_else(|| "no cases".to_string(), |c| rate(c.redacted, c.spans))
    };
    let mut out = format!(
        "## {title}\n\n{note}\n\n\
         ### Labelled values redacted\n\n\
         | Label | Entity | All | US locale | International |\n\
         |---|---|---|---|---|\n"
    );
    for (label, entity) in MAPPED {
        let mut rows = vec![label];
        if label == "credit_debit_card" {
            rows.push(CARDS_LUHN_VALID);
        }
        for row in rows {
            out += &format!(
                "| {row} | {} | {} | {} | {} |\n",
                entity_name(&entity),
                cell(row, "all"),
                cell(row, "us"),
                cell(row, "intl"),
            );
        }
    }
    out += "\n### What each pattern matched\n\n\
            | Entity | Matches | On a labelled value of its kind | On other labelled data | On unlabelled text |\n\
            |---|---|---|---|---|\n";
    for entity in ENTITIES {
        let m = outcome
            .matches
            .get(&entity_name(&entity))
            .copied()
            .unwrap_or_default();
        out += &format!(
            "| {} | {} | {} | {} | {} |\n",
            entity_name(&entity),
            m.total,
            m.own_kind,
            m.other_labelled,
            m.unlabelled
        );
    }
    out
}

fn results_markdown(sets: &[(&str, &str, Outcome)]) -> String {
    let mut out = String::from(
        "# PII redaction results\n\n\
         Generated by `crates/guardrail-test-suite/tests/pii_eval.rs`; do not edit by hand.\n\
         Detector: `pii_redactor` with its default entities and Luhn check.\n\
         A labelled value counts as redacted when its exact text no longer appears in the output.\n\
         Brackets give the 95% Wilson score interval.\n\
         Sections for fetched datasets (`eval/data/external/`) appear only when they were present.\n\
         How to read these numbers: [README.md](README.md#pii).\n",
    );
    for (title, note, outcome) in sets {
        out += "\n";
        out += &section(title, note, outcome);
    }
    out
}

#[test]
fn luhn_check_matches_known_numbers() {
    assert!(luhn_valid("4111 1111 1111 1111"));
    assert!(luhn_valid("3782-822463-10005"));
    assert!(!luhn_valid("4111 1111 1111 1112"));
    assert!(!luhn_valid("5490 3479 1287 6543"));
    assert!(!luhn_valid("12345"));
}

#[test]
fn pii_redaction_matches_recorded_baseline() {
    // Development mode: report the train split only, so pattern changes are
    // made without looking at the test split. Nothing is written or compared.
    if std::env::var_os("GUARDRAIL_EVAL_DEV").is_some() {
        let train = eval_dir().join("data/external/nemotron-pii-train.jsonl");
        let outcome = evaluate(&load(&train));
        println!(
            "{}",
            section(
                "Nemotron-PII, train split (development)",
                "Fetched with `eval/fetch-nemotron-pii.py --split train`.",
                &outcome
            )
        );
        return;
    }
    let sample = evaluate(&load(
        &eval_dir().join("data/nemotron-pii-test-sample.jsonl"),
    ));
    let mut sets = vec![(
        "Nemotron-PII, committed sample",
        "1,000 records drawn from the test split with a fixed seed \
         (`eval/fetch-nemotron-pii.py --sample 1000`). Compared with the baseline in CI.",
        sample,
    )];
    let full = eval_dir().join("data/external/nemotron-pii-test.jsonl");
    if full.exists() {
        sets.push((
            "Nemotron-PII, full test split",
            "All 100,000 records of the test split, fetched with \
             `eval/fetch-nemotron-pii.py`. Reported, not compared.",
            evaluate(&load(&full)),
        ));
    }
    let report = results_markdown(&sets);
    println!("{report}");

    let baseline_path = eval_dir().join("pii-baseline.json");
    let current = to_json(&sets[0].2);
    if std::env::var_os("GUARDRAIL_EVAL_UPDATE").is_some() {
        std::fs::write(
            &baseline_path,
            serde_json::to_string_pretty(&current).unwrap() + "\n",
        )
        .unwrap();
        std::fs::write(eval_dir().join("RESULTS-pii.md"), report).unwrap();
        return;
    }
    let baseline: Value =
        serde_json::from_str(&std::fs::read_to_string(&baseline_path).unwrap()).unwrap();
    assert!(
        baseline == current,
        "PII results differ from eval/pii-baseline.json.\n\
         recorded: {}\ncurrent:  {}\n\n\
         If the change is intended, record it with\n  \
         GUARDRAIL_EVAL_UPDATE=1 cargo test -p guardrail-test-suite --test pii_eval\n\
         and commit eval/pii-baseline.json and eval/RESULTS-pii.md.",
        baseline,
        current
    );
}
