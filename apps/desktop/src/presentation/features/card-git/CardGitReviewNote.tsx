import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useAddCardReviewNote } from "@/application/useCases/chatIde/useAddCardReviewNote";
import { useCardReviewNotes } from "@/application/useCases/chatIde/useCardReviewNotes";
import { useResolveCardReviewNote } from "@/application/useCases/chatIde/useResolveCardReviewNote";
import { Button } from "@/presentation/components/ui/button";
import { Textarea } from "@/presentation/components/ui/textarea";

type CardGitReviewNoteProps = {
  projectId: string;
  cardId: string;
  path: string;
  line: number;
};

/** Inline review note composer anchored to a diff line. */
export function CardGitReviewNote({ projectId, cardId, path, line }: CardGitReviewNoteProps) {
  const { t } = useTranslation();
  const notes = useCardReviewNotes(projectId, cardId).data ?? [];
  const add = useAddCardReviewNote(projectId, cardId);
  const resolve = useResolveCardReviewNote(projectId, cardId);
  const [text, setText] = useState("");
  const here = notes.filter((note) => note.path === path && note.line === line);
  const saved = here.find((note) => !note.resolved) ?? here[0] ?? null;
  const composing = saved === null;

  const send = () => {
    const content = text.trim();
    if (!content) {
      return;
    }
    add.mutate({
      path,
      line,
      content,
      providerSlug: "claude_code",
      modelId: null,
      reasoningEffort: null,
    });
    setText("");
  };

  return (
    <div
      className="mx-2.5 my-2 rounded-md border border-border-hairline border-l-4 border-l-accent-brand bg-surface-elevated px-2.5 py-2"
      data-testid="card-git-review-note"
    >
      <div className="flex items-start gap-2">
        <p className="min-w-0 flex-1 text-[10.5px] font-semibold text-accent-brand">
          {t("cardGit.review.anchor", { line })}
        </p>
        <Button
          type="button"
          size="xs"
          className="h-[22px] shrink-0 px-2 text-[10.5px]"
          data-testid="card-git-review-send"
          onClick={send}
        >
          {t("cardGit.review.send")}
        </Button>
      </div>
      {composing ? (
        <Textarea
          className="mt-1 min-h-12 resize-y px-2 py-1.5 text-[11px] md:text-[11px]"
          value={text}
          onChange={(event) => setText(event.target.value)}
          placeholder={t("cardGit.review.placeholder")}
          aria-label={t("cardGit.review.anchor", { line })}
          data-testid="card-git-review-input"
        />
      ) : (
        <p
          className="mt-1 whitespace-pre-wrap text-[11px] text-text-primary"
          data-testid="card-git-review-text"
        >
          {saved.content}
        </p>
      )}
      {here.map((note) =>
        note.resolved ? (
          <p key={note.id} className="mt-1 text-[10.5px] text-text-muted">
            {t("cardGit.review.resolved")}
          </p>
        ) : (
          <div key={note.id} className="mt-1 flex justify-end">
            <Button
              type="button"
              size="xs"
              variant="outline"
              data-testid="card-git-review-resolve"
              onClick={() => resolve.mutate(note.id)}
            >
              {t("cardGit.review.resolve")}
            </Button>
          </div>
        ),
      )}
    </div>
  );
}
