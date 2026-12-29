import { useGateways } from "@/application/gateways";

/** Opens the file of a project in the editor of this computer, when the app runs on it. */
export function useOpenProjectConfig() {
  const { project } = useGateways();
  return {
    supported: project.kind === "electron",
    open: (path: string) => project.openProjectConfig(path),
  };
}
