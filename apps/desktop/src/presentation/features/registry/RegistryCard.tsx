import { Building2, GitBranch, Layers, Tag, User } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { Registry } from "@/domain/registry/registry";
import type { RegistryLayer } from "@/domain/registry/registryLayer";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Card } from "@/presentation/components/ui/card";
import { useFormats } from "@/presentation/hooks/useFormats";

const LAYER_ICON: Record<RegistryLayer, typeof Building2> = {
  organization: Building2,
  user: User,
  workspace: Layers,
};

type RegistryCardProps = {
  registry: Registry;
  onRemove: (id: string) => void;
};

/** One git registry card. */
export function RegistryCard({ registry, onRemove }: RegistryCardProps) {
  const { t } = useTranslation();
  const formats = useFormats();
  const Icon = LAYER_ICON[registry.layer];
  const statusVariant =
    registry.status === "up_to_date"
      ? "success"
      : registry.status === "error"
        ? "destructive"
        : "warning";
  const statusLabel =
    registry.status === "up_to_date"
      ? t("registry.status.upToDate")
      : registry.status === "error"
        ? t("registry.status.error")
        : t("registry.status.updatesAvailable");

  return (
    <Card
      className="min-w-0 gap-3 overflow-hidden rounded-xl px-4 py-3 shadow-none"
      data-testid={`registry-card-${registry.layer}`}
    >
      <div className="flex items-start justify-between gap-2">
        <div className="flex min-w-0 items-center gap-2">
          <Icon className="size-4 shrink-0 text-text-secondary" aria-hidden />
          <span className="text-xs text-text-muted">{t(`registry.layer.${registry.layer}`)}</span>
          <span className="truncate text-sm font-semibold">{registry.name}</span>
        </div>
        <Badge variant={statusVariant}>{statusLabel}</Badge>
      </div>
      <p className="truncate text-xs text-text-secondary">{registry.displayUrl}</p>
      <div className="flex items-center justify-between gap-2 text-xs text-text-muted">
        <span className="flex items-center gap-2">
          {registry.refIsTag ? (
            <Tag className="size-3.5" aria-hidden />
          ) : (
            <GitBranch className="size-3.5" aria-hidden />
          )}
          <span>
            {registry.refIsTag ? t("registry.ref.tag") : t("registry.ref.branch")} {registry.gitRef}
          </span>
          {registry.commitShort ? <span>{registry.commitShort}</span> : null}
        </span>
        <span className="flex items-center gap-2">
          {registry.lastSyncUnixMs
            ? t("registry.syncedAgo", { ago: formats.shortAgo(registry.lastSyncUnixMs) })
            : t("registry.neverSynced")}
          <Button
            type="button"
            variant="ghost"
            size="xs"
            data-testid={`registry-remove-${registry.layer}`}
            onClick={() => onRemove(registry.id)}
          >
            {t("registry.remove")}
          </Button>
        </span>
      </div>
    </Card>
  );
}
