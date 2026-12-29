import { cn } from "@/presentation/lib/cn";

const TONE = {
  project: "bg-status-blue/14",
  conversation: "bg-accent-brand/16",
  result: "bg-status-emerald/12",
} as const;

export type CodeTone = keyof typeof TONE;

type CodeLinesProps = {
  above: string;
  text: string;
  below: string;
  /** The line of the file where `text` begins. */
  line: number;
  tone: CodeTone;
};

function split(text: string): string[] {
  const lines = text.split("\n");
  return lines.at(-1) === "" ? lines.slice(0, -1) : lines;
}

/** Lines of a file, with the ones that matter in a color, between the ones around them. */
export function CodeLines({ above, text, below, line, tone }: CodeLinesProps) {
  const before = split(above);
  const own = split(text);
  const all = [...before, ...own, ...split(below)];
  const isOwn = (place: number) => place >= before.length && place < before.length + own.length;
  return (
    <div className="overflow-x-auto py-1.5 font-mono text-[12.5px] leading-[22px]">
      <div className="w-max min-w-full">
        {all.map((content, place) => (
          <div
            // biome-ignore lint/suspicious/noArrayIndexKey: a line is its place
            key={place}
            className={cn(
              "flex gap-3 px-3 whitespace-pre",
              isOwn(place) ? [TONE[tone], "text-text-primary"] : "text-text-secondary",
            )}
          >
            <span className="w-8 shrink-0 text-right text-text-muted select-none" aria-hidden>
              {line - before.length + place}
            </span>
            {content || " "}
          </div>
        ))}
      </div>
    </div>
  );
}
