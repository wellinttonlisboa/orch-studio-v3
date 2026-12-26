/** Leaves the choice of model to the provider. */
export const PROVIDER_DEFAULT_MODEL_ID = "default";

export interface ModelEntry {
  modelId: string;
  label: string;
  supportedReasoningEfforts: string[];
}

export interface ProviderModelCatalog {
  providerId: string;
  providerLabel: string;
  models: ModelEntry[];
}
