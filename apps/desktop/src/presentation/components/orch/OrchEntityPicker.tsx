import { useVirtualizer } from "@tanstack/react-virtual";
import { CheckIcon, ChevronsUpDownIcon, XIcon } from "lucide-react";
import { useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import {
  Command,
  CommandEmpty,
  CommandInput,
  CommandItem,
  CommandList,
} from "@/presentation/components/ui/command";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";
import { cn } from "@/presentation/lib/cn";

export type OrchEntityPickerItem = {
  id: string;
  label: string;
  subtitle?: string;
  badge?: string;
};

type OrchEntityPickerBaseProps = {
  items: OrchEntityPickerItem[];
  placeholder: string;
  searchPlaceholder: string;
  emptyLabel: string;
  className?: string;
  "data-testid"?: string;
  disabled?: boolean;
};

type OrchEntityPickerSingleProps = OrchEntityPickerBaseProps & {
  mode: "single";
  value: string | null;
  onValueChange: (id: string | null) => void;
  allowClear?: boolean;
  clearLabel?: string;
};

type OrchEntityPickerMultipleProps = OrchEntityPickerBaseProps & {
  mode: "multiple";
  value: string[];
  onValueChange: (ids: string[]) => void;
};

export type OrchEntityPickerProps = OrchEntityPickerSingleProps | OrchEntityPickerMultipleProps;

/** Below this count, render flat rows (virtualizer can miss rows before list mount). */
const ORCH_ENTITY_PICKER_VIRTUALIZE_THRESHOLD = 32;

function itemById(items: OrchEntityPickerItem[]) {
  const map = new Map<string, OrchEntityPickerItem>();
  for (const item of items) {
    map.set(item.id, item);
  }
  return map;
}

export function OrchEntityPicker(props: OrchEntityPickerProps) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  const [search, setSearch] = useState("");
  const listRef = useRef<HTMLDivElement | null>(null);

  const lookup = useMemo(() => itemById(props.items), [props.items]);

  const filtered = useMemo(() => {
    const needle = search.trim().toLowerCase();
    if (!needle) {
      return props.items;
    }
    return props.items.filter((item) => {
      const hay = `${item.label} ${item.subtitle ?? ""} ${item.badge ?? ""}`.toLowerCase();
      return hay.includes(needle);
    });
  }, [props.items, search]);

  const useVirtualList = filtered.length > ORCH_ENTITY_PICKER_VIRTUALIZE_THRESHOLD;

  const virtualizer = useVirtualizer({
    count: useVirtualList ? filtered.length : 0,
    getScrollElement: () => listRef.current,
    estimateSize: () => 40,
    overscan: 12,
  });

  const selectedSet = useMemo(() => {
    if (props.mode === "multiple") {
      return new Set(props.value);
    }
    return props.value ? new Set([props.value]) : new Set<string>();
  }, [props]);

  const triggerLabel = useMemo(() => {
    if (props.mode === "multiple") {
      if (props.value.length === 0) {
        return props.placeholder;
      }
      if (props.value.length === 1) {
        return lookup.get(props.value[0] ?? "")?.label ?? props.value[0];
      }
      return t("terminal.entityPicker.selectedCount", { count: props.value.length });
    }
    if (!props.value) {
      return props.placeholder;
    }
    return lookup.get(props.value)?.label ?? props.value;
  }, [lookup, props, t]);

  const toggleItem = (id: string) => {
    if (props.mode === "single") {
      props.onValueChange(props.value === id ? null : id);
      setOpen(false);
      return;
    }
    const next = new Set(props.value);
    if (next.has(id)) {
      next.delete(id);
    } else {
      next.add(id);
    }
    props.onValueChange([...next]);
  };

  const removeChip = (id: string) => {
    if (props.mode !== "multiple") {
      return;
    }
    props.onValueChange(props.value.filter((value) => value !== id));
  };

  return (
    <div className={cn("space-y-1.5", props.className)}>
      <Popover open={open} onOpenChange={setOpen}>
        <PopoverTrigger asChild>
          <Button
            type="button"
            variant="outline"
            role="combobox"
            aria-expanded={open}
            disabled={props.disabled}
            data-testid={props["data-testid"]}
            className="h-8 w-full justify-between gap-2 font-normal"
          >
            <span className="min-w-0 truncate text-left">{triggerLabel}</span>
            <ChevronsUpDownIcon className="size-3.5 shrink-0 opacity-60" />
          </Button>
        </PopoverTrigger>
        <PopoverContent
          className="w-[min(20rem,var(--radix-popover-trigger-width))] p-0"
          align="start"
        >
          <Command shouldFilter={false}>
            <CommandInput
              placeholder={props.searchPlaceholder}
              value={search}
              onValueChange={setSearch}
              aria-label={props.searchPlaceholder}
            />
            <CommandList
              ref={listRef}
              className="max-h-64 overflow-auto"
              aria-label={props.placeholder}
            >
              {filtered.length === 0 ? <CommandEmpty>{props.emptyLabel}</CommandEmpty> : null}
              {useVirtualList ? (
                <div
                  className="relative w-full"
                  style={{ height: `${virtualizer.getTotalSize()}px` }}
                >
                  {virtualizer.getVirtualItems().map((virtualRow) => {
                    const item = filtered[virtualRow.index];
                    if (!item) {
                      return null;
                    }
                    const selected = selectedSet.has(item.id);
                    return (
                      <CommandItem
                        key={item.id}
                        value={item.id}
                        data-index={virtualRow.index}
                        ref={virtualizer.measureElement}
                        className="absolute left-0 flex w-full items-center gap-2"
                        style={{ transform: `translateY(${virtualRow.start}px)` }}
                        onSelect={() => toggleItem(item.id)}
                      >
                        <CheckIcon
                          className={cn("size-4 shrink-0", selected ? "opacity-100" : "opacity-0")}
                        />
                        <span className="min-w-0 flex-1">
                          <span className="block truncate font-medium">{item.label}</span>
                          {item.subtitle ? (
                            <span className="block truncate text-xs text-muted-foreground">
                              {item.subtitle}
                            </span>
                          ) : null}
                        </span>
                        {item.badge ? (
                          <Badge variant="secondary" className="shrink-0 font-normal text-[10px]">
                            {item.badge}
                          </Badge>
                        ) : null}
                      </CommandItem>
                    );
                  })}
                </div>
              ) : (
                filtered.map((item) => {
                  const selected = selectedSet.has(item.id);
                  return (
                    <CommandItem
                      key={item.id}
                      value={item.id}
                      className="flex w-full items-center gap-2"
                      onSelect={() => toggleItem(item.id)}
                    >
                      <CheckIcon
                        className={cn("size-4 shrink-0", selected ? "opacity-100" : "opacity-0")}
                      />
                      <span className="min-w-0 flex-1">
                        <span className="block truncate font-medium">{item.label}</span>
                        {item.subtitle ? (
                          <span className="block truncate text-xs text-muted-foreground">
                            {item.subtitle}
                          </span>
                        ) : null}
                      </span>
                      {item.badge ? (
                        <Badge variant="secondary" className="shrink-0 font-normal text-[10px]">
                          {item.badge}
                        </Badge>
                      ) : null}
                    </CommandItem>
                  );
                })
              )}
              {props.mode === "single" && props.allowClear && props.value ? (
                <CommandItem
                  value="__clear__"
                  onSelect={() => {
                    props.onValueChange(null);
                    setOpen(false);
                  }}
                  className="border-t text-muted-foreground"
                >
                  {props.clearLabel ?? t("terminal.entityPicker.clear")}
                </CommandItem>
              ) : null}
            </CommandList>
          </Command>
        </PopoverContent>
      </Popover>
      {props.mode === "multiple" && props.value.length > 0 ? (
        <div className="flex flex-wrap gap-1">
          {props.value.map((id) => {
            const item = lookup.get(id);
            return (
              <Badge key={id} variant="secondary" className="gap-1 pr-1 font-normal">
                <span className="max-w-[8rem] truncate">{item?.label ?? id}</span>
                <button
                  type="button"
                  className="rounded-sm p-0.5 hover:bg-muted"
                  onClick={() => removeChip(id)}
                  aria-label={t("terminal.entityPicker.removeItem", {
                    label: item?.label ?? id,
                  })}
                >
                  <XIcon className="size-3" />
                </button>
              </Badge>
            );
          })}
        </div>
      ) : null}
    </div>
  );
}
