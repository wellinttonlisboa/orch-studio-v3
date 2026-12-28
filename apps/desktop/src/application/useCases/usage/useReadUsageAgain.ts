import { useMutation, useQueryClient } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { UsageReportInput } from "@/application/ports/usageGateway";

/** Asks the CLIs and their accounts for what is new, without waiting for the next time. */
export function useReadUsageAgain(input: UsageReportInput) {
  const { usage } = useGateways();
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => usage.getReport(input, true),
    // The numbers grow while everything is read: the report asks again by itself.
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ["usage", "report"] }),
  });
}
