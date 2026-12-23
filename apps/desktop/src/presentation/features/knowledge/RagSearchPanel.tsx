import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { RagSearchHit } from "@/domain/rag/rag";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Card } from "@/presentation/components/ui/card";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";

type Props = {
  disabled: boolean;
  searching: boolean;
  hits: RagSearchHit[];
  onSearch: (query: string) => void;
};

export function RagSearchPanel({ disabled, searching, hits, onSearch }: Props) {
  const { t } = useTranslation();
  const [query, setQuery] = useState("");

  return (
    <div className="space-y-3">
      <div className="flex flex-wrap items-end gap-2">
        <div className="min-w-[min(100%,20rem)] flex-1 space-y-2">
          <Label htmlFor="rag-search">{t("rag.search.label")}</Label>
          <Input
            id="rag-search"
            disabled={disabled}
            value={query}
            placeholder={t("rag.search.placeholder")}
            onChange={(e) => setQuery(e.target.value)}
            onKeyDown={(e) => {
              if (e.key === "Enter" && query.trim()) {
                onSearch(query.trim());
              }
            }}
          />
        </div>
        <Button
          disabled={disabled || searching || !query.trim()}
          animatedIcon="search"
          onClick={() => onSearch(query.trim())}
        >
          {t("rag.search.run")}
        </Button>
      </div>
      {hits.length > 0 ? (
        <ul className="space-y-2">
          {hits.map((hit) => (
            <li key={`${hit.sourcePath}-${hit.chunkIndex}`}>
              <Card className="gap-2 border-border bg-card/80 py-3 shadow-xs">
                <div className="flex flex-wrap items-center gap-2 px-4">
                  <Badge variant="secondary">{hit.score.toFixed(2)}</Badge>
                  <span className="text-xs text-text-secondary">{hit.sourcePath}</span>
                </div>
                <p className="px-4 text-sm text-text-primary">{hit.snippet}</p>
              </Card>
            </li>
          ))}
        </ul>
      ) : null}
    </div>
  );
}
