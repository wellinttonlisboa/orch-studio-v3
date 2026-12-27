import type {
  ActionIcon,
  ActionOwner,
  ProjectAction,
  ProjectActionDraft,
} from "@/domain/projectAction/projectAction";
import type { ProjectActionDto, SaveProjectActionBody } from "@/infrastructure/generated/bindings";

export function mapProjectAction(dto: ProjectActionDto): ProjectAction {
  return {
    id: dto.id,
    owner: dto.owner as ActionOwner,
    name: dto.name,
    command: dto.command,
    icon: dto.icon as ActionIcon,
    shortcut: dto.shortcut ?? null,
    main: dto.main,
    onNewCopy: dto.on_new_copy,
    trusted: dto.trusted,
  };
}

export function toSaveActionBody(own: ProjectActionDraft): SaveProjectActionBody {
  return {
    owner: own.owner,
    name: own.name,
    command: own.command,
    icon: own.icon,
    shortcut: own.shortcut,
    main: own.main,
    on_new_copy: own.onNewCopy,
  };
}
