import { Building2, Folder, Layers, User } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { ItemOrigin } from "@/domain/registry/registryLayer";
import { Badge } from "@/presentation/components/ui/badge";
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

type RegistryOriginBadgeProps = {
  origin: ItemOrigin;
  compact?: boolean;
};

/** Tinted origin or layer pill with its icon. */
export function RegistryOriginBadge({ origin, compact = false }: RegistryOriginBadgeProps) {
  const { t } = useTranslation();
  const Icon = ORIGIN_ICON[origin];
  return (
    <Badge
      variant="outline"
      className={cn(
        "gap-1 rounded-full py-0.5",
        compact ? "px-1.5 text-[11px]" : "px-2",
        ORIGIN_CLASS[origin],
      )}
    >
      <Icon className="size-3" aria-hidden />
      {t(`registry.layer.${origin}`)}
    </Badge>
  );
}
