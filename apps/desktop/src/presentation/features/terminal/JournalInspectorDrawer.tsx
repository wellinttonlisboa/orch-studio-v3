import { AnimatePresence, motion } from "motion/react";
import { useTranslation } from "react-i18next";
import { useJournalEntry } from "@/application/useCases/journal/useJournalEntry";
import { Badge } from "@/presentation/components/ui/badge";
import { cn } from "@/presentation/lib/cn";

type JournalInspectorDrawerProps = {
  entryId: string | null;
  onClose: () => void;
  className?: string;
};

function Field({ label, value }: { label: string; value: string | null | undefined }) {
  if (!value) {
    return null;
  }
  return (
    <div className="space-y-0.5">
      <dt className="text-xs font-medium text-muted-foreground">{label}</dt>
      <dd className="font-mono text-xs text-foreground break-all">{value}</dd>
    </div>
  );
}

export function JournalInspectorDrawer({
  entryId,
  onClose,
  className,
}: JournalInspectorDrawerProps) {
  const { t } = useTranslation();
  const detail = useJournalEntry(entryId);
  const entry = detail.data;

  return (
    <AnimatePresence>
      {entryId ? (
        <motion.aside
          key={entryId}
          initial={{ opacity: 0, x: 16 }}
          animate={{ opacity: 1, x: 0 }}
          exit={{ opacity: 0, x: 16 }}
          transition={{ duration: 0.18 }}
          className={cn(
            "flex h-full w-[min(22rem,40vw)] shrink-0 flex-col border-l border-border bg-surface-1",
            className,
          )}
          data-testid="journal-inspector"
        >
          <div className="flex items-center justify-between border-b border-border px-3 py-2">
            <h2 className="text-sm font-semibold">{t("terminal.journal.inspectorTitle")}</h2>
            <button
              type="button"
              className="text-xs text-muted-foreground hover:text-foreground"
              onClick={onClose}
            >
              {t("terminal.journal.inspectorClose")}
            </button>
          </div>
          <div className="min-h-0 flex-1 overflow-y-auto px-3 py-3">
            {detail.isLoading ? (
              <p className="text-sm text-muted-foreground">{t("terminal.journal.loading")}</p>
            ) : entry ? (
              <dl className="space-y-3">
                <motion.div layout>
                  <Badge variant="outline">{entry.status}</Badge>
                </motion.div>
                <Field label={t("terminal.journal.fieldCommand")} value={entry.commandOrTitle} />
                <Field label={t("terminal.journal.fieldActor")} value={entry.actorName} />
                <Field label={t("terminal.journal.fieldSource")} value={entry.source} />
                <Field label={t("terminal.journal.fieldCwd")} value={entry.workingDirectory} />
                <Field label={t("terminal.journal.fieldBranch")} value={entry.gitBranch} />
                <Field label={t("terminal.journal.fieldCli")} value={entry.cliProvider} />
                <Field label={t("terminal.journal.fieldSummary")} value={entry.outputSummary} />
                {entry.exitCode != null ? (
                  <Field
                    label={t("terminal.journal.fieldExitCode")}
                    value={String(entry.exitCode)}
                  />
                ) : null}
              </dl>
            ) : (
              <p className="text-sm text-muted-foreground">{t("terminal.journal.notFound")}</p>
            )}
          </div>
        </motion.aside>
      ) : null}
    </AnimatePresence>
  );
}
