import { useTranslation } from "react-i18next";
import { useHasProject } from "@/application/useCases/useHasProject";
import { navItemsFor } from "@/domain/navigation/sidebarNavConfig";
import type { SidebarNavItemId } from "@/domain/navigation/sidebarNavItem";
import { Button } from "@/presentation/components/ui/button";
import { Checkbox } from "@/presentation/components/ui/checkbox";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Label } from "@/presentation/components/ui/label";
import { useUiStore } from "@/stores/uiStore";

type SidebarCustomizeDialogProps = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
};

export function SidebarCustomizeDialog({ open, onOpenChange }: SidebarCustomizeDialogProps) {
  const { t } = useTranslation();
  const hiddenIds = useUiStore((s) => s.hiddenSidebarNavItemIds);
  const hideSidebarNavItem = useUiStore((s) => s.hideSidebarNavItem);
  const showSidebarNavItem = useUiStore((s) => s.showSidebarNavItem);

  const hasProject = useHasProject();

  const toggleItem = (id: SidebarNavItemId, visible: boolean) => {
    if (visible) {
      showSidebarNavItem(id);
    } else {
      hideSidebarNavItem(id);
    }
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent data-testid="sidebar-customize-dialog">
        <DialogHeader>
          <DialogTitle>{t("shell.sidebar.customize.title")}</DialogTitle>
          <DialogDescription>{t("shell.sidebar.customize.description")}</DialogDescription>
        </DialogHeader>
        <ul className="max-h-72 space-y-2 overflow-y-auto">
          {navItemsFor(hasProject)
            .filter((item) => item.canHide)
            .map((item) => {
              const visible = !hiddenIds.includes(item.id);
              const inputId = `sidebar-nav-visibility-${item.id}`;
              return (
                <li key={item.id} className="flex items-center gap-2">
                  <Checkbox
                    id={inputId}
                    checked={visible}
                    onCheckedChange={(checked) => toggleItem(item.id, checked === true)}
                    data-testid={`sidebar-customize-${item.id}`}
                  />
                  <Label htmlFor={inputId}>{t(item.labelKey)}</Label>
                </li>
              );
            })}
        </ul>
        <Button
          variant="outline"
          data-testid="sidebar-customize-cancel"
          onClick={() => onOpenChange(false)}
        >
          {t("action.cancel")}
        </Button>
      </DialogContent>
    </Dialog>
  );
}
