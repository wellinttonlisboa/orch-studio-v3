import { SpecKitAnalyzeBanner } from "@/presentation/features/card-journey/SpecKitAnalyzeBanner";
import { SpecKitArtifactEditor } from "@/presentation/features/card-journey/SpecKitArtifactEditor";

type CardJourneyRefineSpecSectionProps = {
  projectId: string;
  cardId: string;
};

export function CardJourneyRefineSpecSection({
  projectId,
  cardId,
}: CardJourneyRefineSpecSectionProps) {
  return (
    <div className="space-y-4" data-testid="card-journey-refine-spec">
      <SpecKitAnalyzeBanner projectId={projectId} cardId={cardId} />
      <SpecKitArtifactEditor
        projectId={projectId}
        cardId={cardId}
        relativePath="spec.md"
        testId="spec-kit-spec-editor"
      />
    </div>
  );
}
