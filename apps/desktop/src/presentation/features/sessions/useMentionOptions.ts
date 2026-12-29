import { File, Folder, ListTodo, type LucideIcon, Ticket, Zap } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useBoard } from "@/application/useCases/board/useBoard";
import { useFindIssues } from "@/application/useCases/issue/useFindIssues";
import { useFindProjectFiles } from "@/application/useCases/projectFiles/useFindProjectFiles";
import { useSkillsInReach } from "@/application/useCases/skills/useSkillsInReach";
import type { Mentioned } from "@/domain/agentSession/attachment";
import type { MentionQuery } from "@/domain/agentSession/mention";
import { splitPath } from "@/presentation/features/sessions/useAttachmentText";
import { useSettledValue } from "@/presentation/hooks/useSettledValue";

const MOST_FILES = 6;
const MOST_OTHERS = 3;
const MOST_SKILLS = 8;

export type MentionOption = {
  key: string;
  icon: LucideIcon;
  label: string;
  detail: string;
  /** What stays in the text. */
  token: string;
  attachment: Mentioned;
};

export type MentionGroup = { title: string; options: MentionOption[] };

/** What a person may mean with the words after an `@` or a `/`. */
export function useMentionOptions(
  projectId: string,
  query: MentionQuery | null,
  sessionId?: string,
): MentionGroup[] {
  const { t } = useTranslation();
  const things = query?.sign === "@" ? query.words : null;
  const settled = useSettledValue(things, 150);
  const asked = things === null ? null : settled;
  const files = useFindProjectFiles(projectId, asked, sessionId).data;
  const board = useBoard(things === null ? null : projectId).data;
  const issues = useFindIssues(projectId, asked).data;
  const skills = useSkillsInReach(projectId, query?.sign === "/").data;
  if (!query) {
    return [];
  }
  const words = query.words.toLowerCase();
  const has = (own: string) => own.toLowerCase().includes(words);
  const groups: MentionGroup[] =
    query.sign === "/"
      ? [
          {
            title: t("sessions.attach.skills"),
            options: (skills ?? [])
              .filter((own) => has(own.slug) || has(own.name))
              .slice(0, MOST_SKILLS)
              .map((own) => ({
                key: own.slug,
                icon: Zap,
                label: `/${own.slug}`,
                detail: own.description,
                token: `/${own.slug}`,
                attachment: { type: "skill", slug: own.slug },
              })),
          },
        ]
      : [
          {
            title: t("sessions.attach.files"),
            options: (files ?? []).slice(0, MOST_FILES).map((own) => {
              const path = own.relativePath;
              const { name, folder } = splitPath(path);
              return {
                key: path,
                icon: own.isDirectory ? Folder : File,
                label: name,
                detail: folder,
                token: `@${name}`,
                attachment: own.isDirectory
                  ? { type: "folder", path }
                  : { type: "file", path, lines: null },
              };
            }),
          },
          {
            title: t("sessions.attach.cards"),
            options: (board?.cards ?? [])
              .filter((own) => has(own.title))
              .slice(0, MOST_OTHERS)
              .map(({ id, title, stage }) => ({
                key: `card-${id}`,
                icon: ListTodo,
                label: title,
                detail: t(`cardStage.${stage}`),
                token: `@${title}`,
                attachment: { type: "card", id, title },
              })),
          },
          {
            title: t("sessions.attach.issues"),
            options: (issues?.issues ?? []).slice(0, MOST_OTHERS).map(({ number, title }) => ({
              key: `issue-${number}`,
              icon: Ticket,
              label: `#${number}`,
              detail: title,
              token: `#${number}`,
              attachment: { type: "issue", number, title },
            })),
          },
        ];
  return groups.filter((group) => group.options.length > 0);
}
