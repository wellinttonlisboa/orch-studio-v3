import { ChevronDown, Shield } from "lucide-react";
import { useTranslation } from "react-i18next";
import type { RequestPermission } from "@/domain/requestQueue/queuedRequest";
import { Button } from "@/presentation/components/ui/button";
import { Command, CommandItem, CommandList } from "@/presentation/components/ui/command";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";

const PERMISSIONS: RequestPermission[] = ["approval_required", "read_only", "workspace_write"];

type AccessPickerProps = {
  value: RequestPermission;
  waiting?: boolean;
  onChange?: (value: RequestPermission) => void;
  described?: boolean;
};

/** Shared access-level control for composers. */
export function AccessPicker({
  value,
  waiting = false,
  onChange,
  described = false,
}: AccessPickerProps) {
  const { t } = useTranslation();
  const chip = waiting ? t("chatIde.approvalChip") : t(`ide.request.permission.${value}`);
  const name = t(`sessions.permission.${value}`);
  if (!onChange) {
    return (
      <span className="inline-flex h-[22px] items-center gap-1 rounded-[5px] bg-surface-docked px-1.5 text-[10.5px] text-text-muted">
        <Shield className="size-2.5" aria-hidden />
        {chip}
      </span>
    );
  }
  if (described) {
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
            onValueChange={(next) => onChange(next as RequestPermission)}
          >
            {PERMISSIONS.map((permission) => (
              <DropdownMenuRadioItem key={permission} value={permission} className="items-start">
                <span>
                  <span className="block font-medium">
                    {t(`sessions.permission.${permission}`)}
                  </span>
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
  return (
    <Popover>
      <PopoverTrigger asChild>
        <button
          type="button"
          className="inline-flex h-[22px] items-center gap-1 rounded-[5px] bg-surface-docked px-1.5 text-[10.5px] text-text-muted"
          aria-label={t("ide.request.approval")}
        >
          <Shield className="size-2.5" aria-hidden />
          {chip}
        </button>
      </PopoverTrigger>
      <PopoverContent className="w-56 p-0" align="start">
        <Command>
          <CommandList>
            {PERMISSIONS.map((permission) => (
              <CommandItem
                key={permission}
                value={permission}
                onSelect={() => onChange(permission)}
              >
                {t(`ide.request.permission.${permission}`)}
              </CommandItem>
            ))}
          </CommandList>
        </Command>
      </PopoverContent>
    </Popover>
  );
}
