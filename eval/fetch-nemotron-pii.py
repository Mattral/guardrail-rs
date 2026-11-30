#!/usr/bin/env python3
"""Fetch nvidia/Nemotron-PII for the PII evaluation.

    pip install pyarrow                      # the dataset is published as parquet
    python3 eval/fetch-nemotron-pii.py                    # full test split
    python3 eval/fetch-nemotron-pii.py --split train      # for developing patterns
    python3 eval/fetch-nemotron-pii.py --sample 1000      # the committed CI sample

Downloads one split at a pinned revision, checks its SHA-256, and writes
JSONL with one record per line:

    {"id", "locale", "text", "spans": [{"start", "end", "label"}]}

Span offsets are converted from the dataset's character offsets to UTF-8
byte offsets, which is what the Rust evaluation uses. Labels and text are
unchanged.

Without --sample, output goes to eval/data/external/ (not committed). With
--sample N (test split only), N records are drawn with a fixed seed and
written to eval/data/nemotron-pii-test-sample.jsonl, the committed file.

Nemotron-PII is CC-BY-4.0: https://huggingface.co/datasets/nvidia/Nemotron-PII
"""

import argparse
import ast
import hashlib
import json
import pathlib
import random
import tempfile
import urllib.request

REVISION = "b70ffaf5ff39e079776134c5bf4381f00a9fd1ed"
SHA256 = {
    "test": "1a4b0512ecb5370f0992d29d0f9c07351e6de13f0d7ea33bb18cecb984780247",
    "train": "9cb1a88c339ab84ddbc35ccdde4f6bb713300f5585881f9e02b8db1e0dfdbece",
}
SAMPLE_SEED = 20261130
EVAL = pathlib.Path(__file__).resolve().parent


def download(split: str, allow_unpinned: bool) -> bytes:
    url = (
        "https://huggingface.co/datasets/nvidia/Nemotron-PII/resolve/"
        f"{REVISION}/data/{split}-00000-of-00001.parquet"
    )
    request = urllib.request.Request(url, headers={"User-Agent": "guardrail-rs-eval"})
    with urllib.request.urlopen(request, timeout=300) as response:
        raw = response.read()
    digest = hashlib.sha256(raw).hexdigest()
    expected = SHA256[split]
    if expected is None:
        if not allow_unpinned:
            raise SystemExit(f"no pinned SHA-256 for {split}; got {digest}. "
                             "Pass --allow-unpinned to accept it.")
        print(f"{split} SHA-256: {digest}")
    elif digest != expected:
        raise SystemExit(f"SHA-256 mismatch: expected {expected}, got {digest}")
    return raw


def byte_offsets(text: str, start: int, end: int) -> tuple[int, int]:
    return len(text[:start].encode()), len(text[:end].encode())


def convert(rows: list[dict], split: str) -> list[dict]:
    out = []
    for row in rows:
        spans = ast.literal_eval(row["spans"]) if isinstance(row["spans"], str) else row["spans"]
        converted = []
        for span in spans:
            start, end = byte_offsets(row["text"], span["start"], span["end"])
            converted.append({"start": start, "end": end, "label": span["label"]})
        out.append({
            "id": f"nemotron-{split}-{row['uid']}",
            "locale": row["locale"],
            "text": row["text"],
            "spans": converted,
        })
    return out


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--split", choices=["test", "train"], default="test")
    parser.add_argument("--sample", type=int, default=0)
    parser.add_argument("--allow-unpinned", action="store_true")
    args = parser.parse_args()
    if args.sample and args.split != "test":
        raise SystemExit("--sample is for the test split")

    import pyarrow.parquet as pq  # only needed here

    raw = download(args.split, args.allow_unpinned)
    with tempfile.NamedTemporaryFile(suffix=".parquet") as tmp:
        tmp.write(raw)
        tmp.flush()
        rows = pq.read_table(tmp.name, columns=["uid", "locale", "text", "spans"]).to_pylist()
    rows.sort(key=lambda r: r["uid"])
    if args.sample:
        rows = sorted(random.Random(SAMPLE_SEED).sample(rows, args.sample), key=lambda r: r["uid"])
        path = EVAL / "data" / "nemotron-pii-test-sample.jsonl"
    else:
        path = EVAL / "data" / "external" / f"nemotron-pii-{args.split}.jsonl"
    path.parent.mkdir(parents=True, exist_ok=True)
    with path.open("w", encoding="utf-8") as f:
        for record in convert(rows, args.split):
            f.write(json.dumps(record, ensure_ascii=False) + "\n")
    print(f"wrote {len(rows)} records to {path}")


if __name__ == "__main__":
    main()
