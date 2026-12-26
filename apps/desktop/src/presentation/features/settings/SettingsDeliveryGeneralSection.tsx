import { useTranslation } from "react-i18next";

export function SettingsDeliveryGeneralSection() {
  const { t } = useTranslation();
  return (
    <div
      className="space-y-3 rounded-lg border border-border-hairline bg-surface-2 p-4"
      data-testid="settings-delivery-general"
    >
      <h2 className="text-sm font-medium text-text-primary">{t("settings.delivery.title")}</h2>
      <p className="text-sm text-text-secondary">{t("settings.delivery.generalDescription")}</p>
      <p className="text-xs text-text-muted">{t("settings.delivery.perSessionHint")}</p>
    </div>
  );
}
