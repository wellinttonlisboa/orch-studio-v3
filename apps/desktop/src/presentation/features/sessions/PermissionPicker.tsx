import { ChevronDown, Shield } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { PermissionMode } from "@/domain/permissions/interactiveApproval";
import { Button } from "@/presentation/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";

/** From the least to the most that the agent may do by itself. */
const PERMISSIONS: PermissionMode[] = ["read_only", "approval_required", "workspace_write"];

type PermissionPickerProps = {
  value: PermissionMode;
  onChange: (permission: PermissionMode) => void;
};

/** What the agent may do without asking. */
export function PermissionPicker({ value, onChange }: PermissionPickerProps) {
  const { t } = useTranslation();
  const name = t(`sessions.permission.${value}`);
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button
          type="button"
          size="sm"
          variant="outline"
          aria-label={t("sessions.pickPermission", { name })}
        >
          <Shield aria-hidden />
          {name}
          <ChevronDown aria-hidden />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="start" className="w-[360px]">
        <DropdownMenuRadioGroup
          value={value}
          onValueChange={(next) => onChange(next as PermissionMode)}
        >
          {PERMISSIONS.map((permission) => (
            <DropdownMenuRadioItem key={permission} value={permission} className="items-start">
              <span>
                <span className="block font-medium">{t(`sessions.permission.${permission}`)}</span>
                <span className="block text-[13px] text-text-secondary">
                  {t(`sessions.permissionText.${permission}`)}
                </span>
              </span>
            </DropdownMenuRadioItem>
          ))}
        </DropdownMenuRadioGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
