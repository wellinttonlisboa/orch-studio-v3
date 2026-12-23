#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DESKTOP_ROOT="$(cd "$SCRIPT_DIR/../.." && pwd)"

cleanup() {
  if [[ -n "${ORCH_JOB_PID:-}" ]]; then
    kill "$ORCH_JOB_PID" 2>/dev/null || true
  fi
}
trap cleanup EXIT INT TERM

bash "$SCRIPT_DIR/start-orch-server.sh" &
ORCH_JOB_PID=$!

for _ in $(seq 1 160); do
  if curl -sf "http://127.0.0.1:9470/api/health" >/dev/null; then
    break
  fi
  sleep 0.25
done

cd "$DESKTOP_ROOT"
export VITE_ORCH_API_URL="http://127.0.0.1:9470"
if [[ "${ORCH_E2E_SKIP_BUILD:-}" != "1" ]]; then
  pnpm run build
fi
exec pnpm exec vite preview --host 127.0.0.1 --port 4173 --strictPort