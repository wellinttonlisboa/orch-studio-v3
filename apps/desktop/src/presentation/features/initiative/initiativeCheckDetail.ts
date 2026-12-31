import type { TFunction } from "i18next";
import type { ContractCheckKind } from "@/domain/initiative/contractCheck";

/** Detail line of a contract check, from the subject the API returned. */
export function checkDetail(t: TFunction, kind: ContractCheckKind, detail: string): string {
  if (detail === "missing" || detail.length === 0) {
    return t("initiative.checkDetail.missing");
  }
  if (kind === "openapi_valid") {
    const [endpoints = "0", schemas = "0"] = detail.split("|");
    return t("initiative.checkDetail.openapi_valid", {
      endpoints: Number(endpoints),
      schemas: Number(schemas),
    });
  }
  if (kind === "dag_acyclic") {
    const [cards = "0", waves = "0"] = detail.split("|");
    return t("initiative.checkDetail.dag_acyclic", {
      cards: Number(cards),
      waves: Number(waves),
    });
  }
  return t("initiative.checkDetail.avro_backward_compatible", { subject: detail });
}
