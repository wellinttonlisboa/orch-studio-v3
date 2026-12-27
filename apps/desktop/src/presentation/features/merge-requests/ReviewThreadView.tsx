import { Bot } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { ReviewThread } from "@/domain/mergeRequest/mergeRequestCode";
import { MarkdownText } from "@/presentation/components/common/MarkdownText";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import type { AskAgent } from "@/presentation/features/merge-requests/useAskAgent";
import { useFormats } from "@/presentation/hooks/useFormats";
import { cn } from "@/presentation/lib/cn";

type ReviewThreadViewProps = {
  thread: ReviewThread;
  agent: AskAgent | null;
  /** Says which line it is about, for a place without the code. */
  showPlace?: boolean;
};

/** A conversation of the review. The answer is given on the site. */
export function ReviewThreadView({ thread, agent, showPlace }: ReviewThreadViewProps) {
  const { t } = useTranslation();
  const formats = useFormats();
  const { place, waits, resolved, notes } = thread;
  const line = place?.newLine ?? place?.oldLine;
  return (
    <article
      className={cn(
        "divide-y divide-border-hairline rounded-[10px] border bg-surface-elevated",
        waits ? "border-status-amber/35" : "border-border-hairline",
      )}
      data-testid={`review-thread-${thread.id}`}
    >
      {showPlace && place ? (
        <p className="px-3.5 py-2 font-mono text-xs break-all text-text-secondary">
          {place.path}
          {line ? `:${line}` : null}
        </p>
      ) : null}
      {notes.map((note, position) => (
        <div
          // biome-ignore lint/suspicious/noArrayIndexKey: notes only come at the end
          key={position}
          className="space-y-1 px-3.5 py-2.5"
        >
          <div className="flex items-center gap-2 text-xs text-text-muted">
            <span className="flex-1">
              <strong className="font-semibold text-text-primary">{note.author}</strong> ·{" "}
              {formats.dateTime(note.writtenAtUnixMs)}
            </span>
            {position === 0 && (waits || resolved) ? (
              <Badge variant={waits ? "warning" : "success"}>
                {t(waits ? "mergeRequests.thread.waits" : "mergeRequests.thread.resolved")}
              </Badge>
            ) : null}
          </div>
          <div className="text-[13px] break-words">
            <MarkdownText text={note.text} />
          </div>
        </div>
      ))}
      {waits && agent ? (
        <div className="flex flex-wrap items-center gap-2 px-3.5 py-2">
          <span className="min-w-48 flex-1 text-xs text-text-muted">
            {t("mergeRequests.agent.gets")}
          </span>
          <Button
            type="button"
            size="sm"
            variant="outline"
            disabled={agent.busy}
            onClick={() => agent.ask({ about: "threads", ids: [thread.id] })}
          >
            <Bot aria-hidden />
            {t("mergeRequests.agent.ask")}
          </Button>
        </div>
      ) : null}
    </article>
  );
}
