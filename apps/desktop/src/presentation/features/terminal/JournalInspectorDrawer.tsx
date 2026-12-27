import { CheckIcon, CopyIcon, PlayIcon, XIcon } from "lucide-react";
import { AnimatePresence, motion } from "motion/react";
import { useCallback, useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useJournalEntry } from "@/application/useCases/journal/useJournalEntry";
import type { JournalEntry } from "@/domain/journal/journalEntry";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Card, CardContent } from "@/presentation/components/ui/card";
import {
  journalActorKindLabelKey,
  journalActorLabel,
  journalScopeLabelKey,
  journalSourceLabelKey,
  journalStatusLabelKey,
} from "@/presentation/features/terminal/journalI18n";
import { activityTextLabel } from "@/presentation/lib/activityTextLabel";
import { cn } from "@/presentation/lib/cn";

type JournalInspectorDrawerProps = {
  entryId: string | null;
  onClose: () => void;
  onRerun: (entry: JournalEntry) => void;
  className?: string;
};

function MetaRow({ label, value }: { label: string; value: string | null | undefined }) {
  if (!value) {
    return null;
  }
  return (
    <div className="grid grid-cols-[7rem_minmax(0,1fr)] gap-2 border-b border-border/60 py-2 text-xs last:border-0">
      <span className="font-medium text-muted-foreground">{label}</span>
      <span className="font-mono break-all text-foreground">{value}</span>
    </div>
  );
}

function TelemetryKpi({
  label,
  value,
  empty,
}: {
  label: string;
  value: string | null;
  empty: string;
}) {
  return (
    <Card className="border-border/80 py-0 shadow-none">
      <CardContent className="space-y-1 px-3 py-2">
        <p className="text-[10px] font-medium tracking-wide text-muted-foreground uppercase">
          {label}
        </p>
        <p className="text-sm font-semibold tabular-metrics">{value ?? empty}</p>
      </CardContent>
    </Card>
  );
}

