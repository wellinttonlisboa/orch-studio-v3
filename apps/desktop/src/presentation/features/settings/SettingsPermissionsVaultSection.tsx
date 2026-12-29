import { Link } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { useHasProject } from "@/application/useCases/useHasProject";
import { useVaultStatus } from "@/application/useCases/vault/useVaultStatus";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";

export function SettingsPermissionsVaultSection() {
  const { t } = useTranslation();
  const hasProject = useHasProject();
  const statusQuery = useVaultStatus();
  const backend = statusQuery.data
    ? t(`vault.backend.${statusQuery.data.backend}`)
    : t("vault.backend.unknown");

  return (
    <div className="space-y-4 rounded-lg border border-border-hairline bg-surface-2 p-4">
      <div className="space-y-1">
        <h2 className="text-sm font-medium text-text-primary">
          {t("settings.permissionsVault.title")}
        </h2>
        <p className="text-sm text-text-secondary">{t("settings.permissionsVault.subtitle")}</p>
      </div>
      <ul className="space-y-2 text-sm text-text-secondary">
        <li>{t("settings.permissionsVault.policy.layer1")}</li>
        <li>{t("settings.permissionsVault.policy.layer2")}</li>
        <li>{t("settings.permissionsVault.policy.vault")}</li>
      </ul>
      <div className="flex flex-wrap items-center gap-2">
        <Badge variant="outline">{t("vault.backend.badge", { backend })}</Badge>
        {hasProject ? (
          <Button asChild variant="outline" size="sm">
            <Link to="/vault">{t("settings.permissionsVault.link.vault")}</Link>
          </Button>
        ) : null}
        <Button asChild variant="outline" size="sm">
          <Link to="/agents">{t("settings.permissionsVault.link.profiles")}</Link>
        </Button>
      </div>
    </div>
  );
}
