import { FileText, Pencil } from "lucide-react";
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useSaveSpecKitArtifact } from "@/application/useCases/specKit/useSaveSpecKitArtifact";
import { useSpecKitArtifact } from "@/application/useCases/specKit/useSpecKitArtifact";
import { MarkdownText } from "@/presentation/components/common/MarkdownText";
import { Button } from "@/presentation/components/ui/button";
import { Textarea } from "@/presentation/components/ui/textarea";

type CardDocumentProps = {
  projectId: string;
  cardId: string;
  path: string;
  testId: string;
};

/** A document of the card, to read. It opens to write when asked, or when nothing is there yet. */
export function CardDocument({ projectId, cardId, path, testId }: CardDocumentProps) {
  const { t } = useTranslation();
  const query = useSpecKitArtifact(projectId, cardId, path);
  const save = useSaveSpecKitArtifact(projectId, cardId, path);
  const content = query.data?.content ?? "";
  const [writing, setWriting] = useState(false);
  const [draft, setDraft] = useState("");

  useEffect(() => setDraft(content), [content]);

  if (query.isLoading) {
    return <p className="text-sm text-text-secondary">{t("state.loading")}</p>;
  }
  if (query.isError) {
    return <p className="text-sm text-destructive">{t("specKit.artifact.loadError")}</p>;
  }
  const open = writing || content.trim() === "";
  return (
    <article
      className="rounded-xl border border-border-hairline bg-surface-elevated"
      data-testid={testId}
    >
      <header className="flex h-11 items-center gap-2 border-b border-border-hairline px-4">
        <FileText className="size-3.5 text-text-muted" aria-hidden />
        <h3 className="flex-1 truncate font-mono text-xs text-text-secondary">{path}</h3>
        {open ? null : (
          <Button size="xs" variant="ghost" onClick={() => setWriting(true)}>
            <Pencil aria-hidden />
            {t("specKit.artifact.edit")}
          </Button>
        )}
      </header>
      {open ? (
        <div className="space-y-2 p-3">
          <Textarea
            value={draft}
            onChange={(event) => setDraft(event.target.value)}
            rows={14}
            className="font-mono text-xs"
            placeholder={t("specKit.artifact.empty")}
            aria-label={t("specKit.artifact.editorLabel", { path })}
          />
          <div className="flex gap-2">
            <Button
              size="sm"
              disabled={save.isPending || draft === content}
              data-testid={`${testId}-save`}
              onClick={() => save.mutate(draft, { onSuccess: () => setWriting(false) })}
            >
              {t("specKit.artifact.save")}
            </Button>
            {writing ? (
              <Button
                size="sm"
                variant="ghost"
                onClick={() => {
                  setDraft(content);
                  setWriting(false);
                }}
              >
                {t("action.cancel")}
              </Button>
            ) : null}
          </div>
        </div>
      ) : (
        <div className="px-5 py-4 text-[13.5px] leading-relaxed">
          <MarkdownText text={content} />
        </div>
      )}
    </article>
  );
}
