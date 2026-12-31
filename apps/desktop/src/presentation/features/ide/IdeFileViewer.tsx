import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { bundledLanguages, codeToTokens, type ThemedToken } from "shiki";
import { useReadProjectFile } from "@/application/useCases/projectFiles/useReadProjectFile";
import { resolveTheme, useUiStore } from "@/stores/uiStore";

type IdeFileViewerProps = {
  projectId: string;
  path: string;
};

type HighlightedToken = {
  key: string;
  content: string;
  color?: string;
};

type HighlightedLine = {
  key: string;
  tokens: HighlightedToken[];
};

function languageOf(path: string): keyof typeof bundledLanguages | "text" {
  const ext = path.includes(".") ? path.slice(path.lastIndexOf(".") + 1) : "";
  if (ext in bundledLanguages) {
    return ext as keyof typeof bundledLanguages;
  }
  return "text";
}

function keyedLines(tokens: ThemedToken[][]): HighlightedLine[] {
  let offset = 0;
  return tokens.map((line) => {
    const start = offset;
    const highlighted = line.map((token) => {
      const key = String(token.offset ?? offset);
      offset += token.content.length;
      return { key, content: token.content, color: token.color };
    });
    offset += 1;
    return { key: String(start), tokens: highlighted };
  });
}

/** Read-only file tab highlighted with Shiki. */
export function IdeFileViewer({ projectId, path }: IdeFileViewerProps) {
  const { t } = useTranslation();
  const preview = useReadProjectFile(projectId, path);
  const themePreference = useUiStore((s) => s.themePreference);
  const [lines, setLines] = useState<HighlightedLine[]>([]);
  const dark =
    resolveTheme(themePreference, window.matchMedia("(prefers-color-scheme: dark)").matches) ===
    "dark";

  useEffect(() => {
    const content = preview.data?.content;
    if (!content || preview.data?.isBinary) {
      setLines([]);
      return;
    }
    let cancelled = false;
    void codeToTokens(content, {
      lang: languageOf(path),
      theme: dark ? "github-dark" : "github-light",
    }).then((own) => {
      if (!cancelled) {
        setLines(keyedLines(own.tokens));
      }
    });
    return () => {
      cancelled = true;
    };
  }, [dark, path, preview.data?.content, preview.data?.isBinary]);

  if (preview.isLoading) {
    return <p className="p-3 text-sm">{t("state.loading")}</p>;
  }
  if (preview.data?.isBinary) {
    return <p className="p-3 text-sm text-text-muted">{t("ide.files.binary")}</p>;
  }

  return (
    <div className="flex h-full min-h-0 flex-col" data-testid="ide-file-viewer" data-workbench="">
      <div className="flex h-8 items-center border-b border-border-hairline px-3 font-mono text-[11.5px]">
        {path}
      </div>
      <pre className="min-h-0 flex-1 overflow-auto p-3 font-mono text-[12px]">
        {lines.map((line) => (
          <div key={line.key}>
            {line.tokens.map((token) => (
              <span key={token.key} style={{ color: token.color }}>
                {token.content}
              </span>
            ))}
          </div>
        ))}
      </pre>
    </div>
  );
}
