import { type LucideIcon, X } from "lucide-react";
import { cn } from "@/presentation/lib/cn";

type TakeOut = { label: string; onClick: () => void };

type AttachmentChipProps = {
  icon: LucideIcon;
  label: string;
  detail?: string;
  /** The whole name, when it does not fit. */
  title?: string;
  takeOut?: TakeOut;
  className?: string;
};

/** Something that goes with a message, by its name. */
function AttachmentChip({
  icon: Icon,
  label,
  detail,
  title,
  takeOut,
  className,
}: AttachmentChipProps) {
  return (
    <span
      data-slot="attachment-chip"
      title={title}
      className={cn(
        "inline-flex h-7 max-w-full min-w-0 items-center gap-1.5 rounded-lg border border-border-subtle bg-surface-interactive px-2 text-[12.5px]",
        className,
      )}
    >
      <Icon className="size-3.5 shrink-0 text-text-secondary" aria-hidden />
      <span className="max-w-64 truncate font-medium text-text-primary">{label}</span>
      {detail ? <span className="max-w-40 truncate text-text-secondary">{detail}</span> : null}
      {takeOut ? (
        <button
          type="button"
          aria-label={takeOut.label}
          className="-mr-1 flex size-5 shrink-0 items-center justify-center rounded text-text-secondary hover:bg-surface-elevated hover:text-text-primary"
          onClick={takeOut.onClick}
        >
          <X className="size-3" aria-hidden />
        </button>
      ) : null}
    </span>
  );
}

type AttachmentImageProps = {
  name: string;
  /** Nothing while it comes. */
  src: string | null;
  takeOut?: TakeOut;
  /** Shows it large. */
  onOpen?: { label: string; onClick: () => void };
};

/** A picture that goes with a message, small. */
function AttachmentImage({ name, src, takeOut, onOpen }: AttachmentImageProps) {
  const picture = src ? (
    <img src={src} alt={name} className="size-full object-cover object-top" />
  ) : null;
  return (
    <span
      data-slot="attachment-image"
      title={name}
      className="relative inline-block h-[62px] w-[94px] shrink-0 overflow-hidden rounded-lg border border-border-subtle bg-surface-interactive"
    >
      {onOpen ? (
        <button
          type="button"
          className="size-full cursor-zoom-in"
          aria-label={onOpen.label}
          onClick={onOpen.onClick}
        >
          {picture}
        </button>
      ) : (
        picture
      )}
      {takeOut ? (
        <button
          type="button"
          aria-label={takeOut.label}
          className="absolute top-1 right-1 flex size-5 items-center justify-center rounded bg-surface-canvas/85 text-text-primary hover:bg-surface-canvas"
          onClick={takeOut.onClick}
        >
          <X className="size-3" aria-hidden />
        </button>
      ) : null}
    </span>
  );
}

export { AttachmentChip, AttachmentImage };
