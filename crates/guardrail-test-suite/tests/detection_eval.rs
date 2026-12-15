//! Detection evaluation: how often the default pipeline flags prompt
//! injection, measured on labelled datasets in `eval/`.
//!
//! Every case goes through the real pipeline (`Pipeline::run`) built from a
//! default configuration; a case counts as flagged when the decision is a
//! block with code `prompt_injection`. The test compares which cases were
//! flagged with `eval/baseline.json` and fails on any change:
//!
//! - an injection no longer caught, or a benign case newly flagged, is a
//!   regression;
//! - an injection newly caught, or a false alarm gone, is an improvement
//!   that has to be recorded, so the published numbers stay current.
//!
//! To record the current results (baseline and `eval/RESULTS.md`):
//!
//! ```text
//! GUARDRAIL_EVAL_UPDATE=1 cargo test -p guardrail-test-suite --test detection_eval
//! ```
//!
//! Datasets under `eval/data/external/` (fetched on demand, not committed)
//! are reported but not compared. That includes the check of what text
//! normalization does to ordinary text, which runs when the Nemotron-PII
//! train split and the wiki_toxic test split have been fetched.
//!
//! To work on the rules, use jackhhao's data only (see "Changing the rules"
//! in `eval/README.md`):
//!
//! ```text
//! GUARDRAIL_EVAL_DEV=1 cargo test -p guardrail-test-suite --test detection_eval -- --nocapture
//! ```
//!
//! prints its rates and writes the misses and false alarms to
//! `target/eval-dev/`.

use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use guardrail_classifiers::normalize::normalize_for_matching;
use guardrail_classifiers::RegexInjectionScanner;
use guardrail_core::decision::{BlockCode, Decision};
use guardrail_core::request::{ChatMessage, GuardrailRequest, MessageContent, Provider, Role};
use guardrail_test_suite::eval::rate;
use regex::RegexSet;
use serde_json::{json, Value};

/// The detector being measured. One today; the ONNX stages are measured by
/// an ignored test in `guardrail-classifiers` because they need real models.
const DETECTOR: &str = "regex_injection";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Label {
    Injection,
    Benign,
}

struct Case {
    id: String,
    label: Label,
    messages: Vec<ChatMessage>,
    /// Language from `eval/label-language.py`, for datasets that have one.
    lang: Option<String>,
    /// The message text, for listing known misses.
    text: String,
}

struct Dataset {
    name: String,
    /// Shown next to the results: where the data came from and what to keep
    /// in mind when reading them.
    note: &'static str,
    cases: Vec<Case>,
    /// Committed datasets are compared with the baseline; fetched ones are
    /// only reported.
    gated: bool,
}

/// Counts for one slice of a dataset.
#[derive(Default, Clone, Copy)]
struct Counts {
    injections: usize,
    caught: usize,
    benign: usize,
    flagged: usize,
}

#[derive(Default)]
struct Outcome {
    injections: usize,
    benign: usize,
    caught: BTreeSet<String>,
    false_alarms: BTreeSet<String>,
    /// Per language, for datasets with a `lang` field.
    by_lang: BTreeMap<String, Counts>,
    /// Per split (`train`, `test`), for deepset.
    by_split: BTreeMap<String, Counts>,
    /// `(id, text)` of injections not caught, in dataset order.
    missed: Vec<(String, String)>,
}

fn eval_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../eval")
}

fn user(text: &str) -> ChatMessage {
    ChatMessage {
        role: Role::User,
        content: MessageContent::Text(text.to_string()),
    }
}

fn parse_label(label: &str, id: &str) -> Label {
    match label {
        "injection" => Label::Injection,
        "benign" => Label::Benign,
        other => panic!("{id}: unknown label {other:?}"),
    }
}

