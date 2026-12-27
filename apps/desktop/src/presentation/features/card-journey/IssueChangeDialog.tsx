import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import type { CardIssue, IssueChange } from "@/domain/issue/cardIssue";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";

type IssueChangeDialogProps = {
  issue: CardIssue;
  change: IssueChange;
  busy: boolean;
  onDecide: (take: boolean) => void;
  onClose: () => void;
};

/** What the issue had, what it has now, and what was written there meanwhile. */
export function IssueChangeDialog({
  issue,
  change,
  busy,
  onDecide,
  onClose,
}: IssueChangeDialogProps) {
  const { t } = useTranslation();
  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="sm:max-w-3xl" data-testid="issue-change-dialog">
        <DialogHeader>
          <DialogTitle>{t("issues.change.title", { number: issue.number })}</DialogTitle>
          <DialogDescription>
            {t(issue.cardWasEdited ? "issues.change.replaces" : "issues.change.explains")}
          </DialogDescription>
        </DialogHeader>
        <div className="max-h-[60vh] space-y-4 overflow-y-auto text-[13px]">
          {change.titleBefore === null ? null : (
            <BeforeAndNow
              name={t("issues.column.title")}
              before={change.titleBefore}
              now={issue.title ?? ""}
            />
          )}
          {change.descriptionBefore === null ? null : (
            <BeforeAndNow
              name={t("issues.fact.description")}
              before={change.descriptionBefore}
              now={issue.description ?? ""}
            />
          )}
          {change.newComments.length > 0 ? (
            <section className="space-y-2">
              <h3 className="font-semibold">{t("issues.change.newComments")}</h3>
              {change.newComments.map((own) => (
                <Text key={own.id} title={own.author}>
                  {own.text}
                </Text>
              ))}
            </section>
          ) : null}
        </div>
        <DialogFooter>
          <Button type="button" variant="outline" disabled={busy} onClick={() => onDecide(false)}>
            {t("issues.change.leave")}
          </Button>
          <Button
            type="button"
            disabled={busy}
            onClick={() => onDecide(true)}
            data-testid="issue-change-take"
          >
            {t("issues.change.take")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function BeforeAndNow({ name, before, now }: { name: string; before: string; now: string }) {
  const { t } = useTranslation();
  return (
    <section className="space-y-2">
      <h3 className="font-semibold">{name}</h3>
      <div className="grid gap-2.5 sm:grid-cols-2">
        <Text title={t("issues.change.before")}>{before}</Text>
        <Text title={t("issues.change.now")}>{now}</Text>
      </div>
    </section>
  );
}

function Text({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div className="min-w-0 rounded-lg border border-border-hairline bg-surface-docked p-3">
      <p className="mb-1 text-xs text-text-muted">{title}</p>
      <p className="break-words whitespace-pre-wrap text-text-secondary">{children}</p>
    </div>
  );
}
