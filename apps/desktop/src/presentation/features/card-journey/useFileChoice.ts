import { useState } from "react";
import type { OutgoingFile } from "@/domain/mergeRequest/cardChanges";

export type FileChoice = {
  /** Paths of the picked ones that still have changes. */
  picked: string[];
  pick: (paths: string[], on: boolean) => void;
};

/** Which files go in a commit. Until the person decides, all but what may have a credential. */
export function useFileChoice(files: OutgoingFile[]): FileChoice {
  const [decided, setDecided] = useState<Record<string, boolean>>({});
  const isPicked = (own: OutgoingFile) => decided[own.path] ?? !own.mayHaveSecret;
  return {
    picked: files.filter(isPicked).map((own) => own.path),
    pick: (paths, on) =>
      setDecided((before) => ({ ...before, ...Object.fromEntries(paths.map((own) => [own, on])) })),
  };
}
