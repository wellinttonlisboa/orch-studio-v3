import { FileText, X } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useDocumentSources } from "@/application/useCases/knowledge/useDocumentSources";
import { useSaveDocumentSources } from "@/application/useCases/knowledge/useSaveDocumentSources";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";

const ROW = "flex flex-wrap items-center gap-x-3 gap-y-1 px-4 py-2.5";

/** Folders and files of the project that agents may be reminded of. */
export function DocumentsTab({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const { data, isError } = useDocumentSources(projectId);
  const save = useSaveDocumentSources(projectId);
  const [path, setPath] = useState("");
  const include = (own: string, onSuccess?: () => void) =>
    save.mutate((paths) => [...paths, own], { onSuccess });
  if (isError || !data) {
    return (
      <p className="text-sm text-text-secondary">{t(isError ? "state.error" : "state.loading")}</p>
    );
  }
  return (
    <div className="max-w-3xl space-y-3">
      <p className="text-sm text-text-secondary">{t("knowledge.documents.text")}</p>
      <ul
        className="divide-y divide-border-hairline overflow-hidden rounded-xl border border-border-hairline bg-surface-elevated"
        data-testid="knowledge-documents"
      >
        {data.sources.map((own) => (
          <li key={own.path} className={ROW}>
            <FileText className="size-4 text-accent-brand-bright" aria-hidden />
            <span className="min-w-0 flex-1 truncate text-sm font-medium">{own.path}</span>
            <span className="text-[13px] text-text-secondary">
              {own.waiting > 0
                ? t("knowledge.documents.waiting", {
                    read: own.documents - own.waiting,
                    count: own.documents,
                  })
                : t("knowledge.documents.count", { count: own.documents })}
            </span>
            <Button
              size="icon-xs"
              variant="ghost"
              aria-label={t("knowledge.documents.leave", { path: own.path })}
              disabled={save.isPending}
              onClick={() => save.mutate((paths) => paths.filter((one) => one !== own.path))}
            >
              <X aria-hidden />
            </Button>
            {own.unread.length > 0 ? (
              <details className="w-full pl-7 text-[13px]" data-testid="documents-unread">
                <summary className="cursor-pointer text-status-amber">
                  {t("knowledge.documents.unread", { count: own.unread.length })}
                </summary>
                <p className="pt-1 text-text-secondary">{t("knowledge.documents.unreadText")}</p>
                <ul className="pt-1 text-text-secondary">
                  {own.unread.map((path) => (
                    <li key={path} className="break-all font-mono text-xs">
                      {path}
                    </li>
                  ))}
                </ul>
              </details>
            ) : null}
          </li>
        ))}
        {data.suggestions.map((own) => (
          <li key={own} className={ROW}>
            <FileText className="size-4 text-text-muted" aria-hidden />
            <span className="min-w-0 flex-1 truncate text-sm text-text-secondary">{own}</span>
            <span className="text-[13px] text-text-secondary">{t("knowledge.documents.out")}</span>
            <Button
              size="xs"
              variant="outline"
              aria-label={t("knowledge.documents.includeOf", { path: own })}
              disabled={save.isPending}
              onClick={() => include(own)}
            >
              {t("knowledge.documents.include")}
            </Button>
          </li>
        ))}
        <li className={ROW}>
          <form
            className="flex w-full gap-2"
            onSubmit={(event) => {
              event.preventDefault();
              if (path.trim() !== "") {
                include(path.trim(), () => setPath(""));
              }
            }}
          >
            <Input
              className="h-8 font-mono text-[13px] md:text-[13px]"
              aria-label={t("knowledge.documents.path")}
              placeholder={t("knowledge.documents.path")}
              value={path}
              onChange={(event) => setPath(event.target.value)}
              data-testid="knowledge-document-path"
            />
            <Button
              type="submit"
              size="sm"
              variant="outline"
              disabled={path.trim() === "" || save.isPending}
            >
              {t("knowledge.documents.include")}
            </Button>
          </form>
        </li>
      </ul>
      <p className="text-[13px] text-text-secondary">{t("knowledge.documents.kinds")}</p>
    </div>
  );
}
