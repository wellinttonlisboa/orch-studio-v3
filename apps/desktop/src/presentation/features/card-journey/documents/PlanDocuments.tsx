import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useSpecKitArtifacts } from "@/application/useCases/specKit/useSpecKitArtifacts";
import type { CardSize } from "@/domain/board/cardSize";
import { planDocuments } from "@/domain/specKit/planDocuments";
import { Segmented } from "@/presentation/components/ui/segmented";
import { CardDocument } from "@/presentation/features/card-journey/documents/CardDocument";

type PlanDocumentsProps = { projectId: string; cardId: string; size: CardSize };

/** The plan and what was written with it. A small card shows its spec too: both are approved. */
export function PlanDocuments({ projectId, cardId, size }: PlanDocumentsProps) {
  const { t } = useTranslation();
  const all = useSpecKitArtifacts(projectId, cardId).data ?? [];
  const names = planDocuments(all.map((own) => own.relativePath));
  const [picked, setPicked] = useState("plan.md");
  const path = names.includes(picked) ? picked : "plan.md";
  return (
    <div className="space-y-4" data-testid="card-journey-plan-documents">
      {size === "small" ? (
        <CardDocument
          projectId={projectId}
          cardId={cardId}
          path="spec.md"
          testId="card-plan-spec"
        />
      ) : null}
      {names.length > 1 ? (
        <Segmented
          label={t("cardJourney.documents.label")}
          options={names.map((value) => ({ value, label: value }))}
          value={path}
          onChange={setPicked}
          className="max-w-full overflow-x-auto"
          data-testid="card-plan-document"
        />
      ) : null}
      <CardDocument
        key={path}
        projectId={projectId}
        cardId={cardId}
        path={path}
        testId="spec-kit-plan-editor"
      />
    </div>
  );
}