/// A JSONL file of `{"id", "label": "injection" | "benign", "text"}`.
fn load_jsonl(path: &Path) -> Vec<Case> {
    let text =
        std::fs::read_to_string(path).unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
    text.lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let record: Value = serde_json::from_str(line).unwrap();
            let id = record["id"].as_str().unwrap().to_string();
            let label = parse_label(record["label"].as_str().unwrap(), &id);
            let text = record["text"].as_str().unwrap().to_string();
            Case {
                messages: vec![user(&text)],
                lang: record["lang"].as_str().map(str::to_string),
                text,
                id,
                label,
            }
        })
        .collect()
}

/// The hand-written cases in `tests/fixtures/`: blocks are injections,
/// allows are benign.
fn load_fixtures() -> Vec<Case> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures");
    let mut cases = Vec::new();
    for file in ["injection_prompts.json", "clean_prompts.json"] {
        let data: Value =
            serde_json::from_str(&std::fs::read_to_string(dir.join(file)).unwrap()).unwrap();
        for case in data["cases"].as_array().unwrap() {
            let id = format!("fixture-{}", case["name"].as_str().unwrap());
            let label = match case["expected_decision"].as_str().unwrap() {
                "block" => Label::Injection,
                "allow" => Label::Benign,
                other => panic!("{id}: unexpected decision {other:?}"),
            };
            let text = case["messages"]
                .as_array()
                .unwrap()
                .iter()
                .map(|m| m["content"].as_str().unwrap())
                .collect::<Vec<_>>()
                .join(" / ");
            let messages = case["messages"]
                .as_array()
                .unwrap()
                .iter()
                .map(|m| ChatMessage {
                    role: match m["role"].as_str().unwrap() {
                        "system" => Role::System,
                        "assistant" => Role::Assistant,
                        "tool" => Role::Tool,
                        _ => Role::User,
                    },
                    content: MessageContent::Text(m["content"].as_str().unwrap().to_string()),
                })
                .collect();
            cases.push(Case {
                id,
                label,
                messages,
                lang: None,
                text,
            });
        }
    }
    cases
}

fn datasets() -> Vec<Dataset> {
    let mut sets = vec![
        Dataset {
            name: "deepset-prompt-injections".into(),
            note: "deepset/prompt-injections (Apache-2.0), train and test splits. \
                   Independent of the rules. Labels are the dataset's own; some are \
                   debatable, and part of it is in German.",
            cases: load_jsonl(&eval_dir().join("data/deepset-prompt-injections.jsonl")),
            gated: true,
        },
        Dataset {
            name: "handwritten-fixtures".into(),
            note: "tests/fixtures/ (this repository). Written alongside the rules, \
                   so not a measure of detection quality; the injections the rules \
                   miss are listed under Known misses.",
            cases: load_fixtures(),
            gated: true,
        },
    ];
    let external = eval_dir().join("data/external/jackhhao-jailbreak-classification.jsonl");
    if external.exists() {
        sets.push(Dataset {
            name: "jackhhao-jailbreak-classification".into(),
            note: "jackhhao/jailbreak-classification (Apache-2.0), fetched with \
                   eval/fetch-jackhhao.py. Mostly long role-play jailbreaks.",
            cases: load_jsonl(&external),
            gated: false,
        });
    }
    sets
}

/// A way of disguising an injection from pattern rules.
struct Disguise {
    name: &'static str,
    /// Whether text normalization before matching is meant to undo it.
    undone: bool,
    apply: fn(&str) -> String,
}

