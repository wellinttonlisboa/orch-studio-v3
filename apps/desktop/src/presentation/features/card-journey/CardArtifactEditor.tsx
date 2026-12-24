import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useCardArtifact } from "@/application/useCases/cardOrchestration/useCardArtifact";
import { useSaveCardArtifact } from "@/application/useCases/cardOrchestration/useSaveCardArtifact";
import { Button } from "@/presentation/components/ui/button";
import { Textarea } from "@/presentation/components/ui/textarea";

type CardArtifactEditorProps = {
  projectId: string;
  cardId: string;
  relativePath: string;
  testId: string;
};

export function CardArtifactEditor({
  projectId,
  cardId,
  relativePath,
  testId,
}: CardArtifactEditorProps) {
  const { t } = useTranslation();
  const artifactQuery = useCardArtifact(projectId, cardId, relativePath);
  const saveArtifact = useSaveCardArtifact(projectId, cardId, relativePath);
  const [draft, setDraft] = useState("");

  useEffect(() => {
    if (artifactQuery.data?.content !== undefined) {
      setDraft(artifactQuery.data.content);
    }
  }, [artifactQuery.data?.content]);

  if (artifactQuery.isLoading) {
    return <p className="text-sm text-text-secondary">{t("state.loading")}</p>;
  }

  if (artifactQuery.isError) {
    return <p className="text-sm text-destructive">{t("cardJourney.artifact.loadError")}</p>;
  }

  return (
    <div className="space-y-2" data-testid={testId}>
      <Textarea
        value={draft}
        onChange={(event) => setDraft(event.target.value)}
        rows={16}
        className="font-mono text-xs"
        aria-label={t("cardJourney.artifact.editorLabel", { path: relativePath })}
      />
      <Button
        type="button"
        size="sm"
        disabled={saveArtifact.isPending}
        data-testid={`${testId}-save`}
        onClick={() => void saveArtifact.mutateAsync(draft)}
      >
        {t("cardJourney.artifact.save")}
      </Button>
    </div>
  );
}
