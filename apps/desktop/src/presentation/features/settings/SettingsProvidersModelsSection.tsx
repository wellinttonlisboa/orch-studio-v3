import { useQuery } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { modelLabel } from "@/presentation/features/agents/modelLabel";

export function SettingsProvidersModelsSection() {
  const { t } = useTranslation();
  const { agentProfile } = useGateways();
  const catalogQuery = useQuery({
    queryKey: ["provider-model-catalog", agentProfile.kind],
    queryFn: () => agentProfile.listProviderModelCatalog(),
  });

  return (
    <section className="space-y-4 rounded-lg border border-border-hairline bg-surface-2 p-4">
      <div>
        <h2 className="text-sm font-medium text-text-primary">
          {t("settings.providersModels.title")}
        </h2>
        <p className="text-xs text-text-secondary">{t("settings.providersModels.subtitle")}</p>
      </div>
      {catalogQuery.isLoading ? (
        <p className="text-sm text-text-secondary">{t("state.loading")}</p>
      ) : null}
      <ul className="space-y-4">
        {(catalogQuery.data ?? []).map((provider) => (
          <li key={provider.providerId} className="rounded-md border border-border-hairline p-3">
            <p className="text-sm font-medium text-text-primary">{provider.providerLabel}</p>
            <p className="font-mono text-[10px] text-text-secondary">{provider.providerId}</p>
            <ul className="mt-2 space-y-1">
              {provider.models.map((model) => (
                <li key={model.modelId} className="flex flex-wrap items-baseline gap-2 text-xs">
                  <span className="text-text-primary">{modelLabel(model, t)}</span>
                  <span className="font-mono text-text-secondary">{model.modelId}</span>
                  <span className="text-text-secondary">
                    {model.supportedReasoningEfforts
                      .map((effort) => t(`agentProfiles.reasoning.${effort}`))
                      .join(" · ")}
                  </span>
                </li>
              ))}
            </ul>
          </li>
        ))}
      </ul>
    </section>
  );
}
