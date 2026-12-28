import { Link } from "@tanstack/react-router";
import { TriangleAlert } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useCliName } from "@/application/useCases/agent/useCliName";
import { useMemorySettings } from "@/application/useCases/knowledge/useMemorySettings";
import { useChangeSubjectReading } from "@/application/useCases/knowledge/useSubjectReading";
import { isService, SERVICES, type SubjectReading } from "@/domain/knowledge/subjectReading";
import { Button } from "@/presentation/components/ui/button";
import { Progress } from "@/presentation/components/ui/progress";
import { useFormats } from "@/presentation/hooks/useFormats";

type SubjectReadingNoticeProps = { projectId: string; reading: SubjectReading };

/** What the reading of subjects does now, or what keeps it from going on. Nothing when it is done. */
export function SubjectReadingNotice({ projectId, reading }: SubjectReadingNoticeProps) {
  const { t } = useTranslation();
  const formats = useFormats();
  const change = useChangeSubjectReading();
  const cliName = useCliName();
  const cli = useMemorySettings(projectId).data?.subjectsCli ?? null;
  const { reader, read, parts, model, trouble } = reading;
  if (reader === "nobody") {
    return null;
  }
  const mine = reader === "computer";
  const failure = mine && model.state === "failed" ? model.failure : trouble;
  const isGone = mine && model.state === "missing";
  if (failure || isGone) {
    const own = reader === "cli" ? cliName(cli) : t("knowledge.subjects.computer");
    const name = isService(reader) ? SERVICES[reader].name : own;
    return (
      <div
        className="flex flex-wrap items-center gap-2.5 rounded-xl border border-status-amber/40 bg-surface-elevated px-3.5 py-2.5 text-sm"
        role="status"
        data-testid="subject-trouble"
      >
        <TriangleAlert className="size-4 shrink-0 text-status-amber" aria-hidden />
        <span className="min-w-52 flex-1">
          {failure
            ? t([`errors.${failure}`, "errors.unexpected"], { subject: name })
            : t("knowledge.subjects.modelMissing")}{" "}
          <span className="text-text-secondary">{t("knowledge.subjects.wordsMeanwhile")}</span>
        </span>
        {!mine ? (
          <Button asChild size="sm" variant="ghost">
            <Link to="/settings" search={{ scope: "project", section: "memory" }}>
              {t("settings.memory.subjectsChange")}
            </Link>
          </Button>
        ) : null}
        <Button
          size="sm"
          variant="outline"
          disabled={change.isPending}
          onClick={() =>
            change.mutate(mine && model.state !== "ready" ? "fetchModel" : "readAgain")
          }
        >
          {t(isGone ? "knowledge.subjects.download" : "knowledge.subjects.retry")}
        </Button>
      </div>
    );
  }
  const isComing = mine && model.state === "coming";
  if (!isComing && read >= parts) {
    return null;
  }
  const done = isComing ? model.doneBytes / Math.max(1, model.bytes) : read / Math.max(1, parts);
  return (
    <div className="space-y-1.5" role="status" data-testid="subject-progress">
      <p className="text-[13px] text-text-secondary">
        {isComing
          ? t("knowledge.subjects.coming", {
              done: formats.size(model.doneBytes),
              size: formats.size(model.bytes),
            })
          : t("knowledge.subjects.reading", {
              read: formats.number(read),
              parts: formats.number(parts),
            })}
      </p>
      <Progress
        value={done * 100}
        className="h-1.5"
        aria-label={t(isComing ? "knowledge.subjects.download" : "knowledge.subjects.title")}
      />
    </div>
  );
}
