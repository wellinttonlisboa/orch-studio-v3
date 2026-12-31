/** Kind of shared contract artifact. */
export type ContractKind = "openapi" | "avro" | "types";

/** One artifact of the shared contract. */
export interface SharedContract {
  kind: ContractKind;
  path: string;
  body: string;
}
