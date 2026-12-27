import { X } from "lucide-react";
import { type KeyboardEvent, type ReactNode, useEffect, useRef } from "react";
import { cn } from "@/presentation/lib/cn";

type PanelTabProps = {
  label: string;
  /** Said in a quieter tone after the label. */
  detail?: string;
  mark?: ReactNode;
  active: boolean;
  /** The view that it opens. */
  controls: string;
  onPick: () => void;
  close?: { label: string; onClose: () => void };
  testId?: string;
};

/** Goes to the tab beside it with the arrows. */
function move(event: KeyboardEvent<HTMLButtonElement>) {
  const step = { ArrowRight: 1, ArrowLeft: -1 }[event.key];
  const list = event.currentTarget.closest("[role=tablist]");
  if (!step || !list) {
    return;
  }
  const tabs = [...list.querySelectorAll<HTMLButtonElement>("[role=tab]")];
  const next = tabs.at((tabs.indexOf(event.currentTarget) + step) % tabs.length);
  next?.focus();
  next?.click();
}

/** A tab of a panel around the page. */
function PanelTab({ label, detail, mark, active, controls, onPick, close, testId }: PanelTabProps) {
  const place = useRef<HTMLSpanElement>(null);
  useEffect(() => {
    if (active) {
      place.current?.scrollIntoView?.({ block: "nearest", inline: "nearest" });
    }
  }, [active]);
  return (
    <span
      ref={place}
      role="presentation"
      className={cn(
        "flex h-full shrink-0 items-center text-[12.5px] whitespace-nowrap text-text-secondary",
        active && "text-text-primary shadow-[inset_0_-2px_0_var(--accent-brand)]",
      )}
    >
      <button
        type="button"
        role="tab"
        aria-selected={active}
        aria-controls={controls}
        tabIndex={active ? 0 : -1}
        className={cn(
          "flex h-full items-center gap-1.5 px-2.5 font-medium outline-none hover:text-text-primary focus-visible:ring-2 focus-visible:ring-ring/60 focus-visible:ring-inset",
          active && "font-semibold",
          close && "pr-1",
        )}
        data-testid={testId}
        onClick={onPick}
        onKeyDown={move}
      >
        {mark}
        <span className="max-w-48 truncate">{label}</span>
        {detail ? <span className="font-normal text-text-muted">{detail}</span> : null}
      </button>
      {close ? (
        <button
          type="button"
          aria-label={close.label}
          title={close.label}
          className="mr-1.5 rounded p-0.5 text-text-muted hover:bg-surface-interactive hover:text-text-primary"
          onClick={close.onClose}
        >
          <X className="size-3" aria-hidden />
        </button>
      ) : null}
    </span>
  );
}

export { PanelTab };
