import { parseDiffFromFile } from "@pierre/diffs";
import { CodeView, MultiFileDiff } from "@pierre/diffs/react";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { bundledLanguages } from "shiki";
import type { CardGitDiff } from "@/domain/cardGit/cardGitDiff";
import { Button } from "@/presentation/components/ui/button";
import { Segmented } from "@/presentation/components/ui/segmented";
import { Textarea } from "@/presentation/components/ui/textarea";
import { resolveTheme, useUiStore } from "@/stores/uiStore";

type DiffStyle = "unified" | "split";

type CardGitDiffViewerProps = {
  diffs: CardGitDiff[];
  selectedPath: string | null;
  onSelectPath: (path: string) => void;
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

/** Unified or split diffs of a card worktree, with Pierre highlighting. */
export function CardGitDiffViewer({ diffs, selectedPath, onSelectPath }: CardGitDiffViewerProps) {
  const { t } = useTranslation();
  const themePreference = useUiStore((state) => state.themePreference);
  const [style, setStyle] = useState<DiffStyle>("unified");
  const [collapsed, setCollapsed] = useState(false);
  const [note, setNote] = useState("");
  const dark =
    resolveTheme(themePreference, window.matchMedia("(prefers-color-scheme: dark)").matches) ===
    "dark";
  const visible = selectedPath ? diffs.filter((diff) => diff.path === selectedPath) : diffs;
  const items = useMemo(
    () =>
      visible.map((diff) => ({
        id: diff.path,
        type: "diff" as const,
        collapsed,
        fileDiff: parseDiffFromFile(
          { name: diff.path, contents: diff.oldContents, lang: languageOf(diff.path) },
          { name: diff.path, contents: diff.newContents, lang: languageOf(diff.path) },
        ),
      })),
    [collapsed, visible],
  );

  return (
    <section className="flex min-h-0 min-w-0 flex-1 flex-col" data-testid="card-git-diff">
      <div className="flex flex-wrap items-center gap-2 border-b border-border-hairline px-3 py-2">
        <div className="flex min-w-0 flex-1 flex-wrap gap-1">
          {diffs.map((diff) => (
            <Button
              key={diff.path}
              type="button"
              size="xs"
              variant={selectedPath === diff.path ? "secondary" : "ghost"}
              onClick={() => onSelectPath(diff.path)}
            >
              {diff.path.split("/").at(-1) ?? diff.path}
            </Button>
          ))}
        </div>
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
      <div className="min-h-0 flex-1 overflow-auto" data-pierre-diffs="">
        {items.length > 1 ? (
          <CodeView
            items={items}
            className="h-full min-h-[24rem]"
            options={{
              diffStyle: style,
              theme: dark ? "pierre-dark" : "pierre-light",
              themeType: dark ? "dark" : "light",
            }}
          />
        ) : (
          visible.map((diff) => (
            <MultiFileDiff
              key={diff.path}
              oldFile={{
                name: diff.path,
                contents: diff.oldContents,
                lang: languageOf(diff.path),
              }}
              newFile={{
                name: diff.path,
                contents: diff.newContents,
                lang: languageOf(diff.path),
              }}
              options={{
                diffStyle: style,
                theme: dark ? "pierre-dark" : "pierre-light",
                themeType: dark ? "dark" : "light",
                collapsed,
              }}
            />
          ))
        )}
        {visible.length === 0 ? (
          <p className="px-4 py-8 text-center text-sm text-text-secondary">
            {t("cardGit.diff.empty")}
          </p>
        ) : null}
      </div>
      <div className="flex items-center gap-2 border-t border-border-hairline px-3 py-2">
        <Textarea
          value={note}
          onChange={(event) => setNote(event.target.value)}
          placeholder={t("cardGit.review.placeholder")}
          aria-label={t("cardGit.review.placeholder")}
          className="min-h-9 flex-1"
        />
        <Button type="button" size="sm" disabled={!note.trim()}>
          {t("cardGit.review.send")}
        </Button>
      </div>
    </section>
  );
}
