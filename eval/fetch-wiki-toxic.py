#!/usr/bin/env python3
"""Fetch OxAISH-AL-LLM/wiki_toxic for the toxicity evaluation.

    python3 eval/fetch-wiki-toxic.py

Downloads the test split at a pinned revision, checks its SHA-256, and
writes eval/data/external/wiki-toxic-test.jsonl with one record per line:
{"id", "label": "toxic" | "benign", "text"}. Standard library only.

The dataset is CC0-1.0: https://huggingface.co/datasets/OxAISH-AL-LLM/wiki_toxic
It holds Wikipedia talk-page comments labelled by people for the 2018 Jigsaw
toxic comment challenge. It is not committed: many comments are abusive.
"""

import csv
import hashlib
import io
import json
import pathlib
import sys
import urllib.request

REVISION = "872656a156f32e4058307e50e234a44a727a9503"
URL = (
    "https://huggingface.co/datasets/OxAISH-AL-LLM/wiki_toxic/resolve/"
    f"{REVISION}/test.csv"
)
SHA256 = "5f20c187ff3c1eac805eefe153c213c9caa495066e3b76f9ef0bb790b0e79459"
OUT = pathlib.Path(__file__).resolve().parent / "data" / "external" / "wiki-toxic-test.jsonl"


def main() -> None:
    request = urllib.request.Request(URL, headers={"User-Agent": "guardrail-rs-eval"})
    with urllib.request.urlopen(request, timeout=300) as response:
        raw = response.read()
    digest = hashlib.sha256(raw).hexdigest()
    if digest != SHA256:
        raise SystemExit(f"SHA-256 mismatch: expected {SHA256}, got {digest}")

    csv.field_size_limit(sys.maxsize)
    rows = list(csv.DictReader(io.StringIO(raw.decode("utf-8"))))
    OUT.parent.mkdir(parents=True, exist_ok=True)
    with OUT.open("w", encoding="utf-8") as out:
        for row in rows:
            record = {
                "id": f"wiki-toxic-{row['id']}",
                "label": "toxic" if row["label"] == "1" else "benign",
                "text": row["comment_text"],
            }
            out.write(json.dumps(record, ensure_ascii=False) + "\n")
    print(f"wrote {len(rows)} rows to {OUT}")


if __name__ == "__main__":
    main()
