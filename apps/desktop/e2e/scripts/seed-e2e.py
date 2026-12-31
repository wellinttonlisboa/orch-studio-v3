#!/usr/bin/env python3
"""Seed two projects and cards across the five board columns."""

from __future__ import annotations

import json
import os
import sys
import time
import urllib.error
import urllib.request

API = "http://127.0.0.1:9470"
TOKEN = os.environ["CODE_STUDIO_API_TOKEN"]
HOLD = os.environ.get("CODE_STUDIO_E2E_HOLD_RUNS", "")


def call(method: str, path: str, body: object | None = None) -> object:
    data = None if body is None else json.dumps(body).encode()
    request = urllib.request.Request(
        f"{API}{path}",
        data=data,
        method=method,
        headers={
            "Authorization": f"Bearer {TOKEN}",
            "Content-Type": "application/json",
        },
    )
    try:
        with urllib.request.urlopen(request) as response:
            raw = response.read()
            return json.loads(raw) if raw else None
    except urllib.error.HTTPError as error:
        detail = error.read().decode()
        raise RuntimeError(f"{method} {path} -> {error.code}: {detail}") from error


def create_card(project: str, title: str) -> str:
    card = call("POST", f"/api/projects/{project}/cards", {"title": title})
    assert isinstance(card, dict)
    return str(card["id"])


def save_artifact(project: str, card: str, path: str, content: str) -> None:
    call(
        "PUT",
        f"/api/projects/{project}/cards/{card}/artifacts",
        {"relative_path": path, "content": content},
    )


def transition(project: str, card: str, stage: str) -> None:
    call(
        "POST",
        f"/api/projects/{project}/cards/{card}/journey/transition",
        {"stage": stage},
    )


def start_run(project: str, card: str, title: str) -> None:
    call(
        "POST",
        f"/api/projects/{project}/cards/{card}/runs",
        {
            "prompt": title,
            "provider_slug": "claude_code",
            "permission_ceiling": "approval_required",
        },
    )


def deliver(project: str, card: str) -> None:
    for stage in ("plan", "tasks", "implement", "review", "release"):
        transition(project, card, stage)
    call("POST", f"/api/projects/{project}/cards/{card}/gates/approve", {"gate": "verdict"})
    call(
        "POST",
        f"/api/projects/{project}/cards/{card}/rollout/deployment",
        {
            "environment": "homolog",
            "version": "1.0.0-rc1",
            "feature_flag": "e2e.flag",
            "rollout_percentage": 100,
            "pipeline_url": None,
            "status": "deployed",
            "notes": "seed",
        },
    )
    rollout = call("GET", f"/api/projects/{project}/cards/{card}/rollout")
    assert isinstance(rollout, dict)
    for item in rollout.get("validations") or []:
        call(
            "POST",
            f"/api/projects/{project}/cards/{card}/rollout/validation",
            {"validation_id": item["id"], "status": "passed", "evidence_note": "ok"},
        )
    call("POST", f"/api/projects/{project}/cards/{card}/rollout/promote", {})
    call(
        "POST",
        f"/api/projects/{project}/cards/{card}/rollout/deployment",
        {
            "environment": "production",
            "version": "1.0.0",
            "feature_flag": "e2e.flag",
            "rollout_percentage": 100,
            "pipeline_url": None,
            "status": "deployed",
            "notes": "seed",
        },
    )
    call(
        "POST",
        f"/api/projects/{project}/cards/{card}/rollout/complete",
        {"postmortem_summary": None},
    )


def columns(project: str) -> dict[str, int]:
    board = call("GET", f"/api/projects/{project}/board")
    assert isinstance(board, dict)
    counts: dict[str, int] = {}
    for card in board.get("cards") or []:
        column = card.get("board_column") or "waiting"
        counts[column] = counts.get(column, 0) + 1
    return counts


def main() -> int:
    sample = "e2e_sample"
    quoted = create_card(sample, 'Quoted "card" & FTS`probe`')
    waiting = create_card(sample, "Pix QR expiration window")
    create_card(sample, "Kafka DLT alert routing")
    clarify = create_card(sample, "Webhook idempotency guard")
    gate = create_card(sample, "Homolog deploy approval")
    working_a = create_card(sample, "Pix Automatico retries")
    working_b = create_card(sample, "Outbox dispatcher retries")
    review_a = create_card(sample, "Bankslip PDF layout fix")
    review_b = create_card(sample, "Pix settlement events")
    done_a = create_card(sample, "Keycloak token cache TTL")
    done_b = create_card(sample, "Outbox cleanup job")

    save_artifact(
        sample,
        clarify,
        "spec.md",
        "# Webhook idempotency guard\n\n[NEEDS CLARIFICATION] confirm the retry header\n",
    )
    save_artifact(
        sample,
        gate,
        "spec.md",
        "# Homolog deploy approval\n\n[NEEDS CLARIFICATION] confirm the deploy window\n",
    )

    if HOLD:
        with open(HOLD, "w", encoding="utf-8") as handle:
            handle.write("e2e-hold")
        start_run(sample, working_a, "Pix Automatico retries")
        start_run(sample, working_b, "Outbox dispatcher retries")
        time.sleep(0.6)

    for card in (done_a, done_b):
        try:
            deliver(sample, card)
        except RuntimeError as error:
            print(f"done seed skipped for {card}: {error}", file=sys.stderr)

    agency_dir = sys.argv[1]
    call(
        "POST",
        "/api/projects",
        {"path": agency_dir, "display_name": "E2E Agency", "id": "e2e_agency"},
    )
    create_card("e2e_agency", "Agency onboarding checklist")
    create_card("e2e_agency", "Agency invoice export")
    create_card("e2e_agency", "Agency webhook retries")

    call("POST", "/api/index/rebuild", {})
    print(json.dumps({"quoted": quoted, "waiting": waiting, "columns": columns(sample)}))
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
