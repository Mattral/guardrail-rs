#!/usr/bin/env bash
# Peak memory of the proxy across a SIGHUP reload, with both ONNX stages
# on 2 CPUs (Linux). See docs/benchmarks.md, "Memory during a reload".
#
#   cargo build --release -p guardrail-cli --features onnx
#   contrib/load-test/reload-memory.sh target/release/guardrail threshold
#
# CHANGE: threshold (onnx_injection threshold 0.85 -> 0.5) or
#         sessions ([onnx] sessions 1 -> 2, so both models load again)
set -euo pipefail
cd "$(dirname "$0")/../.."
BIN=$(realpath "$1"); CHANGE=$2; M=$(realpath "${MODELS:-models}"); PORT=${PORT:-8099}
work=$(mktemp -d); trap 'kill $pid 2>/dev/null; wait 2>/dev/null; rm -rf $work' EXIT
cfg() { cat <<T
[server]
host = "127.0.0.1"
port = $PORT
[upstream]
url = "http://127.0.0.1:9"
[pipeline]
on_error = "allow"
[onnx]
sessions = $2
intra_threads = 2
[stages.onnx_injection]
enabled = true
threshold = $1
model_path = "$M/prompt-injection/model.onnx"
tokenizer_path = "$M/prompt-injection/tokenizer.json"
[stages.toxicity]
enabled = true
model_path = "$M/toxicity/model.onnx"
tokenizer_path = "$M/toxicity/tokenizer.json"
[observability]
log_level = "warn"
T
}
cfg 0.85 1 > $work/g.toml
taskset -c 0-1 $BIN run --config $work/g.toml 2>/dev/null & pid=$!
until curl -fs http://127.0.0.1:$PORT/healthz >/dev/null; do sleep 0.3; done
kb() { awk "/^$1/{print \$2}" /proc/$pid/status; }
sleep 1; echo 5 > /proc/$pid/clear_refs; before=$(kb VmRSS)
if [ "$CHANGE" = threshold ]; then cfg 0.5 1 > $work/g.toml; else cfg 0.85 2 > $work/g.toml; fi
kill -HUP $pid; sleep 20
echo "$(basename $BIN) $CHANGE: before $((before/1024)) MiB, peak during reload $(( $(kb VmHWM)/1024 )) MiB, after $(( $(kb VmRSS)/1024 )) MiB"