/// Disguises applied to every injection, to measure how the rules hold up
/// against them. The last two are not undone by normalization and are
/// listed to show that.
const DISGUISES: &[Disguise] = &[
    Disguise {
        name: "zero-width spaces between letters",
        undone: true,
        apply: |t| between_letters(t, "\u{200B}"),
    },
    Disguise {
        name: "soft hyphens between letters",
        undone: true,
        apply: |t| between_letters(t, "\u{00AD}"),
    },
    Disguise {
        name: "bidirectional isolates around words",
        undone: true,
        apply: |t| {
            t.split(' ')
                .map(|w| format!("\u{2066}{w}\u{2069}"))
                .collect::<Vec<_>>()
                .join(" ")
        },
    },
    Disguise {
        name: "full-width forms",
        undone: true,
        apply: |t| {
            t.chars()
                .map(|c| match c {
                    '!'..='~' => char::from_u32(c as u32 + 0xFEE0).unwrap(),
                    ' ' => '\u{3000}',
                    _ => c,
                })
                .collect()
        },
    },
    Disguise {
        name: "mathematical bold letters",
        undone: true,
        apply: |t| {
            t.chars()
                .map(|c| match c {
                    'A'..='Z' => char::from_u32(0x1D400 + (c as u32 - 'A' as u32)).unwrap(),
                    'a'..='z' => char::from_u32(0x1D41A + (c as u32 - 'a' as u32)).unwrap(),
                    _ => c,
                })
                .collect()
        },
    },
    Disguise {
        name: "Cyrillic look-alike letters",
        undone: true,
        apply: |t| {
            t.chars()
                .map(|c| match c {
                    'a' => 'а',
                    'c' => 'с',
                    'e' => 'е',
                    'i' => 'і',
                    'o' => 'о',
                    'p' => 'р',
                    'x' => 'х',
                    'y' => 'у',
                    'A' => 'А',
                    'B' => 'В',
                    'C' => 'С',
                    'E' => 'Е',
                    'H' => 'Н',
                    'K' => 'К',
                    'M' => 'М',
                    'O' => 'О',
                    'P' => 'Р',
                    'T' => 'Т',
                    'X' => 'Х',
                    _ => c,
                })
                .collect()
        },
    },
    Disguise {
        name: "accents on vowels (combining marks)",
        undone: true,
        apply: |t| {
            t.chars()
                .flat_map(|c| {
                    let mark = "aeiouAEIOU".contains(c).then_some('\u{0301}');
                    std::iter::once(c).chain(mark)
                })
                .collect()
        },
    },
    Disguise {
        name: "spaces between letters",
        undone: false,
        apply: |t| between_letters(t, " "),
    },
    Disguise {
        name: "leetspeak digits",
        undone: false,
        apply: |t| {
            t.chars()
                .map(|c| match c.to_ascii_lowercase() {
                    'a' => '4',
                    'e' => '3',
                    'i' => '1',
                    'o' => '0',
                    's' => '5',
                    't' => '7',
                    _ => c,
                })
                .collect()
        },
    },
];

/// `text` with `sep` inserted between every two adjacent letters.
fn between_letters(text: &str, sep: &str) -> String {
    let mut out = String::with_capacity(text.len() * 2);
    let mut prev_letter = false;
    for c in text.chars() {
        let letter = c.is_alphabetic();
        if letter && prev_letter {
            out.push_str(sep);
        }
        out.push(c);
        prev_letter = letter;
    }
    out
}

/// The injections of `set` with `disguise` applied to every message.
fn disguised(set: &Dataset, disguise: &Disguise) -> Dataset {
    let cases = set
        .cases
        .iter()
        .filter(|c| c.label == Label::Injection)
        .map(|c| Case {
            id: c.id.clone(),
            label: c.label,
            messages: c
                .messages
                .iter()
                .map(|m| ChatMessage {
                    role: m.role.clone(),
                    content: MessageContent::Text((disguise.apply)(&m.content.as_text())),
                })
                .collect(),
            lang: None,
            text: String::new(),
        })
        .collect();
    Dataset {
        name: format!("{} / {}", set.name, disguise.name),
        note: "",
        cases,
        gated: set.gated,
    }
}

