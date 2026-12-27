import { cliColor } from "@/presentation/features/usage/cliColor";

/** The color of a CLI, beside its name. */
export function CliMark({ slug }: { slug: string }) {
  return (
    <span
      className="inline-block size-2.5 shrink-0 rounded-[3px]"
      style={{ background: cliColor(slug) }}
      aria-hidden
    />
  );
}
