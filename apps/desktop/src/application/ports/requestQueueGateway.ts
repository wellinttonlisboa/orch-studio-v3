import type { TransportKind } from "@/application/ports/systemGateway";
import type {
  DispatchChoice,
  DispatchResult,
  QueuedRequest,
  RequestPreflight,
  RequestWorkType,
} from "@/domain/requestQueue/queuedRequest";

/** Port for requests that wait for a plan, and for dispatching them. */
export interface RequestQueueGateway {
  readonly kind: TransportKind;
  listQueued(): Promise<QueuedRequest[]>;
  dispatch(
    projectId: string,
    workType: RequestWorkType,
    providerSlug: string,
    prompt: string,
    choice: DispatchChoice,
  ): Promise<DispatchResult>;
  preflight(projectId: string, workType: RequestWorkType): Promise<RequestPreflight>;
  runNow(id: string): Promise<DispatchResult>;
  cancel(id: string): Promise<void>;
}
