import { useTranslation } from "react-i18next";
import type { RagIndexStatus } from "@/domain/rag/rag";
import { Card, CardContent, CardHeader, CardTitle } from "@/presentation/components/ui/card";

function formatTimestamp(ms: number | null, locale: string): string {
  if (ms == null) {
    return "—";
  }
  return new Date(ms).toLocaleString(locale);
}

export function RagStatusCards({ status }: { status: RagIndexStatus }) {
  const { t, i18n } = useTranslation();

  return (
    <div className="grid gap-3 sm:grid-cols-3">
      <Card className="border-border bg-card/80 shadow-xs">
        <CardHeader className="pb-2">
          <CardTitle className="text-sm font-medium text-text-secondary">
            {t("rag.status.documents")}
          </CardTitle>
        </CardHeader>
        <CardContent className="text-2xl font-semibold">{status.documentCount}</CardContent>
      </Card>
      <Card className="border-border bg-card/80 shadow-xs">
        <CardHeader className="pb-2">
          <CardTitle className="text-sm font-medium text-text-secondary">
            {t("rag.status.chunks")}
          </CardTitle>
        </CardHeader>
        <CardContent className="text-2xl font-semibold">{status.chunkCount}</CardContent>
      </Card>
      <Card className="border-border bg-card/80 shadow-xs">
        <CardHeader className="pb-2">
          <CardTitle className="text-sm font-medium text-text-secondary">
            {t("rag.status.lastIndexed")}
          </CardTitle>
        </CardHeader>
        <CardContent className="text-sm font-medium">
          {formatTimestamp(status.lastIndexedAtUnixMs, i18n.language)}
        </CardContent>
      </Card>
    </div>
  );
}
