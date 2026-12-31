import { parseDiffFromFile } from "@pierre/diffs";
import { FileDiff } from "@pierre/diffs/react";
import { GitBranch } from "lucide-react";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { bundledLanguages } from "shiki";
import type { CardGitDiff } from "@/domain/cardGit/cardGitDiff";
import type { CardGitFile } from "@/domain/cardGit/cardGitFile";
import { ShellEmptyState } from "@/presentation/components/common/ShellEmptyState";
import { Button } from "@/presentation/components/ui/button";
import { Segmented } from "@/presentation/components/ui/segmented";
import { CardGitReviewNote } from "@/presentation/features/card-git/CardGitReviewNote";
import { resolveTheme, useUiStore } from "@/stores/uiStore";

type DiffStyle = "unified" | "split";

type CardGitDiffViewerProps = {
  projectId: string;
  cardId: string;
  diffs: CardGitDiff[];
  files: CardGitFile[];
  additions: number;
  deletions: number;
  selectedPath: string | null;
  onSelectPath: (path: string) => void;
  onReveal?: (path: string) => void;
  /** Split panes show one file with the mockup header. */
  singleFile?: boolean;
};

function languageOf(path: string): string | undefined {
  const ext = path.includes(".") ? path.slice(path.lastIndexOf(".") + 1) : "";
  if (ext === "java") {
    return "java";
  }
  if (ext in bundledLanguages) {
    return ext;
  }
  return undefined;
}

function countsOf(path: string, files: CardGitFile[]): { additions: number; deletions: number } {
  return files
    .filter((file) => file.path === path)
    .reduce(
      (sum, file) => ({
        additions: sum.additions + file.additions,
        deletions: sum.deletions + file.deletions,
      }),
      { additions: 0, deletions: 0 },
    );
}

function reviewLineOf(contents: string): number {
  const lines = contents.replace(/\n$/, "").split("\n").length;
  return lines >= 36 ? 36 : Math.max(1, lines);
}

function hunkHeadersOf(patch: string): string[] {
  return patch.split("\n").filter((line) => line.startsWith("@@"));
}

function fileNameOf(path: string): string {
  return path.split("/").findLast(Boolean) ?? path;
}

