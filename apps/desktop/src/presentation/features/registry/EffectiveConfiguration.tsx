import { Search } from "lucide-react";
import { Fragment, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import type { EffectiveItem } from "@/domain/registry/effectiveItem";
import type { ItemKind } from "@/domain/registry/itemKind";
import { ITEM_KINDS } from "@/domain/registry/itemKind";
import type { ItemOrigin } from "@/domain/registry/registryLayer";
import type { RegistryOverview } from "@/domain/registry/registryOverview";
import { Badge } from "@/presentation/components/ui/badge";
import { Card } from "@/presentation/components/ui/card";
import { Input } from "@/presentation/components/ui/input";
import { Segmented } from "@/presentation/components/ui/segmented";
import { Table, TableHead } from "@/presentation/components/ui/table";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";
import { EffectiveItemRow } from "@/presentation/features/registry/EffectiveItemRow";

type FilterId = "all" | "overrides" | "pinned";

const PRECEDENCE: readonly ItemOrigin[] = ["project", "workspace", "user", "organization"];

type EffectiveConfigurationProps = {
  overview: RegistryOverview;
  projectLabel: string;
  onPin: (item: EffectiveItem) => void;
  onOverride: (item: EffectiveItem) => void;
};

function itemsOf(overview: RegistryOverview, kind: ItemKind): EffectiveItem[] {
  if (kind === "rule") return overview.rules;
  if (kind === "hook") return overview.hooks;
  if (kind === "workflow") return overview.workflows;
  if (kind === "profile") return overview.profiles;
  return overview.skills;
}

/** Effective configuration tabs, search, filter, and table. */
export function EffectiveConfiguration({
  overview,
  projectLabel,
  onPin,
  onOverride,
}: EffectiveConfigurationProps) {
  const { t } = useTranslation();
  const [kind, setKind] = useState<ItemKind>("skill");
  const [filter, setFilter] = useState<FilterId>("all");
  const [query, setQuery] = useState("");
  const items = itemsOf(overview, kind);
  const visible = useMemo(() => {
    const needle = query.trim().toLowerCase();
    return items.filter((item) => {
      if (filter === "overrides" && item.resolution !== "overrides" && !item.localOverride) {
        return false;
      }
      if (filter === "pinned" && !item.pinned) {
        return false;
      }
      if (!needle) return true;
      return (
        item.slug.toLowerCase().includes(needle) || item.description.toLowerCase().includes(needle)
      );
    });
  }, [filter, items, query]);
  const overrides = items.filter(
    (item) => item.resolution === "overrides" || item.localOverride,
  ).length;
  const pinned = items.filter((item) => item.pinned).length;

  return (
    <section className="space-y-2" data-testid="registry-effective">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <p className="text-sm">
          <span className="font-semibold">{t("registry.effective.title")}</span>{" "}
          <span className="text-text-muted">
            {t("registry.effective.resolved", { project: projectLabel })}
          </span>
        </p>
        <p className="flex items-center gap-1 text-xs text-text-muted">
          <span>{t("registry.effective.precedenceLabel")}</span>
          {PRECEDENCE.map((layer, index) => (
            <Fragment key={layer}>
              {index > 0 ? <span aria-hidden>&gt;</span> : null}
              <span className="font-semibold text-text-primary">
                {t(`registry.layer.${layer}`)}
              </span>
            </Fragment>
          ))}
        </p>
      </div>
      <Card className="gap-0 overflow-hidden rounded-xl py-0 shadow-none">
        <Tabs value={kind} onValueChange={(value) => setKind(value as ItemKind)}>
          <div className="flex flex-wrap items-center justify-between gap-2 border-b border-border-hairline px-4 pt-2">
            <TabsList variant="line">
              {ITEM_KINDS.map((own) => (
                <TabsTrigger key={own} value={own} data-testid={`registry-tab-${own}`}>
                  {t(`registry.tab.${own}`)}
                  <Badge variant="secondary" className="rounded-full">
                    {itemsOf(overview, own).length}
                  </Badge>
                </TabsTrigger>
              ))}
            </TabsList>
            <div className="flex items-center gap-2 pb-2">
              <div className="relative">
                <Search className="pointer-events-none absolute top-1/2 left-2 size-3.5 -translate-y-1/2 text-text-muted" />
                <Input
                  className="h-8 w-44 pl-7"
                  value={query}
                  onChange={(event) => setQuery(event.target.value)}
                  placeholder={t(`registry.search.${kind}`)}
                  data-testid="registry-search"
                />
              </div>
              <Segmented
                label={t("registry.filter.label")}
                value={filter}
                onChange={setFilter}
                data-testid="registry-filter"
                options={[
                  { value: "all", label: t("registry.filter.all") },
                  { value: "overrides", label: t("registry.filter.overrides") },
                  { value: "pinned", label: t("registry.filter.pinned") },
                ]}
              />
            </div>
          </div>
          {ITEM_KINDS.map((own) => (
            <TabsContent key={own} value={own} className="px-4 pb-2">
              <Table>
                <thead>
                  <tr>
                    <TableHead>{t(`registry.column.${own}`)}</TableHead>
                    <TableHead>{t("registry.column.origin")}</TableHead>
                    <TableHead>{t("registry.column.version")}</TableHead>
                    <TableHead>{t("registry.column.resolution")}</TableHead>
                    <TableHead className="text-right">{t("registry.column.actions")}</TableHead>
                  </tr>
                </thead>
                <tbody>
                  {visible.map((item) => (
                    <EffectiveItemRow
                      key={`${item.kind}-${item.slug}`}
                      item={item}
                      onPin={onPin}
                      onOverride={onOverride}
                    />
                  ))}
                </tbody>
              </Table>
            </TabsContent>
          ))}
        </Tabs>
      </Card>
      <div className="flex flex-wrap items-center justify-between gap-2 text-xs text-text-muted">
        <p>
          {t("registry.effective.counts", {
            count: items.length,
            kind: t(`registry.tab.${kind}`).toLowerCase(),
            overrides,
            pinned,
          })}
        </p>
        <p>{t("registry.effective.pinnedHint")}</p>
      </div>
    </section>
  );
}
