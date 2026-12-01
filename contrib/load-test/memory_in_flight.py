"""Peak memory of the proxy with N requests in flight (Linux).

Starts target/release/guardrail (build it with `--features onnx` for
--onnx 1) and mock_upstream_modes.py, warms up, then sends N requests at
once, --repeat times, and prints one JSON line per wave: the proxy's
resident memory before the wave and its peak (VmHWM, reset before each
wave). See docs/benchmarks.md, "Memory per request in flight".

    python3 -I contrib/load-test/memory_in_flight.py --n 16 --kind image \
        --upstream delay:2 --cpus 0-1 --onnx 0 --repeat 30

--kind     text: one user message filling the body cap; image: a short
           message and a base64 image filling it (forwarded upstream,
           as no stage tokenizes images); small: a one-line message
--upstream immediate | delay:<s> (answer after s seconds) |
           sse:<s> (stream for s seconds; use with --stream)
--wave2    send a second wave of N once every first-wave response has
           started, to see whether their places' memory was freed
"""
import argparse, base64, http.client, json, os, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
REPO = os.path.dirname(os.path.dirname(HERE))
BIN = os.path.join(REPO, "target/release/guardrail")

ap = argparse.ArgumentParser()
ap.add_argument("--n", type=int, required=True)
ap.add_argument("--kind", default="text")
ap.add_argument("--upstream", default="immediate")
ap.add_argument("--cpus", default="")
ap.add_argument("--sessions", type=int, default=0)
ap.add_argument("--intra", type=int, default=2)
ap.add_argument("--onnx", type=int, default=1)
ap.add_argument("--limit", type=int, default=0)
ap.add_argument("--stream", action="store_true")
ap.add_argument("--wave2", action="store_true", help="second wave of N once wave 1 responses start")
ap.add_argument("--body-mib", type=float, default=10)
ap.add_argument("--repeat", type=int, default=1)
ap.add_argument("--port", type=int, default=8095)
ap.add_argument("--up", type=int, default=9095)
a = ap.parse_args()
MAX_BODY = int(a.body_mib * 1024 * 1024)


