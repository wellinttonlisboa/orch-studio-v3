import { useTranslation } from "react-i18next";
import { useUpdateUsagePrivacySettings } from "@/application/useCases/usage/useUpdateUsagePrivacySettings";
import { useUsagePrivacySettings } from "@/application/useCases/usage/useUsagePrivacySettings";
import { Label } from "@/presentation/components/ui/label";
import { PanelHeader } from "@/presentation/components/ui/panel-header";
import { Switch } from "@/presentation/components/ui/switch";
import { CliHistorySetting } from "@/presentation/features/settings/CliHistorySetting";

export function SettingsUsageQuotasSection() {
  const { t } = useTranslation();
  const privacy = useUsagePrivacySettings();
  const updatePrivacy = useUpdateUsagePrivacySettings();

  const settings = privacy.data;

  return (
    <section className="space-y-4" data-testid="settings-usage-quotas">
      <PanelHeader
        title={t("settings.usageQuotas.title")}
        description={t("settings.usageQuotas.subtitle")}
        headingTestId="settings-usage-quotas-heading"
      />
      {settings ? (
        <div className="flex items-center justify-between gap-4 rounded-lg border border-border px-4 py-3">
          <div>
            <Label htmlFor="redact-vault-secrets">{t("settings.usageQuotas.redactSecrets")}</Label>
            <p className="text-xs text-text-secondary">
              {t("settings.usageQuotas.redactSecretsHint")}
            </p>
          </div>
          <Switch
            id="redact-vault-secrets"
            data-testid="settings-redact-vault-secrets"
            checked={settings.redactVaultSecrets}
            disabled={updatePrivacy.isPending}
            onCheckedChange={(checked: boolean) =>
              updatePrivacy.mutate({
                ...settings,
                redactVaultSecrets: checked,
              })
            }
          />
        </div>
      ) : null}
      {settings ? (
        <div className="flex items-center justify-between gap-4 rounded-lg border border-border px-4 py-3">
          <div>
            <Label htmlFor="quota-polling-enabled">{t("settings.usageQuotas.quotaPolling")}</Label>
            <p className="text-xs text-text-secondary">
              {t("settings.usageQuotas.quotaPollingHint")}
            </p>
          </div>
          <Switch
            id="quota-polling-enabled"
            data-testid="settings-quota-polling-enabled"
            checked={settings.quotaPollingEnabled}
            disabled={updatePrivacy.isPending}
            onCheckedChange={(checked: boolean) =>
              updatePrivacy.mutate({
                ...settings,
                quotaPollingEnabled: checked,
              })
            }
          />
        </div>
      ) : null}
      <CliHistorySetting />
    </section>
  );
}
