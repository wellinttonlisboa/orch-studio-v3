import type { MessageAttachment, NewAttachment } from "@/domain/agentSession/attachment";
import type { MessageAttachmentDto, NewAttachmentBody } from "@/infrastructure/generated/bindings";

export function mapAttachment(dto: MessageAttachmentDto): MessageAttachment {
  switch (dto.type) {
    case "project_file":
      return { type: "file", path: dto.path, lines: dto.lines ?? null };
    case "project_folder":
      return { type: "folder", path: dto.path };
    case "issue":
      return { type: "issue", number: dto.number ?? 0, title: dto.title };
    default:
      return dto;
  }
}

export function toAttachmentBody(own: NewAttachment): NewAttachmentBody {
  switch (own.type) {
    case "file":
      return { type: "project_file", path: own.path, lines: own.lines };
    case "folder":
      return { type: "project_folder", path: own.path };
    case "image":
      return { type: "image", name: own.name, data: own.data.slice(own.data.indexOf(",") + 1) };
    default:
      return own;
  }
}
