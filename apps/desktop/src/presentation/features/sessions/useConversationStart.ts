import { useNavigate } from "@tanstack/react-router";
import { useState } from "react";
import type { SessionAgent } from "@/application/ports/agentSessionGateway";
import { useAgentInProject } from "@/application/useCases/agentSession/useAgentInProject";
import { useAgentSessions } from "@/application/useCases/agentSession/useAgentSessions";
import { useStartAgentSession } from "@/application/useCases/agentSession/useStartAgentSession";
import { useActionsOfProject } from "@/application/useCases/projectAction/useActionsOfProject";
import { useConversationDefaults } from "@/application/useCases/settings/useConversationDefaults";
import { useDetectedAgents } from "@/application/useCases/useDetectedAgents";
import { groupSessionsByDay } from "@/domain/agentSession/agentSession";
import type { NewMessage } from "@/domain/agentSession/attachment";
import { waitingForCopies } from "@/domain/projectAction/projectAction";
import { FIRST_PERMISSION, FIRST_SEPARATE_COPY } from "@/domain/settings/conversationDefaults";

/** Who answers the first message, where it works, and what has to be read before it begins. */
export function useConversationStart(projectId: string, message: () => NewMessage) {
  const navigate = useNavigate();
  const start = useStartAgentSession(projectId);
  const agents = useDetectedAgents();
  const sessions = useAgentSessions(projectId).data;
  const defaults = useConversationDefaults(projectId);
  const chosen = defaults.data?.inEffect;
  const [picked, setPicked] = useState<SessionAgent | null>(null);

  const installed = (agents.data?.agents ?? []).filter((agent) => agent.installed);
  const lastUsed = groupSessionsByDay(sessions ?? [], Date.now())[0]?.sessions[0]?.providerSlug;
  // The CLI of the settings, the one of the last conversation, or any that is here.
  const known =
    [chosen?.provider, lastUsed]
      .map((slug) => installed.find((agent) => agent.kind === slug))
      .find((agent) => agent !== undefined) ?? installed[0];
  const agent = picked ?? {
    providerSlug: known?.kind ?? "",
    permission: chosen?.permission ?? FIRST_PERMISSION,
  };

  // One that only reads cannot undo the work of another.
  const other = useAgentInProject(projectId, null, agent.permission !== "read_only");
  const copies = chosen?.separateCopy ?? FIRST_SEPARATE_COPY;
  const [wantsCopy, setWantsCopy] = useState(true);
  const separateCopy = other !== null && (copies === "ask" ? wantsCopy : copies === "always");

  // The copy is prepared before the agent begins, and what nobody let run would stop it there.
  const unread = waitingForCopies(useActionsOfProject(projectId));
  const [reading, setReading] = useState(false);

  const begin = () =>
    start.mutate(
      { message: message(), agent, separateCopy },
      {
        onSuccess: ({ id }) => navigate({ to: "/sessions/$sessionId", params: { sessionId: id } }),
      },
    );

  return {
    agent,
    setAgent: setPicked,
    hasNoCli: agents.data !== undefined && installed.length === 0,
    /** Whether a message may go now. */
    ready: !start.isPending && !defaults.isPending,
    send: () => (separateCopy && unread.length > 0 ? setReading(true) : begin()),
    place: {
      projectId,
      other,
      copies,
      wantsCopy,
      setWantsCopy,
      unread,
      reading,
      setReading,
      begin,
    },
  };
}

export type ConversationPlaceState = ReturnType<typeof useConversationStart>["place"];
