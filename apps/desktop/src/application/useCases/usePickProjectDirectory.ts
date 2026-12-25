import { isElectronRuntime, useGateways } from "@/app/composition";

/** Exposes native folder picking when the desktop shell bridge is available. */
export function usePickProjectDirectory() {
  const { project } = useGateways();
  return {
    supportsPicker: isElectronRuntime(),
    pickDirectory: () => project.pickProjectDirectory(),
  };
}
