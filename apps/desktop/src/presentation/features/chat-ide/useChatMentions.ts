import { FileCode, FileText, FolderLock } from "lucide-react";
import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useCardGitStatus } from "@/application/useCases/cardGit/useCardGitStatus";
import { useFindProjectFiles } from "@/application/useCases/projectFiles/useFindProjectFiles";
import { useSkillsInReach } from "@/application/useCases/skills/useSkillsInReach";
import { useAdditionalRoots } from "@/application/useCases/worktree/useAdditionalRoots";
import type { MentionQuery } from "@/domain/agentSession/mention";
import { splitPath } from "@/presentation/features/sessions/useAttachmentText";

export type ChatMention = {
  key: string;
  label: string;
  path: string;
  token: string;
  badge: string | null;
  icon: "file" | "text" | "mount";
};

/** Files, mounts, and slash commands for the Chat IDE composer. */
export function useChatMentions(
  projectId: string,
  cardId: string,
  query: MentionQuery | null,
): ChatMention[] {
  const { t } = useTranslation();
  const words = query?.words.toLowerCase() ?? "";
  const files = useFindProjectFiles(projectId, query?.sign === "@" ? query.words : null).data;
  const status = useCardGitStatus(projectId, cardId).data;
  const roots = useAdditionalRoots(projectId).data ?? [];
  const skills = useSkillsInReach(projectId, query?.sign === "/").data ?? [];
  return useMemo(() => {
    if (!query) {
      return [];
    }
    const has = (own: string) => own.toLowerCase().includes(words);
    if (query.sign === "/") {
      const commands: ChatMention[] = [
        {
          key: "review",
          label: "/review",
          path: t("chatIde.slash.review"),
          token: "/review",
          badge: null,
          icon: "text",
        },
        {
          key: "commit",
          label: "/commit",
          path: t("chatIde.slash.commit"),
          token: "/commit",
          badge: null,
          icon: "text",
        },
        {
          key: "test",
          label: "/test",
          path: t("chatIde.slash.test"),
          token: "/test",
          badge: null,
          icon: "text",
        },
      ];
      const skillRows = skills.map((skill) => ({
        key: skill.slug,
        label: `/${skill.slug}`,
        path: skill.description,
        token: `/${skill.slug}`,
        badge: null,
        icon: "text" as const,
      }));
      return [...commands, ...skillRows].filter((row) => has(row.label) || has(row.path));
    }
    const changed = new Map((status?.files ?? []).map((file) => [file.path, file]));
    const fileRows: ChatMention[] = (files ?? []).slice(0, 8).map((file) => {
      const { name, folder } = splitPath(file.relativePath);
      const git = changed.get(file.relativePath);
      const badge = git
        ? git.additions + git.deletions > 0
          ? t("chatIde.diffBadge", { add: git.additions, del: git.deletions })
          : t("chatIde.unstaged")
        : null;
      return {
        key: file.relativePath,
        label: name,
        path: folder || file.relativePath,
        token: `@${name}`,
        badge,
        icon: name.endsWith(".yaml") || name.endsWith(".md") ? "text" : "file",
      };
    });
    const mountRows: ChatMention[] = roots.map((root) => ({
      key: root.id,
      label: root.label,
      path: t("chatIde.mountPath"),
      token: `@${root.label}`,
      badge: root.readOnly ? t("chatIde.roMount") : null,
      icon: "mount",
    }));
    return [...fileRows, ...mountRows];
  }, [files, query, roots, skills, status, t, words]);
}

export const CHAT_MENTION_ICONS = { file: FileCode, text: FileText, mount: FolderLock };
