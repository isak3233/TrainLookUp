#!/usr/bin/env bash
# Build and run the TrainLookUp server in the background.
# Usage: ./run.sh start|stop|restart|status
set -u
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"

PID_FILE=data/server.pid
LOG_FILE=data/server.log
BIN=server/target/release/trainlookup-server

is_running() {
  [ -f "$PID_FILE" ] && kill -0 "$(cat "$PID_FILE")" 2>/dev/null
}

start() {
  if is_running; then
    echo "Already running (pid $(cat "$PID_FILE"))"
    return 0
  fi
  cargo build --release --manifest-path server/Cargo.toml || { echo "Build failed"; return 1; }
  mkdir -p data
  nohup "$BIN" >> "$LOG_FILE" 2>&1 &
  echo $! > "$PID_FILE"
  sleep 1
  if is_running; then
    echo "Started (pid $(cat "$PID_FILE")), log: $LOG_FILE"
  else
    echo "Failed to start, see $LOG_FILE"
    rm -f "$PID_FILE"
    return 1
  fi
}

stop() {
  if ! is_running; then
    echo "Not running"
    rm -f "$PID_FILE"
    return 0
  fi
  pid=$(cat "$PID_FILE")
  kill "$pid"
  for _ in $(seq 1 20); do
    kill -0 "$pid" 2>/dev/null || break
    sleep 0.5
  done
  kill -0 "$pid" 2>/dev/null && kill -9 "$pid"
  rm -f "$PID_FILE"
  echo "Stopped"
}

status() {
  if is_running; then
    echo "Running (pid $(cat "$PID_FILE"))"
  else
    echo "Not running"
  fi
  curl -s --max-time 5 http://127.0.0.1:8090/api/health || echo "(no response from /api/health)"
  echo
}

case "${1:-}" in
  start) start ;;
  stop) stop ;;
  restart) stop; start ;;
  status) status ;;
  *) echo "Usage: $0 start|stop|restart|status"; exit 1 ;;
esac
