import { ArrowDownUp, ChevronDown } from "lucide-react";
import { useTranslation } from "react-i18next";
import { PROJECT_ORDERS, type ProjectOrder } from "@/domain/project/projectOrder";
import { Button } from "@/presentation/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";

type ProjectOrderMenuProps = { order: ProjectOrder; onChange: (order: ProjectOrder) => void };

/** What comes first. */
export function ProjectOrderMenu({ order, onChange }: ProjectOrderMenuProps) {
  const { t } = useTranslation();
  const name = t(`projects.order.${order}`);
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button
          variant="docked"
          className="px-3 text-[13px]"
          aria-label={t("projects.order.label", { name })}
          data-testid="projects-order"
        >
          <ArrowDownUp className="text-text-secondary" aria-hidden />
          {name}
          <ChevronDown className="size-3.5 text-text-muted" aria-hidden />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="end">
        <DropdownMenuRadioGroup
          value={order}
          onValueChange={(next) => onChange(next as ProjectOrder)}
        >
          {PROJECT_ORDERS.map((own) => (
            <DropdownMenuRadioItem key={own} value={own}>
              {t(`projects.order.${own}`)}
            </DropdownMenuRadioItem>
          ))}
        </DropdownMenuRadioGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
