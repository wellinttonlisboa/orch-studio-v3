import { createFileRoute } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { Empty, EmptyHeader, EmptyTitle } from "@/presentation/components/ui/empty";
import { CardJourneyFeature } from "@/presentation/features/card-journey/CardJourneyFeature";
import { ChatIdeFeature } from "@/presentation/features/chat-ide/ChatIdeFeature";

type CardJourneySearch = {
  tab?: string;
  view?: "chat";
  focus?: "approval";
};

export const Route = createFileRoute("/board/$cardId")({
  validateSearch: (search: Record<string, unknown>): CardJourneySearch => ({
    tab: typeof search.tab === "string" ? search.tab : undefined,
    view: search.view === "chat" ? "chat" : undefined,
    focus: search.focus === "approval" ? "approval" : undefined,
  }),
  component: CardJourneyPage,
});

function CardJourneyPage() {
  const { cardId } = Route.useParams();
  const { tab, view, focus } = Route.useSearch();
  const { activeProjectId } = useActiveProject();
  const { t } = useTranslation();

  if (!activeProjectId) {
    return (
      <Empty className="max-w-md border border-dashed">
        <EmptyHeader>
          <EmptyTitle>{t("projects.noneActive")}</EmptyTitle>
        </EmptyHeader>
      </Empty>
    );
  }

  if (view === "chat" && !tab) {
    return (
      <ChatIdeFeature
        projectId={activeProjectId}
        cardId={cardId}
        focusApproval={focus === "approval"}
      />
    );
  }

  return <CardJourneyFeature projectId={activeProjectId} cardId={cardId} journeyTab={tab} />;
}
