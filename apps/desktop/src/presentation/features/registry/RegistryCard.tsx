import { Check, GitBranch, GitFork, Lock, MoreHorizontal, RefreshCw, Tag } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { Registry } from "@/domain/registry/registry";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Card } from "@/presentation/components/ui/card";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";
import { RegistryOriginBadge } from "@/presentation/features/registry/registryOriginBadge";
import { useFormats } from "@/presentation/hooks/useFormats";

type RegistryCardProps = {
  registry: Registry;
  onRemove: (id: string) => void;
};

/** One git registry card. */
export function RegistryCard({ registry, onRemove }: RegistryCardProps) {
  const { t } = useTranslation();
  const formats = useFormats();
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
  const StatusIcon = registry.status === "up_to_date" ? Check : RefreshCw;

  return (
    <Card
      className="group relative min-w-0 gap-2 overflow-hidden rounded-xl px-2.5 py-2.5 shadow-none"
      data-testid={`registry-card-${registry.layer}`}
    >
      <div className="flex items-start justify-between gap-1.5">
        <div className="flex min-w-0 items-center gap-1.5">
          <RegistryOriginBadge origin={registry.layer} compact />
          <span className="min-w-0 truncate text-[13px] font-semibold">{registry.name}</span>
        </div>
        <Badge variant={statusVariant} className="shrink-0 gap-1 rounded-full px-1.5 text-[11px]">
          <StatusIcon className="size-3" aria-hidden />
          {statusLabel}
        </Badge>
        <DropdownMenu>
          <DropdownMenuTrigger asChild>
            <Button
              type="button"
              variant="ghost"
              size="icon-xs"
              className="absolute right-2 bottom-2 opacity-0 group-hover:opacity-100 group-focus-within:opacity-100"
              aria-label={t("registry.card.menu")}
              data-testid={`registry-card-menu-${registry.layer}`}
            >
              <MoreHorizontal className="size-3.5" aria-hidden />
            </Button>
          </DropdownMenuTrigger>
          <DropdownMenuContent align="end">
            <DropdownMenuItem
              data-testid={`registry-remove-${registry.layer}`}
              onSelect={() => onRemove(registry.id)}
            >
              {t("registry.remove")}
            </DropdownMenuItem>
          </DropdownMenuContent>
        </DropdownMenu>
      </div>
      <p className="flex min-w-0 items-center gap-1.5 truncate text-xs text-text-secondary">
        <GitFork className="size-3.5 shrink-0" aria-hidden />
        <span className="truncate">{registry.displayUrl}</span>
      </p>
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
          {registry.commitShort ? (
            <span className="flex items-center gap-1">
              <Lock className="size-3" aria-hidden />
              {registry.commitShort}
            </span>
          ) : null}
        </span>
        <span>
          {registry.lastSyncUnixMs
            ? t("registry.syncedAgo", { ago: formats.shortAgo(registry.lastSyncUnixMs) })
            : t("registry.neverSynced")}
        </span>
      </div>
    </Card>
  );
}
