import type { ContractCheck, ContractCheckKind } from "@/domain/initiative/contractCheck";
import type { ContractCheckDto } from "@/infrastructure/generated/bindings";

function kindOf(value: string): ContractCheckKind {
  if (value === "avro_backward_compatible" || value === "dag_acyclic") {
    return value;
  }
  return "openapi_valid";
}

/** Maps a contract check DTO to the domain. */
export function mapContractCheck(dto: ContractCheckDto): ContractCheck {
  return {
    kind: kindOf(dto.kind),
    passed: dto.passed,
    detail: dto.detail,
  };
}
