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
