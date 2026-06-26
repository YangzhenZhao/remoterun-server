#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
PID_FILE="$ROOT_DIR/run/remoterun-server.pid"

if [[ ! -f "$PID_FILE" ]]; then
  echo "[stop] pid file not found, process may already be stopped"
  exit 1
fi

PID="$(cat "$PID_FILE")"

if ! kill -0 "$PID" >/dev/null 2>&1; then
  rm -f "$PID_FILE"
  echo "[stop] process is not running, cleaned stale pid file"
  exit 0
fi

kill "$PID"

for _ in {1..10}; do
  if ! kill -0 "$PID" >/dev/null 2>&1; then
    rm -f "$PID_FILE"
    echo "[stop] stopped successfully, pid=$PID"
    exit 0
  fi
  sleep 1
done

echo "[stop] graceful stop timed out, sending SIGKILL to pid=$PID"
kill -9 "$PID"
rm -f "$PID_FILE"
echo "[stop] stopped successfully after SIGKILL, pid=$PID"
