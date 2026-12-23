import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useRagStatus } from "@/application/useCases/rag/useRagStatus";
import type { RagSearchHit } from "@/domain/rag/rag";
import { useReindexRag } from "@/application/useCases/rag/useReindexRag";
import { useSearchRag } from "@/application/useCases/rag/useSearchRag";
import { useUpdateRagConfig } from "@/application/useCases/rag/useUpdateRagConfig";
import { Button } from "@/presentation/components/ui/button";
import { RagConfigPanel } from "@/presentation/features/knowledge/RagConfigPanel";
import { RagSearchPanel } from "@/presentation/features/knowledge/RagSearchPanel";
import { RagStatusCards } from "@/presentation/features/knowledge/RagStatusCards";

export function RagTab({ projectId }: { projectId: string }) {
  const { t } = useTranslation();
  const statusQuery = useRagStatus(projectId);
  const updateConfig = useUpdateRagConfig(projectId);
  const reindex = useReindexRag(projectId);
  const search = useSearchRag(projectId);
  const [hits, setHits] = useState<RagSearchHit[]>([]);

  const status = statusQuery.data;

  return (
    <div className="space-y-4">
      {statusQuery.isLoading ? (
        <p className="text-sm text-text-secondary">{t("state.loading")}</p>
      ) : null}
      {statusQuery.isError ? <p className="text-sm text-destructive">{t("state.error")}</p> : null}
      {status ? (
        <div className="space-y-6">
          <RagStatusCards status={status.status} />
          {status.status.lastError ? (
            <p className="text-sm text-destructive" role="alert">
              {status.status.lastError}
            </p>
          ) : null}
          <div className="flex flex-wrap gap-2">
            <Button
              variant="outline"
              size="sm"
              animatedIcon="refresh"
              disabled={!status.config.enabled || reindex.isPending}
              onClick={() => void reindex.mutateAsync()}
            >
              {t("rag.action.reindex")}
            </Button>
          </div>
          <RagConfigPanel
            config={status.config}
            disabled={updateConfig.isPending}
            saving={updateConfig.isPending}
            onSave={(config) => void updateConfig.mutateAsync(config)}
          />
          <RagSearchPanel
            disabled={!status.config.enabled || search.isPending}
            searching={search.isPending}
            hits={hits}
            onSearch={async (query) => {
              const result = await search.mutateAsync({ query, limit: 10 });
              setHits(result);
            }}
          />
        </div>
      ) : null}
    </div>
  );
}