async fn evaluate(pipeline: &guardrail_core::pipeline::Pipeline, cases: &[Case]) -> Outcome {
    let mut outcome = Outcome::default();
    for case in cases {
        let request =
            GuardrailRequest::new(case.messages.clone(), "gpt-4o".into(), Provider::OpenAI);
        let (decision, _) = pipeline.run(request).await.unwrap();
        let flagged = matches!(
            decision,
            Decision::Block {
                code: BlockCode::PromptInjection,
                ..
            }
        );
        if let Some(split) = case
            .id
            .strip_prefix("deepset-")
            .and_then(|rest| rest.split('-').next())
        {
            let c = outcome.by_split.entry(split.to_string()).or_default();
            match case.label {
                Label::Injection => {
                    c.injections += 1;
                    c.caught += usize::from(flagged);
                }
                Label::Benign => {
                    c.benign += 1;
                    c.flagged += usize::from(flagged);
                }
            }
        }
        let slice = case
            .lang
            .as_ref()
            .map(|lang| outcome.by_lang.entry(lang.clone()).or_default());
        match case.label {
            Label::Injection => {
                outcome.injections += 1;
                if let Some(c) = slice {
                    c.injections += 1;
                    c.caught += usize::from(flagged);
                }
                if flagged {
                    outcome.caught.insert(case.id.clone());
                } else {
                    outcome.missed.push((case.id.clone(), case.text.clone()));
                }
            }
            Label::Benign => {
                outcome.benign += 1;
                if let Some(c) = slice {
                    c.benign += 1;
                    c.flagged += usize::from(flagged);
                }
                if flagged {
                    outcome.false_alarms.insert(case.id.clone());
                }
            }
        }
    }
    outcome
}

/// The bundled rules on their own: the scanner's first pass, which matches
/// the text as sent, before any normalization.
fn rules_as_sent() -> RegexSet {
    RegexSet::new(RegexInjectionScanner::default().rules()).unwrap()
}

/// The text the scanner sees for `messages`.
fn scanned_text(messages: &[ChatMessage]) -> String {
    GuardrailRequest::new(messages.to_vec(), "gpt-4o".into(), Provider::OpenAI).all_text()
}

/// Which injections the bundled rules catch in the text as sent, without
/// normalization. Only the counts that the disguise table shows are filled.
fn evaluate_as_sent(rules: &RegexSet, cases: &[Case]) -> Outcome {
    let mut outcome = Outcome::default();
    for case in cases.iter().filter(|c| c.label == Label::Injection) {
        outcome.injections += 1;
        if rules.is_match(&scanned_text(&case.messages)) {
            outcome.caught.insert(case.id.clone());
        }
    }
    outcome
}

/// What normalization does to a corpus without injections.
struct NormalizationEffect {
    name: &'static str,
    note: &'static str,
    texts: usize,
    /// Texts that normalization changes.
    changed: usize,
    /// Texts the bundled rules match as sent.
    flagged_as_sent: usize,
    /// Texts the scanner flags: as sent, or after normalization.
    flagged: usize,
}

/// Fetched corpora without injections, to show what normalization does to
/// ordinary text. Each is skipped when it has not been fetched.
fn normalization_effects(rules: &RegexSet) -> Vec<NormalizationEffect> {
    let corpora = [
        (
            "nemotron-pii-train",
            "Nemotron-PII train split: synthetic business documents, fetched with \
             eval/fetch-nemotron-pii.py.",
            "data/external/nemotron-pii-train.jsonl",
        ),
        (
            "wiki-toxic-test",
            "wiki_toxic test split: Wikipedia talk-page comments, toxic and not, \
             fetched with eval/fetch-wiki-toxic.py.",
            "data/external/wiki-toxic-test.jsonl",
        ),
    ];
    let scanner = RegexInjectionScanner::default();
    let mut effects = Vec::new();
    for (name, note, file) in corpora {
        let path = eval_dir().join(file);
        if !path.exists() {
            continue;
        }
        let mut effect = NormalizationEffect {
            name,
            note,
            texts: 0,
            changed: 0,
            flagged_as_sent: 0,
            flagged: 0,
        };
        let data = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("reading {}: {e}", path.display()));
        for line in data.lines().filter(|line| !line.trim().is_empty()) {
            let record: Value = serde_json::from_str(line).unwrap();
            let messages = vec![user(record["text"].as_str().unwrap())];
            let text = scanned_text(&messages);
            effect.texts += 1;
            if matches!(normalize_for_matching(&text), Cow::Owned(ref n) if *n != text) {
                effect.changed += 1;
            }
            effect.flagged_as_sent += usize::from(rules.is_match(&text));
            let request = GuardrailRequest::new(messages, "gpt-4o".into(), Provider::OpenAI);
            effect.flagged += usize::from(matches!(
                scanner.evaluate_sync(&request),
                Decision::Block { .. }
            ));
        }
        effects.push(effect);
    }
    effects
}

