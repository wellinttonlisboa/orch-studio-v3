import { parseDiffFromFile, parsePatchFiles } from "@pierre/diffs";
import { FileDiff } from "@pierre/diffs/react";
import { useMemo } from "react";
import { bundledLanguages } from "shiki";
import type { FileChange } from "@/domain/agentRun/agentRun";
import { fileChangePatch, patchHunks } from "@/domain/chatIde/fileChangePatch";
import { resolveTheme, useUiStore } from "@/stores/uiStore";

function languageOf(path: string): string | undefined {
  const ext = path.includes(".") ? path.slice(path.lastIndexOf(".") + 1) : "";
  return ext in bundledLanguages ? ext : undefined;
}

function contentsOf(file: FileChange): { oldContents: string; newContents: string } {
  const oldLines: string[] = [];
  const newLines: string[] = [];
  for (const line of file.lines) {
    if (line.kind !== "added") {
      oldLines.push(line.text);
    }
    if (line.kind !== "removed") {
      newLines.push(line.text);
    }
  }
  return {
    oldContents: oldLines.length === 0 ? "" : `${oldLines.join("\n")}\n`,
    newContents: newLines.length === 0 ? "" : `${newLines.join("\n")}\n`,
  };
}

type ChatEditDiffProps = {
  file: FileChange;
};

/** Inline diff of an edit, with Pierre and Shiki. */
export function ChatEditDiff({ file }: ChatEditDiffProps) {
  const themePreference = useUiStore((state) => state.themePreference);
  const dark =
    resolveTheme(themePreference, window.matchMedia("(prefers-color-scheme: dark)").matches) ===
    "dark";
  const patch = useMemo(() => fileChangePatch(file), [file]);
  const fileDiff = useMemo(() => {
    const parsed = patch ? parsePatchFiles(patch)[0]?.files[0] : undefined;
    if (parsed) {
      return parsed;
    }
    const { oldContents, newContents } = contentsOf(file);
    return parseDiffFromFile(
      { name: file.path, contents: oldContents, lang: languageOf(file.path) },
      { name: file.path, contents: newContents, lang: languageOf(file.path) },
    );
  }, [file, patch]);
  return (
    <div
      className="bg-surface-elevated font-mono text-[10.5px] leading-[1.44]"
      data-pierre-diffs=""
    >
      {patchHunks(patch).map((hunk) => (
        <p
          key={hunk}
          className="bg-surface-docked px-2 py-0.5 font-mono text-[10.5px] text-text-secondary"
        >
          {hunk}
        </p>
      ))}
      <FileDiff
        fileDiff={fileDiff}
        options={{
          diffStyle: "unified",
          theme: dark ? "pierre-dark" : "pierre-light",
          themeType: dark ? "dark" : "light",
          disableFileHeader: true,
          collapsed: false,
          hunkSeparators: "simple",
          expandUnchanged: false,
        }}
      />
    </div>
  );
}
