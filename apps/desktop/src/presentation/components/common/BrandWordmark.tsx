// Inline: the packed app opens from a file, where a mask cannot load another file.
import studioBrush from "@/presentation/assets/studio-brush.png?inline";
import { cn } from "@/presentation/lib/cn";

type BrandWordmarkProps = {
  className?: string;
};

const BRUSH = `url("${studioBrush}") center / contain no-repeat`;

export function BrandWordmark({ className }: BrandWordmarkProps) {
  return (
    <span
      className={cn("flex shrink-0 items-center gap-0.5 text-text-primary select-none", className)}
      data-testid="brand-wordmark"
      aria-hidden
    >
      <span className="font-brand text-[18px] leading-none font-extrabold">Code</span>
      <span
        className="block aspect-[439/160] h-6 bg-accent-brand-bright"
        style={{ mask: BRUSH, WebkitMask: BRUSH }}
      />
    </span>
  );
}
