import { createFileRoute } from "@tanstack/react-router";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { Conversation } from "@/presentation/features/sessions/Conversation";

export const Route = createFileRoute("/sessions/$sessionId")({
  component: ConversationPage,
});

function ConversationPage() {
  const { sessionId } = Route.useParams();
  const { activeProjectId } = useActiveProject();
  return activeProjectId ? (
    // Each conversation has a draft and a place of reading of its own.
    <Conversation key={sessionId} projectId={activeProjectId} sessionId={sessionId} />
  ) : null;
}
