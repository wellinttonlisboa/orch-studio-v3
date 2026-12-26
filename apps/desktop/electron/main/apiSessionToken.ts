import { randomBytes } from "node:crypto";

/** One secret per app launch, shared only with the sidecar. */
export function createApiSessionToken(): string {
  return randomBytes(32).toString("hex");
}
