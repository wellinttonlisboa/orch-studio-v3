import { FileText, MessageSquare } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { MergeRequestCode } from "@/domain/mergeRequest/mergeRequestCode";
import { LineCounts } from "@/presentation/components/agent-run/LineCounts";
import { FileDiffView } from "@/presentation/features/merge-requests/FileDiffView";
import type { AskAgent } from "@/presentation/features/merge-requests/useAskAgent";
import { cn } from "@/presentation/lib/cn";

type MergeRequestCodeTabProps = { code: MergeRequestCode; agent: AskAgent | null };

/** Files and commits at the left, and the file that is open. */
export function MergeRequestCodeTab({ code, agent }: MergeRequestCodeTabProps) {
  const { t } = useTranslation();
  const [picked, setPicked] = useState<string | null>(null);
  const waits = (path: string) =>
    code.threads.filter((own) => own.waits && own.place?.path === path).length;
  // Without a choice, the first file where somebody waits for an answer is open.
  const file =
    code.files.find((own) => own.path === picked) ??
    code.files.find((own) => waits(own.path) > 0) ??
    code.files[0];
  if (!file) {
    return <p className="text-sm text-text-secondary">{t("mergeRequests.code.noFiles")}</p>;
  }
  return (
    <div className="flex flex-col gap-5 lg:flex-row">
      <aside className="w-full shrink-0 space-y-4 lg:w-[250px]">
        <section className="space-y-1.5">
          <h2 className="flex justify-between text-[13px] font-semibold">
            {t("mergeRequests.code.files")}
            <span className="font-medium text-text-muted">{code.files.length}</span>
          </h2>
          <ul className="max-h-[45vh] overflow-y-auto">
            {code.files.map((own) => (
              <li key={own.path}>
                <button
                  type="button"
                  title={own.path}
                  aria-current={own === file}
                  className={cn(
                    "flex h-8 w-full items-center gap-2 rounded-md px-2 text-[13px] text-text-secondary outline-none hover:text-text-primary focus-visible:ring-2 focus-visible:ring-ring",
                    own === file && "bg-surface-interactive text-text-primary",
                  )}
                  onClick={() => setPicked(own.path)}
                >
                  <FileText className="size-3.5 shrink-0 text-text-muted" aria-hidden />
                  <span className="min-w-0 flex-1 truncate text-left">
                    {own.path.split("/").at(-1)}
                  </span>
                  {waits(own.path) > 0 ? (
                    <span
                      className="flex items-center gap-1 text-xs text-status-amber"
                      title={t("mergeRequests.toSolve", { count: waits(own.path) })}
                    >
                      <MessageSquare className="size-3" aria-hidden />
                      {waits(own.path)}
                    </span>
                  ) : null}
                  <LineCounts added={own.added} removed={own.removed} />
                </button>
              </li>
            ))}
          </ul>
        </section>
        <section className="space-y-1.5">
          <h2 className="flex justify-between text-[13px] font-semibold">
            {t("mergeRequests.code.commits")}
            <span className="font-medium text-text-muted">{code.commits.length}</span>
          </h2>
          <ul className="max-h-[30vh] space-y-1 overflow-y-auto text-[13px] text-text-secondary">
            {code.commits.map((own) => (
              <li key={own.shortId} className="truncate" title={`${own.shortId} ${own.title}`}>
                {own.title}
              </li>
            ))}
          </ul>
        </section>
      </aside>
      <div className="min-w-0 flex-1">
        <FileDiffView key={file.path} file={file} threads={code.threads} agent={agent} />
      </div>
    </div>
  );
}
