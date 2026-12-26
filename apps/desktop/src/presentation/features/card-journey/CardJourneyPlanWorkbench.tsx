import { useState } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import { CardWorkbenchDiffPanel } from "@/presentation/features/card-journey/CardWorkbenchDiffPanel";
import { SpecKitArtifactEditor } from "@/presentation/features/card-journey/SpecKitArtifactEditor";
import { SpecKitTasksPanel } from "@/presentation/features/card-journey/SpecKitTasksPanel";

type CardJourneyPlanWorkbenchProps = {
  projectId: string;
  cardId: string;
};

export function CardJourneyPlanWorkbench({ projectId, cardId }: CardJourneyPlanWorkbenchProps) {
  const { t } = useTranslation();
  const [diffOpen, setDiffOpen] = useState(false);

  return (
    <div className="space-y-6" data-testid="card-journey-plan-workbench">
      <SpecKitArtifactEditor
        projectId={projectId}
        cardId={cardId}
        relativePath="plan.md"
        testId="spec-kit-plan-editor"
      />
      <SpecKitTasksPanel projectId={projectId} cardId={cardId} />
      <div className="space-y-3">
        <Button
          type="button"
          variant="outline"
          size="sm"
          data-testid="card-journey-plan-diff-toggle"
          aria-expanded={diffOpen}
          onClick={() => setDiffOpen((open) => !open)}
        >
          {diffOpen
            ? t("cardJourney.planWorkbench.hideDiff")
            : t("cardJourney.planWorkbench.showDiff")}
        </Button>
        {diffOpen ? <CardWorkbenchDiffPanel projectId={projectId} cardId={cardId} /> : null}
      </div>
    </div>
  );
}
