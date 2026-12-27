import { createFileRoute } from "@tanstack/react-router";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { NewConversation } from "@/presentation/features/sessions/NewConversation";

export const Route = createFileRoute("/sessions/")({
  component: NewConversationPage,
});

function NewConversationPage() {
  const { activeProject } = useActiveProject();
  return activeProject ? (
    <NewConversation
      key={activeProject.id}
      projectId={activeProject.id}
      projectName={activeProject.displayName}
    />
  ) : null;
}
