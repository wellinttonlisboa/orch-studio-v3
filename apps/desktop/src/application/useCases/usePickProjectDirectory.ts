import { useGateways } from "@/application/gateways";

/** Exposes native folder picking when the desktop shell bridge is available. */
export function usePickProjectDirectory() {
  const { project } = useGateways();
  return {
    supportsPicker: project.kind === "electron",
    pickDirectory: () => project.pickProjectDirectory(),
  };
}
