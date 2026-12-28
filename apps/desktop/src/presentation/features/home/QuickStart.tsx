import { ChevronDown, MessageSquare } from "lucide-react";
import { type FormEvent, useState } from "react";
import { useTranslation } from "react-i18next";
import { useProjects } from "@/application/useCases/useProjects";
import type { Project } from "@/domain/project/project";
import { iconOf } from "@/domain/project/projectIcon";
import { Button } from "@/presentation/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";
import { ProjectTile } from "@/presentation/components/ui/project-tile";
import { AgentPicker } from "@/presentation/features/sessions/AgentPicker";
import { ConversationPlace } from "@/presentation/features/sessions/ConversationPlace";
import { useConversationStart } from "@/presentation/features/sessions/useConversationStart";
import { useUiStore } from "@/stores/uiStore";

/** Begins a conversation from here, without going to its screen first. */
export function QuickStart({ project }: { project: Project }) {
  const { t } = useTranslation();
  const [text, setText] = useState("");
  const [picking, setPicking] = useState(false);
  const { agent, setAgent, ready, send, place } = useConversationStart(project.id, () => ({
    content: text.trim(),
    attachments: [],
  }));
  const sends = ready && text.trim() !== "" && agent.providerSlug !== "";
  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (sends) {
      send();
    }
  };
  return (
    <form className="space-y-3" onSubmit={submit} data-testid="home-quick-start">
      <div className="flex flex-wrap items-center gap-2 rounded-xl border border-border-subtle bg-surface-docked py-1.5 pr-1.5 pl-3.5 focus-within:border-ring [&_button]:text-xs">
        <input
          className="h-8 min-w-60 flex-1 bg-transparent text-[13px] outline-none placeholder:text-text-muted"
          value={text}
          onChange={(event) => setText(event.target.value)}
          placeholder={t("home.start.placeholder")}
          aria-label={t("home.start.placeholder")}
        />
        <ProjectChoice project={project} />
        <AgentPicker
          value={agent.providerSlug}
          onChange={(providerSlug) => setAgent({ ...agent, providerSlug })}
          open={picking}
          onOpenChange={setPicking}
        />
        <Button type="submit" size="sm" disabled={!sends}>
          <MessageSquare aria-hidden />
          {t("home.start.send")}
        </Button>
      </div>
      {/* Only who is about to begin has to choose where. */}
      {text.trim() ? <ConversationPlace place={place} /> : null}
    </form>
  );
}

function ProjectChoice({ project }: { project: Project }) {
  const { t } = useTranslation();
  const projects = useProjects().data ?? [];
  const setActiveProjectId = useUiStore((s) => s.setActiveProjectId);
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button
          type="button"
          size="sm"
          variant="outline"
          aria-label={t("projects.picker.label", { name: project.displayName })}
        >
          <ProjectTile icon={iconOf(project)} size="sm" />
          <span className="max-w-40 truncate">{project.displayName}</span>
          <ChevronDown aria-hidden />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        <DropdownMenuRadioGroup value={project.id} onValueChange={setActiveProjectId}>
          {projects.map((own) => (
            <DropdownMenuRadioItem key={own.id} value={own.id}>
              <ProjectTile icon={iconOf(own)} size="sm" />
              {own.displayName}
            </DropdownMenuRadioItem>
          ))}
        </DropdownMenuRadioGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