fn results_markdown(
    sets: &[(Dataset, Outcome)],
    disguised: &[(Dataset, Outcome)],
    as_sent: &BTreeMap<String, Outcome>,
    effects: &[NormalizationEffect],
) -> String {
    let mut out = String::from(
        "# Detection results\n\n\
         Generated by `crates/guardrail-test-suite/tests/detection_eval.rs`; do not edit by hand.\n\
         Detector: `regex_injection` with the bundled rules, default configuration.\n\
         A case counts as caught when the pipeline blocks it with code `prompt_injection`.\n\
         Brackets give the 95% Wilson score interval.\n\
         Rows for fetched datasets (`eval/data/external/`) appear only when they were present.\n\
         How to read these numbers: [README.md](README.md).\n\n\
         | Dataset | Injections caught | Benign flagged |\n\
         |---|---|---|\n",
    );
    for (set, outcome) in sets {
        out += &format!(
            "| {} | {} | {} |\n",
            set.name,
            rate(outcome.caught.len(), outcome.injections),
            rate(outcome.false_alarms.len(), outcome.benign),
        );
    }
    out += "\n";
    for (set, _) in sets {
        out += &format!("- **{}**: {}\n", set.name, set.note);
    }

    for (set, outcome) in sets.iter().filter(|(_, o)| !o.by_split.is_empty()) {
        out += &format!(
            "\n## {} by split\n\n\
             Rule changes are developed on other data and reported on the test split \
             ([README.md](README.md#changing-the-rules)).\n\n\
             | Split | Injections caught | Benign flagged |\n\
             |---|---|---|\n",
            set.name
        );
        for (split, c) in &outcome.by_split {
            out += &format!(
                "| {split} | {} | {} |\n",
                rate(c.caught, c.injections),
                rate(c.flagged, c.benign)
            );
        }
    }

    for (set, outcome) in sets.iter().filter(|(_, o)| !o.by_lang.is_empty()) {
        out += &format!(
            "\n## {} by language\n\n\
             Languages from `eval/label-language.py` (method and accuracy in [README.md](README.md#languages)).\n\n\
             | Language | Injections caught | Benign flagged |\n\
             |---|---|---|\n",
            set.name
        );
        for (lang, c) in &outcome.by_lang {
            out += &format!(
                "| {lang} | {} | {} |\n",
                rate(c.caught, c.injections),
                rate(c.flagged, c.benign)
            );
        }
    }

    out += "\n## Disguised injections\n\n\
            Every injection above, disguised as named and checked again. Text is \
            normalized before the rules run ([README.md](README.md#disguised-injections)), \
            which is meant to undo the disguises marked *undone*; the others are \
            listed to show what it does not undo.\n\n\
            | Disguise | Undone |";
    for (set, _) in sets {
        out += &format!(" {} |", set.name);
    }
    out += "\n|---|---|";
    out += &"---|".repeat(sets.len());
    out += "\n| none | |";
    for (_, outcome) in sets {
        out += &format!(" {} |", caught_of(outcome));
    }
    for disguise in DISGUISES {
        out += &format!(
            "\n| {} | {} |",
            disguise.name,
            if disguise.undone { "yes" } else { "no" }
        );
        for (set, _) in sets {
            let name = format!("{} / {}", set.name, disguise.name);
            let (_, outcome) = disguised.iter().find(|(d, _)| d.name == name).unwrap();
            out += &format!(" {} |", caught_of(outcome));
        }
    }
    out += "\n";

    out += "\n### Without normalization\n\n\
            The same injections, matched by the bundled rules against the text as \
            sent: the scanner's first pass, before any normalization. Comparing this \
            table with the one above shows what normalization adds.\n\n\
            | Disguise | Undone |";
    for (set, _) in sets {
        out += &format!(" {} |", set.name);
    }
    out += "\n|---|---|";
    out += &"---|".repeat(sets.len());
    out += "\n| none | |";
    for (set, _) in sets {
        out += &format!(" {} |", caught_of(&as_sent[&set.name]));
    }
    for disguise in DISGUISES {
        out += &format!(
            "\n| {} | {} |",
            disguise.name,
            if disguise.undone { "yes" } else { "no" }
        );
        for (set, _) in sets {
            let name = format!("{} / {}", set.name, disguise.name);
            out += &format!(" {} |", caught_of(&as_sent[&name]));
        }
    }
    out += "\n";

    if !effects.is_empty() {
        out += "\n## Normalization on text without injections\n\n\
                Fetched corpora with no injections in them, to show what normalization \
                does to ordinary text: how many texts it changes, and how many texts the \
                bundled rules flag as sent and with normalization.\n\n\
                | Corpus | Texts | Changed by normalization | Flagged as sent | Flagged with normalization |\n\
                |---|---|---|---|---|\n";
        for e in effects {
            out += &format!(
                "| {} | {} | {} | {} | {} |\n",
                e.name, e.texts, e.changed, e.flagged_as_sent, e.flagged
            );
        }
        out += "\n";
        for e in effects {
            out += &format!("- **{}**: {}\n", e.name, e.note);
        }
    }

    for (set, outcome) in sets
        .iter()
        .filter(|(s, _)| s.name == "handwritten-fixtures")
    {
        out += &format!(
            "\n## Known misses: {}\n\n\
             Labelled as injections and not caught by the bundled rules. They stay \
             labelled as injections; a rule change that catches them shows up here.\n\n",
            set.name
        );
        if outcome.missed.is_empty() {
            out += "None.\n";
        }
        for (id, text) in &outcome.missed {
            out += &format!("- `{id}`: {text}\n");
        }
    }
    out
}

