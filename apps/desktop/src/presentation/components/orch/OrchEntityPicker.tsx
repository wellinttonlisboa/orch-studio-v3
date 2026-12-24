import { useTranslation } from "react-i18next";
import type { Project } from "@/domain/project/project";
import { Label } from "@/presentation/components/ui/label";
import {
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@/presentation/components/ui/select";
import { cn } from "@/presentation/lib/cn";

const NONE_VALUE = "__none__";

type OrchEntityPickerProps = {
  projects: Project[];
  projectId: string | null;
  onProjectIdChange: (projectId: string | null) => void;
  cardId: string | null;
  onCardIdChange: (cardId: string | null) => void;
  cardOptions?: { id: string; label: string }[];
  className?: string;
};

export function OrchEntityPicker({
  projects,
  projectId,
  onProjectIdChange,
  cardId,
  onCardIdChange,
  cardOptions = [],
  className,
}: OrchEntityPickerProps) {
  const { t } = useTranslation();

  return (
    <div className={cn("flex flex-wrap gap-3", className)}>
      <div className="min-w-[10rem] flex-1 space-y-1.5">
        <Label className="text-xs font-medium text-muted-foreground">
          {t("terminal.workspace.entityProject")}
        </Label>
        <Select
          value={projectId ?? NONE_VALUE}
          onValueChange={(next) => {
            onProjectIdChange(next === NONE_VALUE ? null : next);
            onCardIdChange(null);
          }}
        >
          <SelectTrigger className="h-8" data-testid="orch-entity-project">
            <SelectValue placeholder={t("terminal.workspace.entityNone")} />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={NONE_VALUE}>{t("terminal.workspace.entityNone")}</SelectItem>
            {projects.map((project) => (
              <SelectItem key={project.id} value={project.id}>
                {project.displayName}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>
      <div className="min-w-[10rem] flex-1 space-y-1.5">
        <Label className="text-xs font-medium text-muted-foreground">
          {t("terminal.workspace.entityCard")}
        </Label>
        <Select
          value={cardId ?? NONE_VALUE}
          onValueChange={(next) => onCardIdChange(next === NONE_VALUE ? null : next)}
          disabled={!projectId || cardOptions.length === 0}
        >
          <SelectTrigger className="h-8" data-testid="orch-entity-card">
            <SelectValue placeholder={t("terminal.workspace.entityCardPlaceholder")} />
          </SelectTrigger>
          <SelectContent>
            <SelectItem value={NONE_VALUE}>{t("terminal.workspace.entityNone")}</SelectItem>
            {cardOptions.map((card) => (
              <SelectItem key={card.id} value={card.id}>
                {card.label}
              </SelectItem>
            ))}
          </SelectContent>
        </Select>
      </div>
    </div>
  );
}
