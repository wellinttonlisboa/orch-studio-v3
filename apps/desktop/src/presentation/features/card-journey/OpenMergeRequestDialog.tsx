import { Check, TriangleAlert } from "lucide-react";
import { type FormEvent, type ReactNode, useId, useState } from "react";
import { useTranslation } from "react-i18next";
import { useCardJourney } from "@/application/useCases/board/useCardJourney";
import { useCardIssue } from "@/application/useCases/issue/useCardIssue";
import { useMergeRequestPlan } from "@/application/useCases/mergeRequest/useMergeRequestPlan";
import { useOpenMergeRequest } from "@/application/useCases/mergeRequest/useOpenMergeRequest";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { Switch } from "@/presentation/components/ui/switch";
import { Textarea } from "@/presentation/components/ui/textarea";

type OpenMergeRequestDialogProps = { projectId: string; cardId: string; onClose: () => void };

/** Shows what goes in the merge request. Nothing is sent before the last button. */
export function OpenMergeRequestDialog({
  projectId,
  cardId,
  onClose,
}: OpenMergeRequestDialogProps) {
  const { t } = useTranslation();
  const id = useId();
  const card = useCardJourney(projectId, cardId).data?.card;
  const issue = useCardIssue(projectId, cardId).data;
  const { data: plan, error } = useMergeRequestPlan(projectId, cardId);
  const open = useOpenMergeRequest(projectId, cardId);
  // Null while the person did not write there.
  const [title, setTitle] = useState<string | null>(null);
  const [description, setDescription] = useState<string | null>(null);
  const [target, setTarget] = useState<string | null>(null);
  const [draft, setDraft] = useState(true);

  const issueLine = issue ? t("mergeRequests.open.issue", { page: issue.page }) : "";
  const own = {
    title: title ?? card?.title ?? "",
    description: description ?? [card?.description?.trim(), issueLine].filter(Boolean).join("\n\n"),
    targetBranch: target ?? plan?.targetBranch ?? "",
    draft,
  };
  const nothing = plan !== undefined && !plan.commits;
  const ready =
    plan !== undefined && !nothing && own.title.trim() !== "" && own.targetBranch !== "";
  const send = (event: FormEvent) => {
    event.preventDefault();
    open.mutate(own, { onSuccess: onClose });
  };

  return (
    <Dialog open onOpenChange={(shown) => !shown && !open.isPending && onClose()}>
      <DialogContent className="sm:max-w-xl" data-testid="open-merge-request">
        <form className="space-y-4" onSubmit={send}>
          <DialogHeader>
            <DialogTitle>{t("mergeRequests.open.title")}</DialogTitle>
            <DialogDescription>{t("mergeRequests.open.text")}</DialogDescription>
          </DialogHeader>
          <div className="grid gap-3 sm:grid-cols-2">
            <Field id={`${id}-from`} label={t("mergeRequests.open.from")}>
              <Input
                id={`${id}-from`}
                className="font-mono text-[13px] md:text-[13px]"
                value={plan?.sourceBranch ?? ""}
                readOnly
                // The person begins where there is something to change.
                tabIndex={-1}
              />
            </Field>
            <Field id={`${id}-to`} label={t("mergeRequests.open.to")}>
              <Input
                id={`${id}-to`}
                className="font-mono text-[13px] md:text-[13px]"
                value={own.targetBranch}
                onChange={(event) => setTarget(event.target.value)}
              />
            </Field>
          </div>
          <Field id={`${id}-title`} label={t("mergeRequests.column.title")}>
            <Input
              id={`${id}-title`}
              value={own.title}
              onChange={(event) => setTitle(event.target.value)}
            />
          </Field>
          <Field id={`${id}-description`} label={t("mergeRequests.description")}>
            <Textarea
              id={`${id}-description`}
              className="max-h-[30vh] min-h-24"
              value={own.description}
              onChange={(event) => setDescription(event.target.value)}
            />
          </Field>
          <div className="flex items-center gap-2.5">
            <Switch id={`${id}-draft`} checked={draft} onCheckedChange={setDraft} />
            <Label htmlFor={`${id}-draft`}>{t("mergeRequests.open.draft")}</Label>
          </div>
          <div
            className="space-y-1.5 border-t border-border-hairline pt-3 text-[13px]"
            role="status"
          >
            {error ? <RequestErrorText error={error} /> : null}
            {plan && nothing ? (
              <Fact warns>{t("mergeRequests.open.nothing", { branch: plan.sourceBranch })}</Fact>
            ) : null}
            {plan?.commits ? (
              <Fact>
                {t("mergeRequests.open.commits", { count: plan.commits })}
                {plan.commitsToSend === 0 ? ` ${t("mergeRequests.open.alreadySent")}` : null}
              </Fact>
            ) : null}
            {plan && plan.uncommittedFiles > 0 ? (
              <Fact warns>
                {t("mergeRequests.open.uncommitted", { count: plan.uncommittedFiles })}
              </Fact>
            ) : null}
          </div>
          {open.error ? (
            <p className="text-[13px] text-destructive" role="alert">
              <RequestErrorText error={open.error} />
            </p>
          ) : null}
          <DialogFooter>
            <Button type="button" variant="outline" disabled={open.isPending} onClick={onClose}>
              {t("mergeRequests.open.cancel")}
            </Button>
            <Button
              type="submit"
              disabled={!ready || open.isPending}
              data-testid="open-merge-request-send"
            >
              {t(
                open.isPending
                  ? "mergeRequests.open.sending"
                  : plan?.commitsToSend === 0
                    ? "mergeRequests.open.sendOnly"
                    : "mergeRequests.open.send",
              )}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}

function Field({ id, label, children }: { id: string; label: string; children: ReactNode }) {
  return (
    <div className="space-y-1.5">
      <Label htmlFor={id}>{label}</Label>
      {children}
    </div>
  );
}

function Fact({ warns, children }: { warns?: boolean; children: ReactNode }) {
  return (
    <p className="flex gap-2">
      {warns ? (
        <TriangleAlert className="mt-0.5 size-3.5 shrink-0 text-status-amber" aria-hidden />
      ) : (
        <Check className="mt-0.5 size-3.5 shrink-0 text-status-emerald" aria-hidden />
      )}
      <span>{children}</span>
    </p>
  );
}
