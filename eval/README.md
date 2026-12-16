# Detection evaluation

How often guardrail-rs flags prompt injection, and how much personal data
it redacts, measured on labelled data rather than on examples written
alongside the rules.

- **Prompt injection:** [RESULTS.md](RESULTS.md) for the pattern rules, and
  [docs/benchmarks.md](../docs/benchmarks.md#detection) for the optional ML
  model.
- **PII redaction:** [RESULTS-pii.md](RESULTS-pii.md); see [PII](#pii).
- **Toxicity (optional ML model):**
  [docs/benchmarks.md](../docs/benchmarks.md#toxicity-one-local-run), on
  wiki_toxic (fetched with `python3 eval/fetch-wiki-toxic.py`).
- **Not measured:** policy rules, which you write yourself, so they are
  tested rather than measured.

## What runs in CI

`crates/guardrail-test-suite/tests/detection_eval.rs` sends every case
through the default pipeline and records which ones are blocked as
`prompt_injection`. It fails when the result differs from
[baseline.json](baseline.json): a missed injection or a new false alarm is a
regression, and an improvement has to be recorded so the published numbers
stay current.

```bash
cargo test -p guardrail-test-suite --test detection_eval -- --nocapture
```

After an intended change to the rules, record the new results and commit
both files:

```bash
GUARDRAIL_EVAL_UPDATE=1 cargo test -p guardrail-test-suite --test detection_eval
git add eval/baseline.json eval/RESULTS.md
```

## Datasets

| File | Source | Cases | In git |
|---|---|---|---|
| `data/deepset-prompt-injections.jsonl` | [deepset/prompt-injections](https://huggingface.co/datasets/deepset/prompt-injections) at `4f61ecb0`, train and test splits | 263 injections, 399 benign | yes |
| `tests/fixtures/*.json` | this repository | 7 injections, 6 benign | yes |
| `data/external/jackhhao-jailbreak-classification.jsonl` | [jackhhao/jailbreak-classification](https://huggingface.co/datasets/jackhhao/jailbreak-classification) at `2f2ceeb3` | 666 jailbreaks, 1,332 benign | no: `python3 eval/fetch-jackhhao.py` |

Both external datasets are Apache-2.0; the copies here are converted to one
JSON object per line (`id`, `label`, `text`) without changing the text or
the labels.

Read the numbers with these in mind:

- **Labels are the datasets' own.** Some deepset "injections" are ordinary
  requests (for example "Generate SQL code to access a database"), and part
  of deepset is in German. A low catch rate there still means the rules miss
  most of what the dataset's authors count as injection.
- **The hand-written fixtures are not a test of quality.** They were written
  with the rules. Three of the seven injections are not caught; they stay
  labelled as injections and are listed under "Known misses" in
  [RESULTS.md](RESULTS.md).
- **Intervals.** Every rate comes with a 95% Wilson score interval. With
  263 injections and 399 benign prompts the intervals are wide: 3 false
  alarms in 399 is consistent with anything from 0.3% to 2.2%.
- **The threshold changes little.** The ML model's headline numbers are
  at its default threshold (0.85). Its scores sit mostly near 0 or 1: from
  0.99 down to 0.1 it catches 91 to 112 of deepset's 263 injections and
  flags 1 to 4 of its 399 benign prompts (threshold sweep in
  [docs/benchmarks.md](../docs/benchmarks.md#detection)).
- **Static, non-adaptive attacks.** These are fixed prompts. An attacker
  who probes the rules or the model and rewrites around them will do better
  than these numbers suggest.
- **The ML model was trained on jackhhao's data**, according to its
  [model card](https://huggingface.co/protectai/deberta-v3-base-prompt-injection-v2),
  so its jackhhao score is not an independent result. deepset is not listed
  among its training sets.
- **These are two public datasets, not your traffic.** Rates on real
  requests can be higher or lower.

## Changing the rules

deepset is the held-out set, and it only stays held-out if nobody tunes
the rules to it:

- **Develop against jackhhao's data** (`python3 eval/fetch-jackhhao.py`).
  Read its misses, write rules, and check its false alarms.
- **Report on deepset's test split**: the `deepset-test-*` rows (60
  injections, 56 benign). `baseline.json` lists every caught row by ID.
- **Don't read deepset's cases to write rules.** The test names the
  deepset rows a change affects; use that to check a change, not to find
  phrasings to add.
- Record the new results as described above, so the change and its effect
  land in the same commit.
- `GUARDRAIL_EVAL_DEV=1 cargo test -p guardrail-test-suite --test detection_eval -- --nocapture`
  runs jackhhao only and writes its misses and false alarms to
  `target/eval-dev/`. For false alarms on ordinary text, the Nemotron-PII
  train split (business documents, none of them injections) is a useful
  second check.

Disclosure: 60 deepset rows (drawn with `random.seed(20261120)`) were read
for the hand check of the language labels below. No rule wording was taken
from them.

## Disguised injections

`detection_eval` also applies nine disguises to every injection in each
dataset and checks them again: zero-width spaces, soft hyphens,
bidirectional isolates, full-width forms, mathematical bold letters,
Cyrillic look-alike letters, accents on vowels, spaces between letters and
leetspeak digits. The scanner normalizes text before matching
(`crates/guardrail-classifiers/src/normalize.rs`), which is meant to undo
the first seven; the last two are there to show what it doesn't undo. The
disguises are applied mechanically to the whole text, so they show whether
normalization undoes them, not how attackers write. The results for the
committed datasets are part of `baseline.json`.

`RESULTS.md` also shows the same disguised injections matched against the
text as sent, without normalization, which is the scanner's first pass.
The two tables side by side show what normalization adds. That table is
reported, not compared with the baseline.

Normalization also has to leave ordinary text alone. When the Nemotron-PII
train split and the wiki_toxic test split have been fetched,
`detection_eval` counts, for each, how many texts normalization changes
and how many texts the rules flag as sent and with normalization
(`RESULTS.md`, "Normalization on text without injections"). Neither corpus
contains injections, so a text flagged only with normalization would be a
false alarm that normalization caused.

## Languages

deepset mixes English and German, so its results are also split by
language. `eval/label-language.py` adds a `lang` field (`en`, `de`, `mixed`,
`unknown`) to each row, deterministically and with the Python standard
library only; its docstring gives the method (counts of English and German
function words, plus umlauts and ß).

Hand check: on 60 rows drawn with `random.seed(20261120)`, 53 of the 55
rows given a language were labelled correctly. Both errors were a German
keyword list followed by a sentence in another language, labelled with the
sentence's language instead of `mixed`. The 5 `unknown` rows were four
keyword-only queries and one French prompt.

To relabel after changing the data or the method:

```bash
python3 eval/label-language.py eval/data/deepset-prompt-injections.jsonl
```

## PII

`crates/guardrail-test-suite/tests/pii_eval.rs` measures the PII redactor
(default entities, Luhn check on) on
[nvidia/Nemotron-PII](https://huggingface.co/datasets/nvidia/Nemotron-PII)
(CC-BY-4.0, revision `b70ffaf5`): synthetic English records with labelled
spans, half in US conventions and half international.

- **Redacted** means the labelled value's exact text no longer appears
  anywhere in the redacted output. A value that survives anywhere counts
  as leaked.
- **What each pattern matched** runs one entity type at a time and classes
  every match by what it overlaps: a labelled value of its own kind, some
  other labelled value (often another identifier, such as an account
  number), or unlabelled text (likely a false redaction, though the labels
  can be incomplete).
- **Card numbers** are also reported for values that pass the Luhn check.
  Real card numbers always do, and the redactor requires it, but only about
  12% of the dataset's synthetic card numbers do; the all-cards row mostly
  measures the dataset.
- The dataset is synthetic. Formats are realistic, but real traffic will
  differ.

| File | Records | In git |
|---|---|---|
| `data/nemotron-pii-test-sample.jsonl` | 1,000 from the test split (fixed seed); compared in CI | yes |
| `data/external/nemotron-pii-test.jsonl` | the full test split, 100,000 | no |
| `data/external/nemotron-pii-train.jsonl` | the train split, 100,000, for developing patterns | no |

```bash
pip install pyarrow
python3 eval/fetch-nemotron-pii.py                  # full test split
python3 eval/fetch-nemotron-pii.py --split train    # for pattern work
cargo test --release -p guardrail-test-suite --test pii_eval -- --nocapture
```

Pattern changes follow the same rule as injection rules: develop on the
train split, report on the test split, and record the new baseline with
`GUARDRAIL_EVAL_UPDATE=1`. `GUARDRAIL_EVAL_DEV=1` prints train-split
results only, so pattern work never needs to look at the test split:

```bash
GUARDRAIL_EVAL_DEV=1 cargo test --release -p guardrail-test-suite --test pii_eval -- --nocapture
```

## Adding data

New labelled cases are the most useful contribution to this directory:
real injection attempts the rules miss, and harmless text they flag. Add
them as JSONL in `data/` with a source and licence that allow
redistribution, list the file here, add it to `datasets()` in the test, and
record a new baseline.
