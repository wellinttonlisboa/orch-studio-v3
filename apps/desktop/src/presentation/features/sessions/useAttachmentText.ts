import {
  File,
  Folder,
  Image,
  ListTodo,
  type LucideIcon,
  SquareTerminal,
  Ticket,
  Zap,
} from "lucide-react";
import { useTranslation } from "react-i18next";
import {
  countLines,
  type MessageAttachment,
  type NewAttachment,
} from "@/domain/agentSession/attachment";

type AttachmentText = { icon: LucideIcon; label: string; detail?: string; title?: string };

/** The last name of a path, and the folder where it is. */
export function splitPath(path: string): { name: string; folder: string } {
  const at = path.lastIndexOf("/");
  return { name: path.slice(at + 1), folder: at < 0 ? "" : path.slice(0, at) };
}

/** How an attachment is called on the screen. */
export function useAttachmentText(): (own: MessageAttachment | NewAttachment) => AttachmentText {
  const { t } = useTranslation();
  return (own) => {
    switch (own.type) {
      case "image":
        return { icon: Image, label: own.name };
      case "text": {
        const lines = "text" in own ? countLines(own.text) : own.lines;
        const detail = t("sessions.attach.lines", { count: lines });
        return own.terminal
          ? { icon: SquareTerminal, label: t("terminal.name"), detail }
          : { icon: File, label: own.name, detail, title: own.name };
      }
      case "file": {
        const { name, folder } = splitPath(own.path);
        const [first, last] = own.lines ?? [0, 0];
        const lines = first === last ? "sessions.attach.line" : "sessions.attach.range";
        const detail = own.lines ? t(lines, { first, last }) : folder;
        return { icon: File, label: name, detail, title: own.path };
      }
      case "folder": {
        const { name, folder } = splitPath(own.path);
        return { icon: Folder, label: name, detail: folder, title: own.path };
      }
      case "card":
        return { icon: ListTodo, label: own.title, title: own.title };
      case "issue":
        return { icon: Ticket, label: `#${own.number}`, detail: own.title, title: own.title };
      case "skill":
        return { icon: Zap, label: `/${own.slug}` };
    }
  };
}
