import { Pencil, Pin } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { EffectiveItem } from "@/domain/registry/effectiveItem";
import { Button } from "@/presentation/components/ui/button";
import { TableCell } from "@/presentation/components/ui/table";
import { REGISTRY_KIND_ICON } from "@/presentation/features/registry/registryKindIcon";
import { RegistryOriginBadge } from "@/presentation/features/registry/registryOriginBadge";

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
  const KindIcon = REGISTRY_KIND_ICON[item.kind];
  return (
    <tr data-testid={`registry-item-${item.slug}`}>
      <TableCell className="py-1.5">
        <div className="flex min-w-0 items-center gap-2.5">
          <span className="grid size-8 shrink-0 place-items-center rounded-lg bg-primary/10 text-primary">
            <KindIcon className="size-3.5" aria-hidden />
          </span>
          <div className="min-w-0">
            <p className="font-medium">{item.slug}</p>
            <p className="truncate text-xs text-text-muted">{item.description}</p>
          </div>
        </div>
      </TableCell>
      <TableCell className="py-1.5">
        <RegistryOriginBadge origin={item.origin} />
      </TableCell>
      <TableCell className="py-1.5">{t("registry.version", { version: item.version })}</TableCell>
      <TableCell className="py-1.5 text-text-secondary">{resolutionText(item, t)}</TableCell>
      <TableCell className="py-1.5">
        <div className="flex justify-end gap-1.5">
          {item.pinned ? (
            <Button
              type="button"
              variant="outline"
              size="sm"
              disabled
              className="border-primary/30 bg-primary/10 text-primary"
            >
              <Pin className="size-3.5" aria-hidden />
              {t("registry.action.pinned")}
            </Button>
          ) : (
            <Button
              type="button"
              variant="outline"
              size="sm"
              data-testid={`registry-pin-${item.slug}`}
              onClick={() => onPin(item)}
            >
              <Pin className="size-3.5" aria-hidden />
              {t("registry.action.pin")}
            </Button>
          )}
          <Button
            type="button"
            variant="outline"
            size="sm"
            data-testid={`registry-override-${item.slug}`}
            onClick={() => onOverride(item)}
          >
            <Pencil className="size-3.5" aria-hidden />
            {item.localOverride ? t("registry.action.editOverride") : t("registry.action.override")}
          </Button>
        </div>
      </TableCell>
    </tr>
  );
}
