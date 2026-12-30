import { Check, ChevronDown } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { RegistryLayer } from "@/domain/registry/registryLayer";
import { Button } from "@/presentation/components/ui/button";
import {
  Command,
  CommandEmpty,
  CommandInput,
  CommandItem,
  CommandList,
} from "@/presentation/components/ui/command";
import { Popover, PopoverContent, PopoverTrigger } from "@/presentation/components/ui/popover";

const LAYERS: readonly RegistryLayer[] = ["organization", "user", "workspace"];

type RegistryLayerPickerProps = {
  value: RegistryLayer;
  onChange: (layer: RegistryLayer) => void;
};

/** Searchable layer picker. Never a native select. */
export function RegistryLayerPicker({ value, onChange }: RegistryLayerPickerProps) {
  const { t } = useTranslation();
  const [open, setOpen] = useState(false);
  return (
    <Popover open={open} onOpenChange={setOpen}>
      <PopoverTrigger asChild>
        <Button
          type="button"
          variant="outline"
          className="w-full justify-between"
          data-testid="registry-layer-picker"
        >
          {t(`registry.layer.${value}`)}
          <ChevronDown className="size-4" aria-hidden />
        </Button>
      </PopoverTrigger>
      <PopoverContent className="w-[var(--radix-popover-trigger-width)] p-0" align="start">
        <Command>
          <CommandInput placeholder={t("registry.add.layerSearch")} />
          <CommandList>
            <CommandEmpty>{t("registry.add.layerEmpty")}</CommandEmpty>
            {LAYERS.map((layer) => (
              <CommandItem
                key={layer}
                value={t(`registry.layer.${layer}`)}
                onSelect={() => {
                  onChange(layer);
                  setOpen(false);
                }}
              >
                {t(`registry.layer.${layer}`)}
                {layer === value ? <Check className="ml-auto size-4" aria-hidden /> : null}
              </CommandItem>
            ))}
          </CommandList>
        </Command>
      </PopoverContent>
    </Popover>
  );
}
