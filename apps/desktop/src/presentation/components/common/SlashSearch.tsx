import { Search } from "lucide-react";
import { useEffect, useRef } from "react";
import { Input } from "@/presentation/components/ui/input";
import { Kbd } from "@/presentation/components/ui/kbd";
import { shouldIgnoreSlashQuickSearch } from "@/presentation/lib/keyboardChord";

type SlashSearchProps = {
  value: string;
  /** What can be written there. */
  label: string;
  onChange: (value: string) => void;
  "data-testid"?: string;
};

/** Searches in the list of a screen. The bar key goes there, and Escape empties it. */
export function SlashSearch({ value, label, onChange, ...props }: SlashSearchProps) {
  const input = useRef<HTMLInputElement>(null);
  useEffect(() => {
    const onKeyDown = (event: KeyboardEvent) => {
      if (event.key === "/" && !shouldIgnoreSlashQuickSearch(event)) {
        event.preventDefault();
        input.current?.focus();
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);
  return (
    <div className="relative w-[270px]">
      <Search
        className="absolute top-1/2 left-2.5 size-3.5 -translate-y-1/2 text-text-muted"
        aria-hidden
      />
      <Input
        ref={input}
        className="h-8 pr-8 pl-8"
        value={value}
        placeholder={label}
        aria-label={label}
        onChange={(event) => onChange(event.target.value)}
        onKeyDown={(event) => event.key === "Escape" && onChange("")}
        data-testid={props["data-testid"]}
      />
      <Kbd className="absolute top-1/2 right-2.5 -translate-y-1/2" aria-hidden>
        /
      </Kbd>
    </div>
  );
}
