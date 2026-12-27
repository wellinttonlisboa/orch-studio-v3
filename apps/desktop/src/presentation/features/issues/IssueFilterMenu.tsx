import { ChevronDown } from "lucide-react";
import { Button } from "@/presentation/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuRadioGroup,
  DropdownMenuRadioItem,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";
import { cn } from "@/presentation/lib/cn";

type IssueFilterMenuProps = {
  label: string;
  value: string;
  /** The value that narrows nothing. */
  standard: string;
  options: readonly { value: string; label: string }[];
  onChange: (value: string) => void;
};

/** One of the filters, with what it lets through now. */
export function IssueFilterMenu({
  label,
  value,
  standard,
  options,
  onChange,
}: IssueFilterMenuProps) {
  const name = options.find((own) => own.value === value)?.label ?? value;
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button
          type="button"
          size="sm"
          variant="outline"
          className={cn(
            "font-normal",
            value !== standard && "border-accent-brand/55 bg-accent-brand/12",
          )}
        >
          <span className="text-text-muted">{label}</span>
          <span className="max-w-40 truncate">{name}</span>
          <ChevronDown aria-hidden />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="start" className="max-h-80 overflow-y-auto">
        <DropdownMenuRadioGroup value={value} onValueChange={onChange}>
          {options.map((own) => (
            <DropdownMenuRadioItem key={own.value} value={own.value}>
              {own.label}
            </DropdownMenuRadioItem>
          ))}
        </DropdownMenuRadioGroup>
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
