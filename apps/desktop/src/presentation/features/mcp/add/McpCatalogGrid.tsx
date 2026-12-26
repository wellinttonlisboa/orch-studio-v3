import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useMcpCatalog } from "@/application/useCases/mcp/useMcpCatalog";
import type { McpCatalogEntry } from "@/domain/mcp/mcp";
import { BrandIcon } from "@/presentation/components/BrandIcon";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { NativeSelect, NativeSelectOption } from "@/presentation/components/ui/native-select";
import { RequestErrorText } from "@/presentation/features/mcp/RequestErrorText";

type Props = {
  /** Ids already used where the server would go. */
  taken: string[];
  pending: boolean;
  onPick: (entry: McpCatalogEntry) => void;
};

function accessKey(entry: McpCatalogEntry): string {
  if (entry.signIn !== "none") return `mcp.access.${entry.signIn}`;
  if (!entry.inputs.length) return "mcp.access.none";
  return entry.inputs.some((input) => input.required) ? "mcp.access.key" : "mcp.access.optionalKey";
}

export function McpCatalogGrid({ taken, pending, onPick }: Props) {
  const { t } = useTranslation();
  const catalog = useMcpCatalog();
  const [query, setQuery] = useState("");
  const [category, setCategory] = useState("all");

  const all = catalog.data ?? [];
  const categories = [...new Set(all.map((entry) => entry.category))];
  const text = query.trim().toLowerCase();
  const shown = all.filter(
    (entry) =>
      (category === "all" || entry.category === category) &&
      [entry.name, entry.publisher, t(`mcp.catalog.${entry.id}`)].some((value) =>
        value.toLowerCase().includes(text),
      ),
  );

  return (
    <>
      <div className="flex flex-wrap gap-2">
        <Input
          type="search"
          className="min-w-56 flex-1"
          aria-label={t("mcp.add.search")}
          placeholder={t("mcp.add.search")}
          value={query}
          onChange={(event) => setQuery(event.target.value)}
        />
        <NativeSelect
          aria-label={t("mcp.add.category")}
          value={category}
          onChange={(event) => setCategory(event.target.value)}
        >
          {["all", ...categories].map((option) => (
            <NativeSelectOption key={option} value={option}>
              {t(`mcp.category.${option}`)}
            </NativeSelectOption>
          ))}
        </NativeSelect>
      </div>
      {catalog.isPending ? (
        <p className="text-sm text-muted-foreground">{t("state.loading")}</p>
      ) : null}
      {catalog.isError ? (
        <p role="alert" className="text-sm text-destructive">
          <RequestErrorText error={catalog.error} />
        </p>
      ) : null}
      {catalog.isSuccess && !shown.length ? (
        <p className="text-sm text-muted-foreground">{t("mcp.add.noMatch")}</p>
      ) : null}
      <ul className="-mx-1 grid min-h-0 flex-1 auto-rows-max gap-3 overflow-y-auto px-1 pb-1 sm:grid-cols-2 lg:grid-cols-3">
        {shown.map((entry) => (
          <li key={entry.id} className="flex flex-col gap-2 rounded-lg border bg-card p-3">
            <div className="flex items-center gap-2.5">
              <BrandIcon name={entry.name} slug={entry.icon} />
              <div className="min-w-0">
                <p className="truncate text-sm font-medium">{entry.name}</p>
                <p className="truncate text-xs text-muted-foreground">
                  {entry.official
                    ? t("mcp.add.official", { publisher: entry.publisher })
                    : entry.publisher}
                </p>
              </div>
            </div>
            <p className="flex-1 text-xs text-muted-foreground">{t(`mcp.catalog.${entry.id}`)}</p>
            <div className="flex items-center justify-between gap-2">
              <Badge variant="secondary">{t(accessKey(entry))}</Badge>
              {taken.includes(entry.id) ? (
                <Badge variant="outline">{t("mcp.add.taken")}</Badge>
              ) : (
                <Button
                  variant="outline"
                  size="xs"
                  animatedIcon="plus"
                  disabled={pending}
                  aria-label={t("mcp.add.named", { name: entry.name })}
                  onClick={() => onPick(entry)}
                >
                  {t("mcp.action.addOne")}
                </Button>
              )}
            </div>
          </li>
        ))}
      </ul>
    </>
  );
}
