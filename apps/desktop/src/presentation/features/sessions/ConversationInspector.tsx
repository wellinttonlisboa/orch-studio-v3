import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { AgentItem, AgentUsage } from "@/domain/agentRun/agentRun";
import { type ChangedFile, planSteps } from "@/domain/agentRun/agentRunTimeline";
import type { AgentSession } from "@/domain/agentSession/agentSession";
import { RunFilesPane } from "@/presentation/components/agent-run/RunFilesPane";
import { RunPlanPane } from "@/presentation/components/agent-run/RunPlanPane";
import { UsagePane } from "@/presentation/components/agent-run/UsagePane";
import { Facts } from "@/presentation/components/ui/facts";
import { Pane } from "@/presentation/components/ui/pane";
import { ConversationCheckpoints } from "@/presentation/features/sessions/ConversationCheckpoints";
import { ConversationNotes } from "@/presentation/features/sessions/ConversationNotes";
import { useCliName } from "@/presentation/hooks/useCliName";

type ConversationInspectorProps = {
  projectId: string;
  session: AgentSession;
  model: string | null;
  usage: AgentUsage;
  /** What the last answer did, and the files that it changed. */
  items: AgentItem[];
  files: ChangedFile[];
  openPath: string | null;
  onOpenFile: (path: string) => void;
};

/** Facts of the conversation, and the ways back in it. */
export function ConversationInspector({
  projectId,
  session,
  model,
  usage,
  items,
  files,
  openPath,
  onOpenFile,
}: ConversationInspectorProps) {
  const { t } = useTranslation();
  const cliName = useCliName()(session.providerSlug);
  const steps = useMemo(() => planSteps(items), [items]);
  return (
    <aside
      aria-label={t("cardJourney.pane.inspector")}
      className="w-[272px] shrink-0 overflow-y-auto border-l border-border-hairline bg-surface-docked/70"
    >
      <Pane title={t("cardJourney.pane.agent")}>
        <Facts
          facts={[
            { label: t("cardJourney.pane.cli"), value: cliName },
            ...(model ? [{ label: t("cardJourney.pane.model"), value: model }] : []),
            {
              label: t("sessions.permission"),
              value: t(`sessions.permission.${session.permission}`),
            },
          ]}
        />
      </Pane>
      <UsagePane
        title={t("sessions.usage")}
        usage={usage}
        running={session.run !== null}
        cliName={cliName}
      />
      <RunPlanPane steps={steps} />
      <RunFilesPane files={files} openPath={openPath} onOpen={onOpenFile} />
      <ConversationCheckpoints projectId={projectId} session={session} />
      <ConversationNotes sessionId={session.id} />
    </aside>
  );
}