def body(kind, stream):
    head = {"model": "m", "stream": stream}
    if kind == "small":
        msgs = [{"role": "user", "content": "Please summarize the attached quarterly report for the team."}]
        return json.dumps({**head, "messages": msgs}).encode()
    budget = MAX_BODY - 512
    if kind == "text":
        s = "Please summarize the attached quarterly report for the team. "
        content = (s * (budget // len(s) + 1))[:budget]
        msgs = [{"role": "user", "content": content}]
    elif kind == "image":
        raw = os.urandom(budget * 3 // 4)
        b64 = base64.b64encode(raw).decode()[:budget]
        msgs = [{"role": "user", "content": [
            {"type": "text", "text": "What is in this image?"},
            {"type": "image_url", "image_url": {"url": "data:image/png;base64," + b64}}]}]
    else:
        raise SystemExit(kind)
    b = json.dumps({**head, "messages": msgs}).encode()
    assert len(b) <= MAX_BODY, len(b)
    return b


def status_kb(pid, key):
    with open(f"/proc/{pid}/status") as f:
        for line in f:
            if line.startswith(key):
                return int(line.split()[1])


HEADS = set()


def post(port, data, out, i):
    t0 = time.monotonic()
    try:
        c = http.client.HTTPConnection("127.0.0.1", port, timeout=300)
        c.request("POST", "/v1/chat/completions", body=data, headers={"content-type": "application/json"})
        r = c.getresponse()
        t_head = time.monotonic() - t0
        HEADS.add(i)
        r.read()
        out[i] = (r.status, t_head, time.monotonic() - t0)
        c.close()
    except Exception as e:  # noqa
        out[i] = (f"err:{type(e).__name__}", 0, time.monotonic() - t0)


work = tempfile.mkdtemp()
cfg = f"""
[server]
host = "127.0.0.1"
port = {a.port}
max_concurrent_requests = {a.limit}
max_body_size_bytes = {MAX_BODY}
[upstream]
url = "http://127.0.0.1:{a.up}"
timeout_secs = 300
[observability]
log_level = "error"
"""
if a.onnx:
    m = os.path.join(REPO, "models")
    cfg += f"""
[stages.onnx_injection]
enabled = true
model_path = "{m}/prompt-injection/model.onnx"
tokenizer_path = "{m}/prompt-injection/tokenizer.json"
[stages.toxicity]
enabled = true
model_path = "{m}/toxicity/model.onnx"
tokenizer_path = "{m}/toxicity/tokenizer.json"
[onnx]
sessions = {a.sessions}
intra_threads = {a.intra}
"""
open(f"{work}/g.toml", "w").write(cfg)

procs = []
try:
    procs.append(subprocess.Popen([sys.executable, "-I", os.path.join(HERE, "mock_upstream_modes.py"), str(a.up), a.upstream]))
    pin = ["taskset", "-c", a.cpus] if a.cpus else []
    proxy = subprocess.Popen(pin + [BIN, "run", "--config", f"{work}/g.toml"])
    procs.append(proxy)
    for _ in range(600):
        try:
            c = http.client.HTTPConnection("127.0.0.1", a.port, timeout=2); c.request("GET", "/healthz")
            if c.getresponse().status == 200:
                break
        except OSError:
            time.sleep(0.2)
        if proxy.poll() is not None:
            raise SystemExit("proxy exited")
    data = body(a.kind, a.stream)
    small = body("small", False)
    # warm-up: models, allocator arenas
    w = [None] * 2
    post(a.port, small, w, 0); post(a.port, data, w, 1)
    idle_rss = status_kb(proxy.pid, "VmRSS")
    for rep in range(a.repeat):
        time.sleep(0.3)
        open(f"/proc/{proxy.pid}/clear_refs", "w").write("5")
        base = status_kb(proxy.pid, "VmRSS")
        HEADS.clear()
        res = [None] * (a.n * (2 if a.wave2 else 1))
        t0 = time.monotonic()
        ths = [threading.Thread(target=post, args=(a.port, data, res, i)) for i in range(a.n)]
        for t in ths: t.start()
        wave1_peak = None
        if a.wave2:
            # wait until every wave-1 response has started (all places released)
            while not all(i in HEADS for i in range(a.n)):
                time.sleep(0.05)
            time.sleep(0.5)
            wave1_peak = status_kb(proxy.pid, "VmHWM") - base
            rss_mid = status_kb(proxy.pid, "VmRSS") - base
            ths2 = [threading.Thread(target=post, args=(a.port, data, res, a.n + i)) for i in range(a.n)]
            for t in ths2: t.start()
            ths += ths2
        for t in ths: t.join()
        wall = time.monotonic() - t0
        peak = status_kb(proxy.pid, "VmHWM")
        codes = {}
        for r in res:
            codes[str(r[0])] = codes.get(str(r[0]), 0) + 1
        out = dict(n=a.n, kind=a.kind, upstream=a.upstream, cpus=a.cpus or "all", sessions=a.sessions,
                   intra=a.intra, onnx=a.onnx, limit=a.limit, stream=a.stream, rep=rep,
                   idle_rss_mib=round(idle_rss / 1024), base_rss_mib=round(base / 1024),
                   peak_rss_mib=round(peak / 1024), rise_mib=round((peak - base) / 1024),
                   end_rss_mib=round(status_kb(proxy.pid, "VmRSS") / 1024),
                   codes=codes, wall_s=round(wall, 2),
                   max_total_s=round(max(r[2] for r in res), 2))
        if a.wave2:
            out.update(wave1_rise_mib=round(wave1_peak / 1024), rss_between_waves_mib=round(rss_mid / 1024))
        print(json.dumps(out), flush=True)
finally:
    for p in procs:
        p.terminate()
    for p in procs:
        p.wait()
    import shutil; shutil.rmtree(work, ignore_errors=True)
