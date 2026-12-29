import { CardDocument } from "@/presentation/features/card-journey/documents/CardDocument";
import { CardRequest } from "@/presentation/features/card-journey/documents/CardRequest";
import { SpecKitAnalyzeBanner } from "@/presentation/features/card-journey/SpecKitAnalyzeBanner";

type SpecDocumentsProps = { projectId: string; cardId: string; title: string; description: string };

/** What was asked and what the agent understood. */
export function SpecDocuments({ projectId, cardId, title, description }: SpecDocumentsProps) {
  return (
    <div className="space-y-4" data-testid="card-journey-refine-spec">
      <CardRequest projectId={projectId} cardId={cardId} title={title} description={description} />
      <CardDocument
        projectId={projectId}
        cardId={cardId}
        path="spec.md"
        testId="spec-kit-spec-editor"
      />
      <SpecKitAnalyzeBanner projectId={projectId} cardId={cardId} />
    </div>
  );
}
