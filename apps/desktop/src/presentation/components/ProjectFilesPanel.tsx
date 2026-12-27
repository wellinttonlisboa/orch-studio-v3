import { ChevronRight, File, Folder } from "lucide-react";
import { useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useListProjectFiles } from "@/application/useCases/projectFiles/useListProjectFiles";
import { useReadProjectFile } from "@/application/useCases/projectFiles/useReadProjectFile";
import type { ProjectFileEntry } from "@/domain/projectFiles/projectFileEntry";
import { AttachFileButton } from "@/presentation/components/AttachFileButton";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { ScrollArea } from "@/presentation/components/ui/scroll-area";

type ProjectFilesPanelProps = {
  projectId: string;
  /** Folder of the project to stay in. */
  root?: string;
  titled?: boolean;
};

function parentRelativePath(path: string): string {
  if (!path?.includes("/")) {
    return "";
  }
  return path.slice(0, path.lastIndexOf("/"));
}

export function ProjectFilesPanel({ projectId, root = "", titled = true }: ProjectFilesPanelProps) {
  const { t } = useTranslation();
  const [cwd, setCwd] = useState(root);
  const [search, setSearch] = useState("");
  const [searchDebounced, setSearchDebounced] = useState("");
  const [selectedPath, setSelectedPath] = useState<string | null>(null);

  useEffect(() => {
    const handle = window.setTimeout(() => setSearchDebounced(search.trim()), 300);
    return () => window.clearTimeout(handle);
  }, [search]);

  const listing = useListProjectFiles(projectId, {
    rootRelative: cwd || undefined,
    search: searchDebounced || undefined,
  });

  const preview = useReadProjectFile(projectId, selectedPath);

  const breadcrumbParts = useMemo(() => {
    return cwd.slice(root.length).split("/").filter(Boolean);
  }, [cwd, root]);

  const openEntry = (entry: ProjectFileEntry) => {
    if (entry.isDirectory) {
      setSelectedPath(null);
      setCwd(entry.relativePath);
      return;
    }
    setSelectedPath(entry.relativePath);
  };

  const goUp = () => {
    setSelectedPath(null);
    setCwd(parentRelativePath(cwd));
  };

  return (
    <div className="@container space-y-4" data-testid="project-files-panel">
      {titled ? <h2 className="text-lg font-semibold">{t("files.title")}</h2> : null}
      <Input
        value={search}
        onChange={(event) => setSearch(event.target.value)}
        placeholder={t("files.searchPlaceholder")}
        aria-label={t("files.searchPlaceholder")}
        data-testid="project-files-search"
      />
      <nav aria-label={t("files.breadcrumb")} className="flex flex-wrap items-center gap-1 text-xs">
        <Button type="button" variant="ghost" size="xs" onClick={() => setCwd(root)}>
          {t("files.root")}
        </Button>
        {breadcrumbParts.map((part, index) => {
          const path = [root, ...breadcrumbParts.slice(0, index + 1)].filter(Boolean).join("/");
          return (
            <span key={path} className="flex items-center gap-1 text-text-secondary">
              <ChevronRight className="size-3" aria-hidden />
              <button
                type="button"
                className="hover:text-text-primary"
                onClick={() => {
                  setSelectedPath(null);
                  setCwd(path);
                }}
              >
                {part}
              </button>
            </span>
          );
        })}
      </nav>
      <div className="grid gap-4 @2xl:grid-cols-2">
        <CardList listing={listing} inside={cwd !== root} onOpen={openEntry} onGoUp={goUp} t={t} />
        <FilePreview preview={preview} t={t} />
      </div>
    </div>
  );
}

function CardList({
  listing,
  inside,
  onOpen,
  onGoUp,
  t,
}: {
  listing: ReturnType<typeof useListProjectFiles>;
  /** Whether there is a folder above to go back to. */
  inside: boolean;
  onOpen: (entry: ProjectFileEntry) => void;
  onGoUp: () => void;
  t: (key: string) => string;
}) {
  return (
    <ScrollArea className="h-80 rounded-md border border-border bg-card/80">
      <ul data-testid="project-files-tree" className="divide-y divide-border-hairline">
        {listing.isLoading ? (
          <li className="px-4 py-3 text-sm text-text-secondary">{t("state.loading")}</li>
        ) : null}
        {listing.isError ? (
          <li className="px-4 py-3 text-sm text-destructive">{t("state.error")}</li>
        ) : null}
        {inside ? (
          <li>
            <button
              type="button"
              className="flex w-full items-center gap-2 px-4 py-2 text-left text-sm hover:bg-muted/50"
              onClick={onGoUp}
            >
              <Folder className="size-4 text-text-muted" aria-hidden />
              <span>..</span>
            </button>
          </li>
        ) : null}
        {(listing.data ?? []).map((entry) => (
          <li key={entry.relativePath}>
            <button
              type="button"
              className="flex w-full items-center gap-2 px-4 py-2 text-left text-sm hover:bg-muted/50"
              onClick={() => onOpen(entry)}
            >
              {entry.isDirectory ? (
                <Folder className="size-4 text-amber-600" aria-hidden />
              ) : (
                <File className="size-4 text-text-muted" aria-hidden />
              )}
              <span className="min-w-0 flex-1 truncate font-mono text-xs">{entry.name}</span>
            </button>
          </li>
        ))}
        {!listing.isLoading && (listing.data?.length ?? 0) === 0 ? (
          <li className="px-4 py-6 text-center text-sm text-text-secondary">{t("files.empty")}</li>
        ) : null}
      </ul>
    </ScrollArea>
  );
}

function FilePreview({
  preview,
  t,
}: {
  preview: ReturnType<typeof useReadProjectFile>;
  t: (key: string, options?: Record<string, unknown>) => string;
}) {
  if (!preview.isFetching && !preview.data && !preview.isError) {
    return (
      <div className="flex h-80 items-center justify-center rounded-md border border-dashed text-sm text-text-secondary">
        {t("files.selectFile")}
      </div>
    );
  }

  return <FileViewerBody preview={preview} data={preview.data} t={t} />;
}

function FileViewerBody({
  preview,
  data,
  t,
}: {
  preview: ReturnType<typeof useReadProjectFile>;
  data: ReturnType<typeof useReadProjectFile>["data"];
  t: (key: string, options?: Record<string, unknown>) => string;
}) {
  const text = useRef<HTMLPreElement>(null);
  return (
    <div
      className="flex h-80 flex-col rounded-md border border-border bg-muted/20"
      data-testid="project-file-viewer"
    >
      <div className="flex flex-wrap items-center gap-2 border-b border-border-hairline px-3 py-2">
        <span className="min-w-0 flex-1 truncate font-mono text-xs">
          {data?.relativePath ?? "—"}
        </span>
        {data?.truncated ? <Badge variant="secondary">{t("files.truncated")}</Badge> : null}
        {data?.isBinary ? <Badge variant="outline">{t("files.binary")}</Badge> : null}
        {data && !data.isBinary ? <AttachFileButton path={data.relativePath} text={text} /> : null}
      </div>
      <ScrollArea className="min-h-0 flex-1 p-3">
        {preview.isLoading ? (
          <p className="text-sm">{t("state.loading")}</p>
        ) : preview.isError ? (
          <p className="text-sm text-destructive">{t("state.error")}</p>
        ) : data?.isBinary ? (
          <p className="text-sm text-text-secondary">{t("files.binaryHint")}</p>
        ) : (
          <pre ref={text} className="whitespace-pre-wrap font-mono text-xs">
            {data?.content ?? ""}
          </pre>
        )}
      </ScrollArea>
    </div>
  );
}
