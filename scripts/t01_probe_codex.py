"""T01: read Codex rate-limit field presence without printing private values."""

import json
import select
import subprocess
import time


try:
    process = subprocess.Popen(
        ["codex", "app-server"],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL,
        text=True,
        bufsize=1,
    )
except OSError as exc:
    print(f"probe_error={type(exc).__name__}")
    raise SystemExit(1)

def send(message):
    process.stdin.write(json.dumps(message) + "\n")
    process.stdin.flush()


def receive(identifier):
    deadline = time.monotonic() + 15
    while time.monotonic() < deadline:
        ready, _, _ = select.select([process.stdout], [], [], 0.5)
        if not ready:
            continue
        line = process.stdout.readline()
        if not line:
            break
        try:
            message = json.loads(line)
        except json.JSONDecodeError:
            continue
        if message.get("id") == identifier:
            return message
    return None


try:
    send({"id": 1, "method": "initialize", "params": {"clientInfo": {"name": "quotabar-spike", "version": "0.0.0"}}})
    initialization = receive(1)
    if not initialization or "error" in initialization:
        print("initialization=failed")
        raise SystemExit(1)
    send({"method": "initialized", "params": {}})
    send({"id": 2, "method": "account/rateLimits/read", "params": {}})
    response = receive(2)
finally:
    process.terminate()
    try:
        process.wait(timeout=2)
    except subprocess.TimeoutExpired:
        process.kill()

if not response:
    print("rate_limits_response=absent")
    raise SystemExit(1)

if "error" in response:
    error = response["error"]
    print(f"rate_limits_error_code={error.get('code', 'unknown')}")
    raise SystemExit(1)

payload = response.get("result", {})
print("rate_limits_response=present")
print("top_level_fields=" + ",".join(sorted(payload)))
limits = payload.get("rateLimits") or {}
print("rate_limit_fields=" + ",".join(sorted(limits)))


def timestamp_unit(value):
    if isinstance(value, bool) or not isinstance(value, (int, float)):
        return type(value).__name__
    if 1_000_000_000 <= value < 100_000_000_000:
        return "unix_seconds_candidate"
    if 1_000_000_000_000 <= value < 100_000_000_000_000:
        return "unix_milliseconds_candidate"
    return "numeric_unknown_scale"


for name in ("primary", "secondary"):
    window = limits.get(name) or {}
    print(f"{name}_fields=" + ",".join(sorted(window)))
    if "resetsAt" in window:
        print(f"{name}_resetsAt_unit={timestamp_unit(window['resetsAt'])}")
