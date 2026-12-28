import { Check, Folder, Minus, Plus } from "lucide-react";
import type { ReactNode } from "react";
import { Trans } from "react-i18next";
import { Spinner } from "@/presentation/components/ui/spinner";

const MARKS = {
  /** It is there already. */
  has: <Check className="size-3.5 shrink-0 text-status-emerald" aria-hidden />,
  /** It will be there. */
  adds: <Plus className="size-3.5 shrink-0 text-accent-brand-bright" aria-hidden />,
  lacks: <Minus className="size-3.5 shrink-0 text-text-muted" aria-hidden />,
  place: <Folder className="size-3.5 shrink-0 text-text-secondary" aria-hidden />,
  works: <Spinner className="shrink-0" />,
};

export type FolderFact = {
  mark: keyof typeof MARKS;
  /** Key of the catalogs. What is between `<0>` goes in bold. */
  text: string;
  name?: string;
};

/** What is known of a folder, or what will be done with it. */
export function FolderFacts({ title, facts }: { title?: string; facts: FolderFact[] }): ReactNode {
  if (facts.length === 0) {
    return null;
  }
  return (
    <div
      className="space-y-2 rounded-lg border border-border-hairline bg-surface-docked/50 px-3 py-2.5 text-[13px] text-text-secondary"
      role="status"
      data-testid="add-project-facts"
    >
      {title ? <p className="text-xs font-semibold">{title}</p> : null}
      <ul className="space-y-1.5">
        {facts.map(({ mark, text, name = "" }) => (
          <li key={text} className="flex items-center gap-2">
            {MARKS[mark]}
            <span className="min-w-0 break-words">
              <Trans
                i18nKey={text}
                values={{ name }}
                components={[
                  <strong key="name" className="font-semibold break-all text-text-primary" />,
                ]}
              />
            </span>
          </li>
        ))}
      </ul>
    </div>
  );
}
