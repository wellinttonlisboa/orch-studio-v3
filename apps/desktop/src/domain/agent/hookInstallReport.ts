export type HookInstallReport = {
  projectId: string;
  entries: {
    kind: string;
    installed: boolean;
    errors: string[];
    files: { relativePath: string; action: string }[];
  }[];
};
