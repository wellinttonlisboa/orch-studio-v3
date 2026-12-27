import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { HttpRequestError } from "@/application/errors/httpRequestError";
import { useSaveSpecKitArtifact } from "@/application/useCases/specKit/useSaveSpecKitArtifact";
import { useSpecKitArtifact } from "@/application/useCases/specKit/useSpecKitArtifact";
import { Button } from "@/presentation/components/ui/button";
import { Textarea } from "@/presentation/components/ui/textarea";

type SpecKitArtifactEditorProps = {
  projectId: string;
  cardId: string;
  relativePath: string;
  testId: string;
};

export function SpecKitArtifactEditor({
  projectId,
  cardId,
  relativePath,
  testId,
}: SpecKitArtifactEditorProps) {
  const { t } = useTranslation();
  const artifactQuery = useSpecKitArtifact(projectId, cardId, relativePath);
  const saveArtifact = useSaveSpecKitArtifact(projectId, cardId, relativePath);
  const [draft, setDraft] = useState("");

  useEffect(() => {
    if (artifactQuery.data?.content !== undefined) {
      setDraft(artifactQuery.data.content);
    }
  }, [artifactQuery.data?.content]);

  if (artifactQuery.isLoading) {
    return <p className="text-sm text-text-secondary">{t("state.loading")}</p>;
  }

  const artifactMissing =
    artifactQuery.error instanceof HttpRequestError && artifactQuery.error.status === 404;

  if (artifactQuery.isError && !artifactMissing) {
    return <p className="text-sm text-destructive">{t("specKit.artifact.loadError")}</p>;
  }

  return (
    <div className="space-y-2" data-testid={testId}>
      <Textarea
        value={draft}
        onChange={(event) => setDraft(event.target.value)}
        rows={18}
        className="font-mono text-xs tabular-nums"
        aria-label={t("specKit.artifact.editorLabel", { path: relativePath })}
      />
      <Button
        type="button"
        size="sm"
        disabled={saveArtifact.isPending}
        data-testid={`${testId}-save`}
        onClick={() => void saveArtifact.mutateAsync(draft)}
      >
        {t("specKit.artifact.save")}
      </Button>
    </div>
  );
}
