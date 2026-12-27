import { useMutation } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import type { SupportBundle } from "@/domain/doctor/supportBundle";

function downloadSupportBundleJson(bundle: SupportBundle) {
  const blob = new Blob([JSON.stringify(bundle, null, 2)], { type: "application/json" });
  const url = URL.createObjectURL(blob);
  const anchor = document.createElement("a");
  anchor.href = url;
  anchor.download = `code-studio-support-bundle-${bundle.generatedAtUnixMs}.json`;
  anchor.click();
  URL.revokeObjectURL(url);
}

export function useExportSupportBundle() {
  const { supportBundle } = useGateways();

  return useMutation({
    mutationFn: () => supportBundle.fetchSupportBundle(),
    onSuccess: (bundle) => {
      downloadSupportBundleJson(bundle);
    },
  });
}
