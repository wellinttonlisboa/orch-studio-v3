import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";

type CardGitReviewNoteProps = {
  line: number;
};

/** Inline review note under a commented diff line. */
export function CardGitReviewNote({ line }: CardGitReviewNoteProps) {
  const { t } = useTranslation();
  return (
    <div
      className="mx-3 my-2 flex items-center gap-2 rounded-md border border-border-hairline border-l-4 border-l-primary bg-surface-elevated px-3 py-2"
      data-testid="card-git-review-note"
    >
      <p className="min-w-0 flex-1 text-xs text-text-secondary">
        {t("cardGit.review.inline", { line, text: t("cardGit.review.text") })}
      </p>
      <Button type="button" size="sm">
        {t("cardGit.review.send")}
      </Button>
    </div>
  );
}
