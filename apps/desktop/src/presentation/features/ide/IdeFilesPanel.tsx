import type { GitStatusEntry } from "@pierre/trees";
import { FileTree, useFileTree } from "@pierre/trees/react";
import { useNavigate } from "@tanstack/react-router";
import { Folder } from "lucide-react";
import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { useListProjectFiles } from "@/application/useCases/projectFiles/useListProjectFiles";
import type { CardGitFile } from "@/domain/cardGit/cardGitFile";
import type { CardGitStatus } from "@/domain/cardGit/cardGitStatus";
import type { ProjectFileEntry } from "@/domain/projectFiles/projectFileEntry";
import { ShellEmptyState } from "@/presentation/components/common/ShellEmptyState";
import { useIdeStore } from "@/stores/ideStore";

type IdeFilesPanelProps = {
  projectId: string;
  status: CardGitStatus;
};

function worktreeRelative(path: string, worktreeRoot: string): string {
  if (path === worktreeRoot) {
    return "";
  }
  if (path.startsWith(`${worktreeRoot}/`)) {
    return path.slice(worktreeRoot.length + 1);
  }
  return path;
}

function treePath(entry: ProjectFileEntry, worktreeRoot: string): string {
  const relative = worktreeRelative(entry.relativePath, worktreeRoot);
  return entry.isDirectory ? `${relative}/` : relative;
}

function gitStatusOf(files: CardGitFile[]): GitStatusEntry[] {
  return files.map((file) => ({
    path: file.path,
    status: file.area === "untracked" ? "untracked" : "modified",
  }));
}

function ancestorsOf(path: string): string[] {
  const parts = path.split("/").filter(Boolean);
  return parts.slice(0, -1).map((_, index) => `${parts.slice(0, index + 1).join("/")}/`);
}

/** Worktree file tree with git decorations, virtualized by @pierre/trees. */
export function IdeFilesPanel({ projectId, status }: IdeFilesPanelProps) {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const { projectFiles } = useGateways();
  const revealPath = useIdeStore((s) => s.revealPath);
  const listed = useListProjectFiles(projectId, { rootRelative: status.path });
  const [host, setHost] = useState<HTMLDivElement | null>(null);
  const [treeHeight, setTreeHeight] = useState(0);
  const gitStatus = useMemo(() => gitStatusOf(status.files), [status.files]);
  const { model } = useFileTree({
    paths: [],
    flattenEmptyDirectories: false,
    initialExpansion: "closed",
    gitStatus,
    labels: {
      searchPlaceholder: t("ide.files.search"),
      searchAriaLabel: t("ide.files.search"),
      contextMenuTrigger: t("ide.files.menu"),
      renameItem: (name) => t("ide.files.rename", { name }),
      folderLoading: t("ide.files.loading"),
      folderLoadError: t("ide.files.loadError"),
      containsGitStatusTitle: t("ide.files.git.contains"),
      gitStatusTitles: {
        added: t("ide.files.git.added"),
        modified: t("ide.files.git.modified"),
        deleted: t("ide.files.git.deleted"),
        ignored: t("ide.files.git.ignored"),
        renamed: t("ide.files.git.renamed"),
        untracked: t("ide.files.git.untracked"),
      },
    },
    onSelectionChange: (paths) => {
      const path = paths[0];
      if (!path || path.endsWith("/")) {
        return;
      }
      void navigate({
        to: "/file",
        search: { card: status.cardId, path: `${status.path}/${path}` },
      });
    },
  });

  useEffect(() => {
    model.setGitStatus(gitStatus);
  }, [gitStatus, model]);

  useEffect(() => {
    if (!host) {
      return;
    }
    const sync = () => setTreeHeight(host.clientHeight);
    sync();
    const watch = new ResizeObserver(sync);
    watch.observe(host);
    return () => watch.disconnect();
  }, [host]);

  useEffect(() => {
    const entries = listed.data ?? [];
    const paths = entries.map((entry) => treePath(entry, status.path)).filter(Boolean);
    const unloadedDirectories = paths.filter((path) => path.endsWith("/"));
    model.resetPaths(paths, { unloadedDirectories });
  }, [listed.data, model, status.path]);

  useEffect(() => {
    const connection = model.loadOnExpand(async (directory) => {
      const folder = directory.replace(/\/$/, "");
      const rootRelative = folder ? `${status.path}/${folder}` : status.path;
      const entries = await projectFiles.listProjectFiles(projectId, { rootRelative });
      const paths = entries.map((entry) => treePath(entry, status.path)).filter(Boolean);
      return {
        paths,
        unloadedDirectories: paths.filter((path) => path.endsWith("/")),
      };
    });
    return () => connection.dispose();
  }, [model, projectFiles, projectId, status.path]);

  useEffect(() => {
    if (!revealPath) {
      return;
    }
    const relative = worktreeRelative(revealPath, status.path);
    model.setExpandedPaths([...model.getExpandedPaths(), ...ancestorsOf(relative)]);
    const stop = model.subscribe(() => {
      if (model.getItem(relative)) {
        stop();
        model.scrollToPath(relative, { focus: false });
      }
    });
    if (model.getItem(relative)) {
      stop();
      model.scrollToPath(relative, { focus: false });
    }
    return stop;
  }, [model, revealPath, status.path]);

  if (listed.isLoading) {
    return <p className="text-[11px] text-text-muted">{t("state.loading")}</p>;
  }
  if ((listed.data ?? []).length === 0) {
    return (
      <ShellEmptyState
        testId="ide-files-empty"
        icon={Folder}
        title={t("ide.files.emptyTitle")}
        description={t("ide.files.emptyTree")}
      />
    );
  }

  return (
    <div ref={setHost} className="flex min-h-0 flex-1 flex-col" data-testid="ide-file-tree">
      <FileTree
        model={model}
        className="min-h-0 flex-1"
        style={treeHeight > 0 ? { height: treeHeight } : undefined}
      />
    </div>
  );
}
