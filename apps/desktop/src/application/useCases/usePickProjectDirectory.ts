import { useGateways } from "@/app/composition";

/** Exposes native folder picking when the active transport supports it. */
export function usePickProjectDirectory() {
  const { project } = useGateways();
  return {
    supportsPicker: project.kind === "tauri_ipc",
    pickDirectory: () => project.pickProjectDirectory(),
  };
}
