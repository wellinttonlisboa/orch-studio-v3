/** Lifecycle of an initiative. */
export type InitiativeStatus =
  | "planning"
  | "awaiting_contract_approval"
  | "running"
  | "reviewing_changeset"
  | "done"
  | "canceled"
  | "stopped";

/** Whether a person must act. */
export function initiativeNeedsPerson(status: InitiativeStatus): boolean {
  return status === "awaiting_contract_approval" || status === "reviewing_changeset";
}

/** Whether the initiative still counts as live work. */
export function initiativeIsOpen(status: InitiativeStatus): boolean {
  return status !== "done" && status !== "canceled";
}
