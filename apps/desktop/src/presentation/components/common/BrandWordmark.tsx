import { cn } from "@/presentation/lib/cn";

type BrandWordmarkProps = {
  className?: string;
};

export function BrandWordmark({ className }: BrandWordmarkProps) {
  return (
    <span
      className={cn(
        "shrink-0 text-[15px] font-bold tracking-tight text-text-primary select-none",
        className,
      )}
      aria-hidden
    >
      Code <span className="text-accent-brand-bright">Studio</span>
    </span>
  );
}
