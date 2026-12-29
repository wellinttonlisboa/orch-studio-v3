import { Bot, FileText, Hand } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { type CopyMerge, conflictIds } from "@/domain/agentSession/copyMerge";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Choice } from "@/presentation/components/ui/choice";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";

/** More than these and the window is only a list. */
const MOST_FILES = 5;

type ConflictDialogProps = {
  merge: CopyMerge;
  cliName: string;
  onGoOn: (asksAgent: boolean) => void;
  onClose: () => void;
};

/** Tells what both sides changed, and lets the person pick who looks at it first. */
export function ConflictDialog({ merge, cliName, onGoOn, onClose }: ConflictDialogProps) {
  const { t } = useTranslation();
  const [asksAgent, setAsksAgent] = useState(true);
  const { conflicts, alone } = merge;
  const more = conflicts.length - MOST_FILES;
  return (
    <Dialog open onOpenChange={onClose}>
      <DialogContent>
        <DialogHeader>
          <DialogTitle>{t("sessions.merge.title", { count: conflicts.length })}</DialogTitle>
          <DialogDescription>
            {[
              t("sessions.merge.text"),
              ...(alone.length > 0 ? [t("sessions.merge.others", { count: alone.length })] : []),
              t("sessions.merge.untouched"),
            ].join(" ")}
          </DialogDescription>
        </DialogHeader>
        <ul className="divide-y divide-border-hairline rounded-xl border border-border-hairline">
          {conflicts.slice(0, MOST_FILES).map((file) => (
            <li key={file.path} className="flex items-center gap-2.5 px-3 py-2">
              <FileText className="size-4 shrink-0 text-status-amber" aria-hidden />
              <div className="min-w-0">
                <p className="truncate font-mono text-[12.5px]" title={file.path}>
                  {file.path}
                </p>
                <p className="text-xs text-text-muted">
                  {file.whole
                    ? t("sessions.merge.wholeFile")
                    : t("sessions.merge.places", { count: conflictIds(file).length })}
                </p>
              </div>
            </li>
          ))}
          {more > 0 ? (
            <li className="px-3 py-2 text-xs text-text-muted">
              {t("sessions.merge.moreFiles", { count: more })}
            </li>
          ) : null}
        </ul>
        <div role="radiogroup" aria-label={t("sessions.merge.who")} className="space-y-2">
          <Choice
            mark={<Bot className="size-3.5" aria-hidden />}
            picked={asksAgent}
            onPick={() => setAsksAgent(true)}
          >
            <span>
              <span className="flex items-center gap-2 font-semibold">
                {t("sessions.merge.ask", { agent: cliName })}
                <Badge variant="info">{t("sessions.merge.suggested")}</Badge>
              </span>
              <span className="block text-[13px] text-text-secondary">
                {t("sessions.merge.askText")}
              </span>
            </span>
          </Choice>
          <Choice
            mark={<Hand className="size-3.5" aria-hidden />}
            picked={!asksAgent}
            onPick={() => setAsksAgent(false)}
          >
            <span>
              <span className="block font-semibold">{t("sessions.merge.myself")}</span>
              <span className="block text-[13px] text-text-secondary">
                {t("sessions.merge.myselfText")}
              </span>
            </span>
          </Choice>
        </div>
        <DialogFooter>
          <Button variant="outline" onClick={onClose}>
            {t("common.cancel")}
          </Button>
          <Button onClick={() => onGoOn(asksAgent)}>{t("sessions.merge.goOn")}</Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
