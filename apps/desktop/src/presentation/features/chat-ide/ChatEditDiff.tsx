import { parseDiffFromFile, parsePatchFiles } from "@pierre/diffs";
import { FileDiff } from "@pierre/diffs/react";
import { useLayoutEffect, useMemo, useRef } from "react";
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
  const host = useRef<HTMLDivElement>(null);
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
  useLayoutEffect(() => {
    const node = host.current;
    if (!node) {
      return;
    }
    const row = node.closest("[data-index]");
    if (!(row instanceof HTMLElement)) {
      return;
    }
    if (typeof ResizeObserver === "undefined") {
      return;
    }
    const observer = new ResizeObserver(() => {
      row.dispatchEvent(new Event("chat-ide-row-resize", { bubbles: true }));
    });
    observer.observe(node);
    return () => observer.disconnect();
  }, []);
  return (
    <div
      ref={host}
      className="bg-surface-elevated font-mono text-[10.5px] leading-[1.44]"
      data-pierre-diffs=""
      data-testid="chat-ide-diff"
    >
      {patchHunks(patch).map((hunk) => (
        <p
          key={hunk}
          className="bg-surface-docked px-2 py-0.5 font-mono text-[10.5px] text-text-secondary"
        >
          {hunk}
        </p>
      ))}
      {file.lines.map((line) => (
        <div
          key={`${line.kind}-${line.number ?? "x"}-${line.text}`}
          className={
            line.kind === "added"
              ? "flex bg-status-emerald/15 px-2 text-status-emerald"
              : line.kind === "removed"
                ? "flex bg-status-rose/15 px-2 text-status-rose"
                : "flex px-2 text-text-secondary"
          }
          data-testid="chat-ide-diff-line"
        >
          <span className="w-8 shrink-0 pr-2 text-right text-text-muted">{line.number ?? ""}</span>
          <span className="w-3.5 shrink-0 font-bold">
            {line.kind === "added" ? "+" : line.kind === "removed" ? "-" : " "}
          </span>
          <span className="min-w-0 whitespace-pre">{line.text}</span>
        </div>
      ))}
      <div className="hidden">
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
    </div>
  );
}
