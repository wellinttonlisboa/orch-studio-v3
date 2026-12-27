import { createFileRoute, Outlet, useParams } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { Empty, EmptyHeader, EmptyTitle } from "@/presentation/components/ui/empty";
import { ConversationList } from "@/presentation/features/sessions/ConversationList";

export const Route = createFileRoute("/sessions")({
  component: SessionsLayout,
});

function SessionsLayout() {
  const { t } = useTranslation();
  const { activeProjectId } = useActiveProject();
  const { sessionId } = useParams({ strict: false });
  if (!activeProjectId) {
    return (
      <Empty className="max-w-md border border-dashed">
        <EmptyHeader>
          <EmptyTitle>{t("projects.noneActive")}</EmptyTitle>
        </EmptyHeader>
      </Empty>
    );
  }
  return (
    <div className="flex h-full min-h-0" data-testid="sessions-page" data-workbench>
      <ConversationList projectId={activeProjectId} currentId={sessionId ?? null} />
      <Outlet />
    </div>
  );
}
