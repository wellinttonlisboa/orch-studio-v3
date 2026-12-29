import {
  CircleAlert,
  CircleHelp,
  ClipboardCheck,
  type LucideIcon,
  Rocket,
  ShieldCheck,
} from "lucide-react";
import type { AttentionItem } from "@/domain/notifications/attentionItem";

type Look = { icon: LucideIcon; tone: string; action: "answer" | "review" | "error" | "release" };

const ASKS: Look = {
  icon: CircleHelp,
  tone: "text-status-blue bg-status-blue/12",
  action: "answer",
};
const REVIEW: Look = {
  icon: ClipboardCheck,
  tone: "text-status-amber bg-status-amber/12",
  action: "review",
};
const FAILED: Look = {
  icon: CircleAlert,
  tone: "text-status-rose bg-status-rose/12",
  action: "error",
};

const LOOKS: Record<string, Look> = {
  blocking_question: ASKS,
  agent_request: ASKS,
  pending_approval: {
    icon: ShieldCheck,
    tone: "text-status-amber bg-status-amber/12",
    action: "review",
  },
  failed_run: FAILED,
  failed_automation: FAILED,
  ready_to_release: {
    icon: Rocket,
    tone: "text-status-emerald bg-status-emerald/12",
    action: "release",
  },
};

/** How something that waits for the person shows, and what answers it. */
export function lookOf({ kind }: AttentionItem): Look {
  return LOOKS[kind] ?? REVIEW;
}
