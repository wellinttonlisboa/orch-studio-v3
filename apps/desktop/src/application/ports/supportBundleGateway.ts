import type { TransportKind } from "@/application/ports/systemGateway";
import type { SupportBundle } from "@/domain/doctor/supportBundle";

export type SupportBundleGateway = {
  readonly kind: TransportKind;
  fetchSupportBundle(): Promise<SupportBundle>;
};
