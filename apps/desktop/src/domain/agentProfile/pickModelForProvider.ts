import type { ProviderModelCatalog } from "@/domain/agentProfile/providerModelCatalog";

/** Picks a model and reasoning effort when the CLI provider changes. */
export function pickModelForProvider(
  catalog: ProviderModelCatalog[],
  providerId: string,
  currentModelId: string,
  currentReasoningEffort: string,
): { modelId: string; reasoningEffort: string } {
  const entry = catalog.find((row) => row.providerId === providerId);
  const models = entry?.models ?? [];
  if (models.length === 0) {
    return { modelId: currentModelId, reasoningEffort: currentReasoningEffort };
  }
  const model = models.find((row) => row.modelId === currentModelId) ?? models[0];
  const efforts = model.supportedReasoningEfforts;
  const reasoningEffort = efforts.includes(currentReasoningEffort)
    ? currentReasoningEffort
    : (efforts[0] ?? currentReasoningEffort);
  return { modelId: model.modelId, reasoningEffort };
}