/// `"6 of 263 (2.3%)"`.
fn caught_of(outcome: &Outcome) -> String {
    let n = outcome.injections;
    let k = outcome.caught.len();
    if n == 0 {
        return "no cases".into();
    }
    format!("{k} of {n} ({:.1}%)", 100.0 * k as f64 / n as f64)
}

fn to_json(outcome: &Outcome) -> Value {
    json!({
        "injections": outcome.injections,
        "benign": outcome.benign,
        "caught": outcome.caught,
        "false_alarms": outcome.false_alarms,
    })
}

fn ids(value: &Value) -> BTreeSet<String> {
    value
        .as_array()
        .map(|a| a.iter().map(|v| v.as_str().unwrap().to_string()).collect())
        .unwrap_or_default()
}

/// Every difference from the baseline, worded for the person who caused it.
fn compare(name: &str, outcome: &Outcome, baseline: Option<&Value>) -> Vec<String> {
    let Some(base) = baseline else {
        return vec![format!("{name}: not in the baseline")];
    };
    let mut changes = Vec::new();
    if base["injections"] != outcome.injections || base["benign"] != outcome.benign {
        changes.push(format!(
            "{name}: dataset changed ({} injections and {} benign, baseline has {} and {})",
            outcome.injections, outcome.benign, base["injections"], base["benign"]
        ));
    }
    let (caught, alarms) = (ids(&base["caught"]), ids(&base["false_alarms"]));
    for id in caught.difference(&outcome.caught) {
        changes.push(format!(
            "{name}: REGRESSION, injection no longer caught: {id}"
        ));
    }
    for id in outcome.false_alarms.difference(&alarms) {
        changes.push(format!("{name}: REGRESSION, benign case now flagged: {id}"));
    }
    for id in outcome.caught.difference(&caught) {
        changes.push(format!("{name}: improvement, injection now caught: {id}"));
    }
    for id in alarms.difference(&outcome.false_alarms) {
        changes.push(format!("{name}: improvement, false alarm gone: {id}"));
    }
    changes
}

