import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { AgentItem } from "@/domain/agentRun/agentRun";
import { runTimeline } from "@/domain/agentRun/agentRunTimeline";
import { TimelineEntries } from "@/presentation/components/agent-run/TimelineEntries";

/** The helpers of the agent, each with what it did. */
export function SubagentsTab({ items }: { items: AgentItem[] }) {
  const { t } = useTranslation();
  const entries = useMemo(
    () =>
      runTimeline(items).filter(
        (entry) => entry.type === "item" && entry.item.kind.type === "subagent",
      ),
    [items],
  );
  if (entries.length === 0) {
    return <p className="p-3 text-[13px] text-text-secondary">{t("sidePanel.noSubagents")}</p>;
  }
  return (
    <div className="space-y-1 p-2">
      <TimelineEntries entries={entries} />
    </div>
  );
}