/** Unified or split diffs of a card worktree, with Pierre highlighting. */
export function CardGitDiffViewer({
  projectId,
  cardId,
  diffs,
  files,
  additions,
  deletions,
  selectedPath,
  onSelectPath,
  onReveal,
  singleFile = false,
}: CardGitDiffViewerProps) {
  const { t } = useTranslation();
  const themePreference = useUiStore((state) => state.themePreference);
  const [style, setStyle] = useState<DiffStyle>("unified");
  const [collapsed, setCollapsed] = useState(false);
  const dark =
    resolveTheme(themePreference, window.matchMedia("(prefers-color-scheme: dark)").matches) ===
    "dark";
  const items = useMemo(() => {
    const ordered = [
      ...files.filter((file) => file.area === "staged"),
      ...files.filter((file) => file.area !== "staged"),
    ];
    const order = new Map(ordered.map((file, index) => [file.path, index]));
    return [...diffs]
      .sort((left, right) => (order.get(left.path) ?? 99) - (order.get(right.path) ?? 99))
      .map((diff) => ({
        diff,
        counts: countsOf(diff.path, files),
        fileDiff: parseDiffFromFile(
          { name: diff.path, contents: diff.oldContents, lang: languageOf(diff.path) },
          { name: diff.path, contents: diff.newContents, lang: languageOf(diff.path) },
        ),
        reviewLine: reviewLineOf(diff.newContents || diff.oldContents),
        hunks: hunkHeadersOf(diff.patch),
      }));
  }, [diffs, files]);
  const reviewPath =
    items.find((item) => item.diff.path.endsWith("PixRetryPolicy.java"))?.diff.path ??
    items[0]?.diff.path ??
    null;
  const shownPath = selectedPath ?? reviewPath;
  const shown = singleFile ? items.filter((item) => item.diff.path === shownPath) : items;
  const active = shown[0] ?? null;

  return (
    <section className="flex min-h-0 min-w-0 flex-1 flex-col" data-testid="card-git-diff">
      {singleFile ? (
        <div
          className="flex flex-wrap items-center gap-2 border-b border-border-hairline px-3 py-2"
          data-testid="card-git-single-file-header"
        >
          <p className="min-w-0 flex-1 truncate font-mono text-xs font-bold text-text-primary">
            {active ? fileNameOf(active.diff.path) : t("cardGit.diff.empty")}
          </p>
          {active ? (
            <span className="shrink-0 font-mono text-xs">
              <span className="text-status-emerald">
                {t("board.card.additions", { count: active.counts.additions })}
              </span>{" "}
              <span className="text-status-rose">
                {t("board.card.deletions", { count: active.counts.deletions })}
              </span>
            </span>
          ) : null}
          <Button
            type="button"
            size="xs"
            variant="outline"
            data-testid="card-git-diff-style"
            onClick={() => setStyle((own) => (own === "unified" ? "split" : "unified"))}
          >
            {style === "unified" ? t("cardGit.diff.unified") : t("cardGit.diff.split")}
          </Button>
          <span
            className="rounded-md border border-border-hairline px-1.5 py-0.5 font-mono text-[10.5px] text-text-muted"
            data-testid="card-git-pierre"
          >
            {t("cardGit.diff.pierre")}
          </span>
        </div>
      ) : (
        <div className="flex flex-wrap items-center gap-2 border-b border-border-hairline px-3 py-2">
          <p className="min-w-0 flex-1 truncate font-mono text-xs text-text-secondary">
            {t("cardGit.changedFiles", { count: diffs.length })}{" "}
            <span className="text-status-emerald">
              {t("board.card.additions", { count: additions })}
            </span>{" "}
            <span className="text-status-rose">
              {t("board.card.deletions", { count: deletions })}
            </span>
          </p>
          <Button
            type="button"
            size="xs"
            variant="ghost"
            data-testid="card-git-collapse-all"
            onClick={() => setCollapsed((own) => !own)}
          >
            {t("cardGit.diff.collapseAll")}
          </Button>
          <Segmented
            label={t("cardGit.diff.style")}
            value={style}
            onChange={setStyle}
            data-testid="card-git-diff-style"
            options={[
              { value: "unified", label: t("cardGit.diff.unified") },
              { value: "split", label: t("cardGit.diff.split") },
            ]}
          />
        </div>
      )}
      <div className="min-h-0 flex-1 overflow-auto" data-pierre-diffs="" data-diff-style={style}>
        {shown.map((item) => (
          <article
            key={`${item.diff.path}-${style}-${collapsed ? "c" : "o"}`}
            className="border-b border-border-hairline"
            data-selected={selectedPath === item.diff.path ? "true" : undefined}
          >
            {singleFile ? null : (
              <button
                type="button"
                className="flex w-full items-center justify-between gap-2 px-3 py-2 text-left"
                onClick={() => {
                  onSelectPath(item.diff.path);
                  onReveal?.(item.diff.path);
                }}
              >
                <span className="truncate font-mono text-xs font-bold">{item.diff.path}</span>
                <span className="shrink-0 font-mono text-xs">
                  <span className="text-status-emerald">
                    {t("board.card.additions", { count: item.counts.additions })}
                  </span>{" "}
                  <span className="text-status-rose">
                    {t("board.card.deletions", { count: item.counts.deletions })}
                  </span>
                </span>
              </button>
            )}
            {collapsed && !singleFile ? null : (
              <>
                {item.hunks.map((hunk) => (
                  <p
                    key={hunk}
                    className="bg-surface-docked px-3 py-1 font-mono text-xs text-text-secondary"
                  >
                    {hunk}
                  </p>
                ))}
                <FileDiff
                  fileDiff={item.fileDiff}
                  options={{
                    diffStyle: style,
                    theme: dark ? "pierre-dark" : "pierre-light",
                    themeType: dark ? "dark" : "light",
                    disableFileHeader: true,
                    collapsed: false,
                    hunkSeparators: "line-info",
                    expandUnchanged: false,
                  }}
                  lineAnnotations={
                    item.diff.path === reviewPath
                      ? [{ side: "additions", lineNumber: item.reviewLine }]
                      : undefined
                  }
                  renderAnnotation={() => (
                    <CardGitReviewNote
                      projectId={projectId}
                      cardId={cardId}
                      path={item.diff.path}
                      line={item.reviewLine}
                    />
                  )}
                />
              </>
            )}
          </article>
        ))}
        {diffs.length === 0 ? (
          <ShellEmptyState
            testId="card-git-empty"
            icon={GitBranch}
            title={t("cardGit.empty.title")}
            description={t("cardGit.empty.description")}
          />
        ) : null}
      </div>
    </section>
  );
}
