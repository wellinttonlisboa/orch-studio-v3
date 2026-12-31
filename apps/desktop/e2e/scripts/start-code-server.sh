#!/usr/bin/env bash
set -euo pipefail

: "${CODE_STUDIO_API_TOKEN:?}"

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
E2E_DIR="$(cd "$SCRIPT_DIR/.." && pwd)"
DATA_DIR="$E2E_DIR/.data"
if [[ "${CODE_STUDIO_E2E_FRESH_DATA:-}" == "1" ]]; then
  rm -rf "$DATA_DIR"
fi
export XDG_CONFIG_HOME="$DATA_DIR/xdg-config"
export HOME="$DATA_DIR/home"
mkdir -p "$XDG_CONFIG_HOME" "$HOME"

REPO_ROOT="$(cd "$E2E_DIR/../../.." && pwd)"
CS_BIN="$REPO_ROOT/target/debug/cs"
if [[ ! -x "$CS_BIN" ]]; then
  cargo build -p code-cli --manifest-path "$REPO_ROOT/Cargo.toml"
fi

PROJECT_DIR="$DATA_DIR/sample-project"
if [[ ! -d "$PROJECT_DIR/.git" ]]; then
  rm -rf "$PROJECT_DIR"
  mkdir -p "$PROJECT_DIR"
  git -C "$PROJECT_DIR" init -b main
  echo "# E2E sample project" >"$PROJECT_DIR/README.md"
  git -C "$PROJECT_DIR" -c user.email=e2e@code-studio.test -c user.name="Code Studio E2E" add README.md
  git -C "$PROJECT_DIR" -c user.email=e2e@code-studio.test -c user.name="Code Studio E2E" commit -m "init"
fi

export CODE_STUDIO_E2E_HOLD_RUNS="$DATA_DIR/hold-runs"
PATH="$SCRIPT_DIR/bin:$PATH" "$CS_BIN" serve --bind 127.0.0.1:9470 --allow-origin http://127.0.0.1:4173 --token-stdin <<<"$CODE_STUDIO_API_TOKEN" &
SERVER_PID=$!
trap 'kill "$SERVER_PID" 2>/dev/null || true' EXIT INT TERM

for _ in $(seq 1 120); do
  if curl -sf "http://127.0.0.1:9470/api/health" >/dev/null; then
    break
  fi
  sleep 0.25
done

curl -sf -X PUT "http://127.0.0.1:9470/api/settings" \
  -H "Authorization: Bearer $CODE_STUDIO_API_TOKEN" \
  -H "Content-Type: application/json" \
  -d '{"theme":"system","language":"en","developer_name":null,"developer_email":null,"developer_handle":null}' \
  >/dev/null || true

if [[ ! -d "$PROJECT_DIR/.code" ]]; then
  mkdir -p "$PROJECT_DIR/.code"
  cat >"$PROJECT_DIR/.code/project.toml" <<'TOML'
[git]
default_remote = "origin"
default_base_branch = "main"
TOML
fi

if [[ ! -f "$DATA_DIR/.seeded" ]]; then
  curl -sf -X POST "http://127.0.0.1:9470/api/projects" \
    -H "Authorization: Bearer $CODE_STUDIO_API_TOKEN" \
    -H "Content-Type: application/json" \
    -d "{\"path\":\"${PROJECT_DIR}\",\"display_name\":\"E2E Sample\",\"id\":\"e2e_sample\"}"
  curl -sf -X POST "http://127.0.0.1:9470/api/projects/e2e_sample/cards" \
    -H "Authorization: Bearer $CODE_STUDIO_API_TOKEN" \
    -H "Content-Type: application/json" \
    -d '{"title":"Quoted \"card\" & FTS`probe`"}'
  curl -sf -X POST "http://127.0.0.1:9470/api/index/rebuild" \
    -H "Authorization: Bearer $CODE_STUDIO_API_TOKEN" \
    -H "Content-Type: application/json" \
    -d "{}"
  touch "$DATA_DIR/.seeded"
fi

wait "$SERVER_PID"