export function JournalInspectorDrawer({
  entryId,
  onClose,
  onRerun,
  className,
}: JournalInspectorDrawerProps) {
  const { t } = useTranslation();
  const detail = useJournalEntry(entryId);
  const entry = detail.data;
  const title = entry ? activityTextLabel(entry.commandOrTitle, t) : "";
  // A message of the app is no command to run again.
  const canRerun = entry?.commandOrTitle.kind === "written";
  const [copied, setCopied] = useState(false);

  const copyCommand = useCallback(async () => {
    if (!title) {
      return;
    }
    await navigator.clipboard.writeText(title);
    setCopied(true);
    window.setTimeout(() => setCopied(false), 1500);
  }, [title]);

  const handleRerun = useCallback(() => {
    if (entry && canRerun) {
      onRerun(entry);
    }
  }, [canRerun, entry, onRerun]);

  useEffect(() => {
    if (!entryId || !entry) {
      return;
    }
    const onKeyDown = (event: KeyboardEvent) => {
      const mod = event.metaKey || event.ctrlKey;
      if (mod && event.key === "Enter") {
        event.preventDefault();
        handleRerun();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [entry, entryId, handleRerun]);

  const tokenTotal =
    entry && (entry.inputTokens != null || entry.outputTokens != null)
      ? (entry.inputTokens ?? 0) + (entry.outputTokens ?? 0)
      : null;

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
          <header className="flex items-start justify-between gap-2 border-b border-border px-3 py-3">
            <div className="min-w-0 space-y-1">
              <p className="text-[10px] font-medium tracking-wide text-muted-foreground uppercase">
                {entry
                  ? t(journalSourceLabelKey(entry.source))
                  : t("terminal.journal.inspectorTitle")}
              </p>
              <h2 className="line-clamp-2 text-sm font-semibold">
                {title || t("terminal.journal.loading")}
              </h2>
              {entry ? (
                <div className="flex flex-wrap items-center gap-2 pt-1">
                  <Badge variant="outline">{t(journalStatusLabelKey(entry.status))}</Badge>
                  <span className="font-mono text-[11px] text-muted-foreground">
                    {new Date(entry.createdAtUnixMs).toLocaleString()}
                  </span>
                </div>
              ) : null}
            </div>
            <Button
              type="button"
              variant="ghost"
              size="icon"
              className="size-8 shrink-0"
              onClick={onClose}
              aria-label={t("terminal.journal.inspectorClose")}
            >
              <XIcon className="size-4" />
            </Button>
          </header>

          <div className="min-h-0 flex-1 overflow-y-auto px-3 py-3">
            {detail.isLoading ? (
              <p className="text-sm text-muted-foreground">{t("terminal.journal.loading")}</p>
            ) : entry ? (
              <motion.div layout className="space-y-4">
                <section className="space-y-2">
                  <motion.h3 layout className="text-xs font-semibold text-muted-foreground">
                    {t("terminal.journal.sectionCommand")}
                  </motion.h3>
                  <motion.div
                    layout
                    className="relative rounded-md border border-border bg-muted/30 p-2"
                  >
                    <pre className="max-h-32 overflow-auto font-mono text-xs whitespace-pre-wrap">
                      {title}
                    </pre>
                    <Button
                      type="button"
                      size="icon"
                      variant="secondary"
                      className="absolute top-1.5 right-1.5 size-7"
                      onClick={() => void copyCommand()}
                      aria-label={t("terminal.journal.copyCommand")}
                    >
                      {copied ? (
                        <CheckIcon className="size-3.5" />
                      ) : (
                        <CopyIcon className="size-3.5" />
                      )}
                    </Button>
                  </motion.div>
                  {copied ? (
                    <p className="text-xs text-status-emerald">{t("terminal.journal.copied")}</p>
                  ) : null}
                </section>

                <section className="space-y-2">
                  <h3 className="text-xs font-semibold text-muted-foreground">
                    {t("terminal.journal.sectionTelemetry")}
                  </h3>
                  <motion.div layout className="grid grid-cols-3 gap-2">
                    <TelemetryKpi
                      label={t("terminal.journal.telemetryDuration")}
                      value={
                        entry.durationMs != null
                          ? t("terminal.journal.durationMs", { ms: entry.durationMs })
                          : null
                      }
                      empty={t("terminal.journal.telemetryEmpty")}
                    />
                    <TelemetryKpi
                      label={t("terminal.journal.telemetryCost")}
                      value={
                        entry.costUsd != null
                          ? t("terminal.journal.costUsd", { usd: entry.costUsd.toFixed(4) })
                          : null
                      }
                      empty={t("terminal.journal.telemetryEmpty")}
                    />
                    <TelemetryKpi
                      label={t("terminal.journal.telemetryTokens")}
                      value={
                        tokenTotal != null
                          ? t("terminal.journal.tokenTotal", { count: tokenTotal })
                          : null
                      }
                      empty={t("terminal.journal.telemetryEmpty")}
                    />
                  </motion.div>
                </section>

                <section className="space-y-1">
                  <h3 className="text-xs font-semibold text-muted-foreground">
                    {t("terminal.journal.sectionContext")}
                  </h3>
                  <div className="rounded-md border border-border/80 px-2">
                    <MetaRow label={t("terminal.journal.fieldProject")} value={entry.projectId} />
                    <MetaRow label={t("terminal.journal.fieldCard")} value={entry.cardId} />
                    <MetaRow
                      label={t("terminal.journal.fieldScope")}
                      value={t(journalScopeLabelKey(entry.scope))}
                    />
                    <MetaRow label={t("terminal.journal.fieldCli")} value={entry.cliProvider} />
                    <MetaRow
                      label={t("terminal.journal.fieldActor")}
                      value={`${t(journalActorKindLabelKey(entry.actorKind))} · ${journalActorLabel(entry.actorName, t)}`}
                    />
                    <MetaRow
                      label={t("terminal.journal.fieldSource")}
                      value={t(journalSourceLabelKey(entry.source))}
                    />
                    <MetaRow
                      label={t("terminal.journal.fieldCwd")}
                      value={entry.workingDirectory}
                    />
                    <MetaRow label={t("terminal.journal.fieldBranch")} value={entry.gitBranch} />
                    {entry.exitCode != null ? (
                      <MetaRow
                        label={t("terminal.journal.fieldExitCode")}
                        value={String(entry.exitCode)}
                      />
                    ) : null}
                  </div>
                </section>

                <section className="space-y-2">
                  <h3 className="text-xs font-semibold text-muted-foreground">
                    {t("terminal.journal.sectionOutput")}
                  </h3>
                  <div className="max-h-48 overflow-y-auto rounded-md border border-border bg-muted/20 p-2 font-mono text-xs whitespace-pre-wrap">
                    {entry.outputSummary
                      ? activityTextLabel(entry.outputSummary, t)
                      : t("terminal.journal.outputEmpty")}
                  </div>
                </section>
              </motion.div>
            ) : (
              <p className="text-sm text-muted-foreground">{t("terminal.journal.notFound")}</p>
            )}
          </div>

          <footer className="sticky bottom-0 border-t border-border bg-surface-1 p-3">
            <Button
              type="button"
              className="w-full"
              disabled={!canRerun}
              onClick={handleRerun}
              data-testid="journal-rerun"
            >
              <PlayIcon className="size-4" />
              {t("terminal.journal.rerunInTerminal")}
              <span className="ml-auto font-mono text-[10px] opacity-70">⌘↵</span>
            </Button>
          </footer>
        </motion.aside>
      ) : null}
    </AnimatePresence>
  );
}
