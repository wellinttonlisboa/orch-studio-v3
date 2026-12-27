import { cn } from "@/presentation/lib/cn";

type BrandWordmarkProps = {
  className?: string;
};

export function BrandWordmark({ className }: BrandWordmarkProps) {
  return (
    <div className={cn("flex items-center gap-2 select-none", className)} aria-hidden>
      <svg width="18" height="18" viewBox="0 0 18 18" fill="none" className="shrink-0">
        <title>Code Studio</title>
        <circle cx="4" cy="9" r="2.25" fill="currentColor" className="text-text-primary" />
        <circle cx="9" cy="9" r="2.25" fill="currentColor" className="text-text-primary" />
        <circle cx="14" cy="9" r="2.25" fill="currentColor" className="text-accent-brand-bright" />
      </svg>
      <span className="flex items-baseline gap-1 leading-none">
        <span className="text-[13px] font-semibold tracking-[0.18em] text-text-primary">CODE</span>
        <span className="font-script text-[15px] text-accent-brand-bright">Studio</span>
      </span>
    </div>
  );
}
