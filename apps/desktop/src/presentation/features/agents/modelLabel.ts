import type { TFunction } from "i18next";
import {
  type ModelEntry,
  PROVIDER_DEFAULT_MODEL_ID,
} from "@/domain/agentProfile/providerModelCatalog";

/** Model names are proper names; the provider's own choice is a phrase, so it is translated. */
export function modelLabel(model: ModelEntry, t: TFunction): string {
  return model.modelId === PROVIDER_DEFAULT_MODEL_ID
    ? t("agentProfiles.model.providerDefault")
    : model.label;
}
