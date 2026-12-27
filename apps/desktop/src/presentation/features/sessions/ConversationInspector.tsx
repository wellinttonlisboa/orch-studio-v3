import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { AgentItem, AgentUsage } from "@/domain/agentRun/agentRun";
import { planSteps } from "@/domain/agentRun/agentRunTimeline";
import type { AgentSession } from "@/domain/agentSession/agentSession";
import { RunPlanPane } from "@/presentation/components/agent-run/RunPlanPane";
import { UsagePane } from "@/presentation/components/agent-run/UsagePane";
import { Facts } from "@/presentation/components/ui/facts";
import { Pane } from "@/presentation/components/ui/pane";
import { ContextPane } from "@/presentation/features/sessions/ContextPane";
import { ConversationCheckpoints } from "@/presentation/features/sessions/ConversationCheckpoints";
import type { ConversationContext } from "@/presentation/features/sessions/conversationContext";
import { useCliName } from "@/presentation/hooks/useCliName";

type ConversationInspectorProps = {
  projectId: string;
  session: AgentSession;
  model: string | null;
  usage: AgentUsage;
  context: ConversationContext | null;
  /** What the last answer did. */
  items: AgentItem[];
};

/** Facts of the conversation, and the ways back in it. */
export function ConversationInspector({
  projectId,
  session,
  model,
  usage,
  context,
  items,
}: ConversationInspectorProps) {
  const { t } = useTranslation();
  const cliName = useCliName()(session.providerSlug);
  const steps = useMemo(() => planSteps(items), [items]);
  return (
    <>
      {context ? <ContextPane context={context} /> : null}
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
      <ConversationCheckpoints projectId={projectId} session={session} />
    </>
  );
}
