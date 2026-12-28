import { cliLogos } from "@/presentation/components/cliLogos";
import { cn } from "@/presentation/lib/cn";

/** Logo of an agent CLI. Its name is always beside it. */
export function CliLogo({ slug, className }: { slug: string; className?: string }) {
  const logo = cliLogos.get(slug);
  return (
    <span
      className={cn(
        "inline-grid size-8 shrink-0 place-items-center rounded-md border border-border-subtle bg-surface-docked text-text-primary",
        className,
      )}
      data-logo={slug}
      aria-hidden
    >
      {logo ? (
        <svg viewBox="0 0 24 24" className="size-[60%]" aria-hidden="true">
          <path d={logo.path} fill={logo.color ?? "currentColor"} fillRule="evenodd" />
        </svg>
      ) : null}
    </span>
  );
}
