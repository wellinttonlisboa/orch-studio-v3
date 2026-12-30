import { Building2, Folder, Layers, Pencil, Pin, User } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { EffectiveItem } from "@/domain/registry/effectiveItem";
import type { ItemOrigin } from "@/domain/registry/registryLayer";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { TableCell } from "@/presentation/components/ui/table";
import { REGISTRY_KIND_ICON } from "@/presentation/features/registry/registryKindIcon";
import { cn } from "@/presentation/lib/cn";

const ORIGIN_ICON: Record<ItemOrigin, typeof Folder> = {
  project: Folder,
  organization: Building2,
  user: User,
  workspace: Layers,
};

const ORIGIN_CLASS: Record<ItemOrigin, string> = {
  project: "border-status-emerald/35 bg-status-emerald/10 text-status-emerald",
  workspace: "border-primary/30 bg-primary/10 text-primary",
  user: "border-status-blue/35 bg-status-blue/10 text-status-blue",
  organization: "border-border-hairline bg-surface-docked text-text-secondary",
};

type EffectiveItemRowProps = {
  item: EffectiveItem;
  onPin: (item: EffectiveItem) => void;
  onOverride: (item: EffectiveItem) => void;
};

function resolutionText(
  item: EffectiveItem,
  t: (key: string, options?: Record<string, string>) => string,
): string {
  if (item.resolution === "pinned" && item.pinnedCommit) {
    return t("registry.resolution.pinned", { sha: item.pinnedCommit });
  }
  if (item.resolution === "overrides" && item.overridesOrigin && item.overridesVersion) {
    return t("registry.resolution.overrides", {
      origin: t(`registry.layer.${item.overridesOrigin}`),
      version: item.overridesVersion,
    });
  }
  return t("registry.resolution.inherited");
}

/** One row of the effective configuration table. */
export function EffectiveItemRow({ item, onPin, onOverride }: EffectiveItemRowProps) {
  const { t } = useTranslation();
  const OriginIcon = ORIGIN_ICON[item.origin];
  const KindIcon = REGISTRY_KIND_ICON[item.kind];
  return (
    <tr data-testid={`registry-item-${item.slug}`}>
      <TableCell>
        <div className="flex min-w-0 items-start gap-2">
          <KindIcon className="mt-0.5 size-3.5 shrink-0 text-primary" aria-hidden />
          <div className="min-w-0">
            <p className="font-medium">{item.slug}</p>
            <p className="truncate text-xs text-text-muted">{item.description}</p>
          </div>
        </div>
      </TableCell>
      <TableCell>
        <Badge variant="outline" className={cn("gap-1", ORIGIN_CLASS[item.origin])}>
          <OriginIcon className="size-3" aria-hidden />
          {t(`registry.layer.${item.origin}`)}
        </Badge>
      </TableCell>
      <TableCell>{t("registry.version", { version: item.version })}</TableCell>
      <TableCell className="text-text-secondary">{resolutionText(item, t)}</TableCell>
      <TableCell>
        <div className="flex justify-end gap-1.5">
          {item.pinned ? (
            <Button type="button" size="xs" disabled>
              <Pin className="size-3" aria-hidden />
              {t("registry.action.pinned")}
            </Button>
          ) : (
            <Button
              type="button"
              variant="outline"
              size="xs"
              data-testid={`registry-pin-${item.slug}`}
              onClick={() => onPin(item)}
            >
              <Pin className="size-3" aria-hidden />
              {t("registry.action.pin")}
            </Button>
          )}
          <Button
            type="button"
            variant="outline"
            size="xs"
            data-testid={`registry-override-${item.slug}`}
            onClick={() => onOverride(item)}
          >
            <Pencil className="size-3" aria-hidden />
            {item.localOverride ? t("registry.action.editOverride") : t("registry.action.override")}
          </Button>
        </div>
      </TableCell>
    </tr>
  );
}
