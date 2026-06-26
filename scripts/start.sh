#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN_PATH="${BIN_PATH:-$ROOT_DIR/remoterun-server}"
PID_DIR="$ROOT_DIR/run"
LOG_DIR="$ROOT_DIR/logs"
PID_FILE="$PID_DIR/remoterun-server.pid"
LOG_FILE="$LOG_DIR/remoterun-server.log"
HOST="${HOST:-0.0.0.0}"
PORT="${PORT:-8080}"

mkdir -p "$PID_DIR" "$LOG_DIR"

if [[ -f "$PID_FILE" ]]; then
  OLD_PID="$(cat "$PID_FILE")"
  if kill -0 "$OLD_PID" >/dev/null 2>&1; then
    echo "[start] process already running, pid=$OLD_PID"
    exit 1
  fi
  rm -f "$PID_FILE"
fi

if [[ ! -x "$BIN_PATH" ]]; then
  echo "[start] binary not found or not executable: $BIN_PATH"
  exit 1
fi

if [[ $# -lt 1 ]]; then
  echo "[start] usage: $0 <password>"
  exit 1
fi

PASSWORD="$1"

nohup "$BIN_PATH" --pwd "$PASSWORD" --host "$HOST" --port "$PORT" >>"$LOG_FILE" 2>&1 &
PID=$!
echo "$PID" > "$PID_FILE"

sleep 1

if kill -0 "$PID" >/dev/null 2>&1; then
  echo "[start] started successfully, pid=$PID, log=$LOG_FILE"
else
  echo "[start] failed to start, check log: $LOG_FILE"
  exit 1
fi
