import { createFileRoute } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { Empty, EmptyHeader, EmptyTitle } from "@/presentation/components/ui/empty";
import { CardJourneyFeature } from "@/presentation/features/card-journey/CardJourneyFeature";

export const Route = createFileRoute("/board/$cardId")({
  component: CardJourneyPage,
});

function CardJourneyPage() {
  const { cardId } = Route.useParams();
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

  return (
    <section className="mx-auto max-w-5xl">
      <CardJourneyFeature projectId={activeProjectId} cardId={cardId} />
    </section>
  );
}
