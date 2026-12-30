/** Named contract check. */
export type ContractCheckKind = "openapi_valid" | "avro_backward_compatible" | "dag_acyclic";

/** Result of one contract check. */
export interface ContractCheck {
  kind: ContractCheckKind;
  passed: boolean;
  detail: string;
}
