#!/usr/bin/env bash
set -euo pipefail

: "${ORCH_API_TOKEN:?}"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
E2E_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
DATA_DIR="$E2E_DIR/.data"
if [[ "${ORCH_E2E_FRESH_DATA:-}" == "1" ]]; then
  rm -rf "$DATA_DIR"
fi
export XDG_CONFIG_HOME="$DATA_DIR/xdg-config"
export HOME="$DATA_DIR/home"
export ORCH_REVIEW_CHECKS_STUB=1
export ORCH_VERIFICATION_STUB=1
export ORCH_STAGE_HOOK_STUB=1
mkdir -p "$XDG_CONFIG_HOME" "$HOME"

REPO_ROOT="$(cd "$E2E_DIR/../../.." && pwd)"
ORCH_BIN="$REPO_ROOT/target/debug/orch"
if [[ ! -x "$ORCH_BIN" ]]; then
  cargo build -p orch-cli --manifest-path "$REPO_ROOT/Cargo.toml"
fi

PROJECT_DIR="$DATA_DIR/sample-project"
if [[ ! -d "$PROJECT_DIR/.git" ]]; then
  rm -rf "$PROJECT_DIR"
  mkdir -p "$PROJECT_DIR"
  git -C "$PROJECT_DIR" init -b main
  echo "# E2E sample project" >"$PROJECT_DIR/README.md"
  git -C "$PROJECT_DIR" -c user.email=e2e@orch.test -c user.name="Orch E2E" add README.md
  git -C "$PROJECT_DIR" -c user.email=e2e@orch.test -c user.name="Orch E2E" commit -m "init"
fi

"$ORCH_BIN" serve --bind 127.0.0.1:9470 --allow-origin http://127.0.0.1:4173 --token-stdin <<<"$ORCH_API_TOKEN" &
SERVER_PID=$!
trap 'kill "$SERVER_PID" 2>/dev/null || true' EXIT INT TERM

for _ in $(seq 1 120); do
  if curl -sf "http://127.0.0.1:9470/api/health" >/dev/null; then
    break
  fi
  sleep 0.25
done

curl -sf -X PUT "http://127.0.0.1:9470/api/settings" \
  -H "Authorization: Bearer $ORCH_API_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"theme":"system","language":"en","developer_name":null,"developer_email":null,"developer_handle":null,"global_agent_kind":null,"stage_agent_kinds":{}}' \
  >/dev/null || true

if [[ ! -d "$PROJECT_DIR/.orch-v3" ]]; then
  mkdir -p "$PROJECT_DIR/.orch-v3"
  cat >"$PROJECT_DIR/.orch-v3/project.toml" <<'TOML'
[git]
default_remote = "origin"
default_base_branch = "main"
TOML
fi

if [[ ! -f "$DATA_DIR/.seeded" ]]; then
  curl -sf -X POST "http://127.0.0.1:9470/api/projects" \
    -H "Authorization: Bearer $ORCH_API_TOKEN" \
    -H "Content-Type: application/json" \
    -d "{\"path\":\"${PROJECT_DIR}\",\"display_name\":\"E2E Sample\",\"id\":\"e2e_sample\"}"
  curl -sf -X POST "http://127.0.0.1:9470/api/projects/e2e_sample/board/cards" \
    -H "Authorization: Bearer $ORCH_API_TOKEN" \
    -H "Content-Type: application/json" \
    -d '{"title":"Quoted \"card\" & FTS`probe`"}'
  curl -sf -X POST "http://127.0.0.1:9470/api/index/rebuild" \
    -H "Authorization: Bearer $ORCH_API_TOKEN" \
    -H "Content-Type: application/json" \
    -d "{}"
  touch "$DATA_DIR/.seeded"
fi

wait "$SERVER_PID"