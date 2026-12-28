import { ChevronDown, ListFilter } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import {
  DropdownMenu,
  DropdownMenuCheckboxItem,
  DropdownMenuContent,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";
import { CliMark } from "@/presentation/features/usage/CliMark";
import { byCli } from "@/presentation/features/usage/cliColor";
import { useCliName } from "@/presentation/hooks/useCliName";

type UsageAgentFilterProps = {
  /** The ones with something to show. */
  known: string[];
  /** Empty for all of them. */
  picked: string[];
  onPick: (picked: string[]) => void;
};

/** Which agents the whole screen is about. */
export function UsageAgentFilter({ known, picked, onPick }: UsageAgentFilterProps) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const options = [...new Set([...known, ...picked])].sort(byCli);
  const [only] = picked;
  const name =
    picked.length === 1 && only
      ? cliName(only)
      : t(picked.length === 0 ? "usage.filter.all" : "usage.filter.some", {
          count: picked.length,
        });
  // The menu stays open: more than one may be picked.
  const stay = (event: Event) => event.preventDefault();
  return (
    <DropdownMenu>
      <DropdownMenuTrigger asChild>
        <Button
          size="sm"
          variant="outline"
          className="text-xs"
          aria-label={t("usage.filter.label", { name })}
          data-testid="usage-filter"
        >
          {picked.length > 0 ? (
            picked.map((slug) => <CliMark key={slug} slug={slug} />)
          ) : (
            <ListFilter aria-hidden />
          )}
          {name}
          <ChevronDown className="text-text-muted" aria-hidden />
        </Button>
      </DropdownMenuTrigger>
      <DropdownMenuContent align="start" className="min-w-48">
        <DropdownMenuCheckboxItem
          checked={picked.length === 0}
          onCheckedChange={() => onPick([])}
          onSelect={stay}
        >
          {t("usage.filter.all")}
        </DropdownMenuCheckboxItem>
        {options.length > 0 ? <DropdownMenuSeparator /> : null}
        {options.map((slug) => (
          <DropdownMenuCheckboxItem
            key={slug}
            checked={picked.includes(slug)}
            onCheckedChange={(on) =>
              onPick(on ? [...picked, slug].sort(byCli) : picked.filter((own) => own !== slug))
            }
            onSelect={stay}
            data-testid={`usage-filter-${slug}`}
          >
            <CliMark slug={slug} />
            {cliName(slug)}
          </DropdownMenuCheckboxItem>
        ))}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}
