// Inline: the packed app opens from a file, where a mask cannot load another file.
import studioBrush from "@/presentation/assets/studio-brush.png?inline";
import { cn } from "@/presentation/lib/cn";

type BrandWordmarkProps = {
  className?: string;
  /** Larger, on the screen that opens the app. */
  large?: boolean;
};

const BRUSH = `url("${studioBrush}") center / contain no-repeat`;

/** The name of the app, the same wherever it is. */
export function BrandWordmark({ className, large }: BrandWordmarkProps) {
  return (
    <span
      className={cn("flex shrink-0 items-center gap-0.5 text-text-primary select-none", className)}
      data-testid="brand-wordmark"
      aria-hidden
    >
      <span
        className={cn(
          "font-brand leading-none font-extrabold",
          large ? "text-[33px]" : "text-[18px]",
        )}
      >
        Code
      </span>
      <span
        className={cn("block aspect-[439/160] bg-accent-brand-bright", large ? "h-11" : "h-6")}
        style={{ mask: BRUSH, WebkitMask: BRUSH }}
      />
    </span>
  );
}
