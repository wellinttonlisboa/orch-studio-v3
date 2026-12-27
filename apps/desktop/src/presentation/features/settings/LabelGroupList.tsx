import { Trash2 } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { LabelGroup } from "@/domain/board/labelGroup";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";

type LabelGroupListProps = {
  groups: LabelGroup[];
  /** Without it, the groups are only shown. */
  onDelete?: (id: string) => void;
  disabled?: boolean;
};

export function LabelGroupList({ groups, onDelete, disabled }: LabelGroupListProps) {
  const { t } = useTranslation();
  return groups.map((group) => (
    <div
      key={group.id}
      className="flex flex-wrap items-center gap-2 px-4 py-2.5"
      data-testid={`settings-label-group-${group.id}`}
    >
      <span className="min-w-32 text-sm font-medium">{group.name}</span>
      <ul className="flex flex-1 flex-wrap gap-1.5">
        {group.labels.map((label) => (
          <li key={label.id}>
            <Badge variant="outline">
              <span
                className="size-2 rounded-full"
                style={{ backgroundColor: label.swatch }}
                aria-hidden
              />
              {label.name}
            </Badge>
          </li>
        ))}
      </ul>
      {onDelete ? (
        <Button
          type="button"
          size="icon-sm"
          variant="ghost"
          aria-label={t("settings.labels.deleteOf", { name: group.name })}
          disabled={disabled}
          onClick={() => onDelete(group.id)}
        >
          <Trash2 aria-hidden />
        </Button>
      ) : null}
    </div>
  ));
}
