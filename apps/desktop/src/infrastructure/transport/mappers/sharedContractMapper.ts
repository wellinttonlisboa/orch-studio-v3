import type { ContractKind, SharedContract } from "@/domain/initiative/sharedContract";
import type { SharedContractDto } from "@/infrastructure/generated/bindings";

function kindOf(value: string): ContractKind {
  if (value === "avro" || value === "types") {
    return value;
  }
  return "openapi";
}

/** Maps a shared contract DTO to the domain. */
export function mapSharedContract(dto: SharedContractDto): SharedContract {
  return {
    kind: kindOf(dto.kind),
    path: dto.path,
    body: dto.body,
  };
}