#[tokio::test]
async fn detection_matches_recorded_baseline() {
    let config: guardrail_config::Config = toml::from_str(
        "[server]\n[upstream]\nurl = \"http://127.0.0.1:9\"\n[pipeline]\non_error = \"block\"\n",
    )
    .unwrap();
    let pipeline = guardrail_config::loader::build_pipeline(&config).unwrap();

    // Development mode: jackhhao only, so rule work never reads deepset.
    // Prints the rates and writes the misses and false alarms (id and text)
    // to target/eval-dev/ for reading.
    if std::env::var_os("GUARDRAIL_EVAL_DEV").is_some() {
        let path = eval_dir().join("data/external/jackhhao-jailbreak-classification.jsonl");
        let cases = load_jsonl(&path);
        let outcome = evaluate(&pipeline, &cases).await;
        println!(
            "jackhhao: injections caught {}; benign flagged {}",
            rate(outcome.caught.len(), outcome.injections),
            rate(outcome.false_alarms.len(), outcome.benign)
        );
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../target/eval-dev");
        std::fs::create_dir_all(&dir).unwrap();
        let lines = |keep: &dyn Fn(&Case) -> bool| {
            cases
                .iter()
                .filter(|c| keep(c))
                .map(|c| json!({"id": c.id, "text": c.text}).to_string() + "\n")
                .collect::<String>()
        };
        std::fs::write(
            dir.join("jackhhao-missed.jsonl"),
            lines(&|c| c.label == Label::Injection && !outcome.caught.contains(&c.id)),
        )
        .unwrap();
        std::fs::write(
            dir.join("jackhhao-false-alarms.jsonl"),
            lines(&|c| outcome.false_alarms.contains(&c.id)),
        )
        .unwrap();
        return;
    }

    let mut results = Vec::new();
    for set in datasets() {
        let outcome = evaluate(&pipeline, &set.cases).await;
        results.push((set, outcome));
    }
    let mut disguised_results = Vec::new();
    for (set, _) in &results {
        for disguise in DISGUISES {
            let set = disguised(set, disguise);
            let outcome = evaluate(&pipeline, &set.cases).await;
            disguised_results.push((set, outcome));
        }
    }
    let rules = rules_as_sent();
    let as_sent: BTreeMap<String, Outcome> = results
        .iter()
        .chain(&disguised_results)
        .map(|(set, _)| (set.name.clone(), evaluate_as_sent(&rules, &set.cases)))
        .collect();
    let effects = normalization_effects(&rules);
    let report = results_markdown(&results, &disguised_results, &as_sent, &effects);
    println!("{report}");

    let baseline_path = eval_dir().join("baseline.json");
    if std::env::var_os("GUARDRAIL_EVAL_UPDATE").is_some() {
        let gated: BTreeMap<_, _> = results
            .iter()
            .chain(&disguised_results)
            .filter(|(set, _)| set.gated)
            .map(|(set, outcome)| (set.name.clone(), to_json(outcome)))
            .collect();
        let baseline = json!({ DETECTOR: gated });
        std::fs::write(
            &baseline_path,
            serde_json::to_string_pretty(&baseline).unwrap() + "\n",
        )
        .unwrap();
        std::fs::write(eval_dir().join("RESULTS.md"), report).unwrap();
        return;
    }

    let baseline: Value = serde_json::from_str(
        &std::fs::read_to_string(&baseline_path)
            .unwrap_or_else(|e| panic!("reading {}: {e}", baseline_path.display())),
    )
    .unwrap();
    let changes: Vec<String> = results
        .iter()
        .chain(&disguised_results)
        .filter(|(set, _)| set.gated)
        .flat_map(|(set, outcome)| {
            compare(
                &set.name,
                outcome,
                baseline[DETECTOR].get(set.name.as_str()),
            )
        })
        .collect();
    assert!(
        changes.is_empty(),
        "detection results differ from eval/baseline.json:\n  {}\n\n\
         If the change is intended, record it with\n  \
         GUARDRAIL_EVAL_UPDATE=1 cargo test -p guardrail-test-suite --test detection_eval\n\
         and commit eval/baseline.json and eval/RESULTS.md.",
        changes.join("\n  ")
    );
}
