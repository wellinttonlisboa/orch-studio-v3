import type { KeyboardEvent, PointerEvent } from "react";
import { cn } from "@/presentation/lib/cn";

type ResizeHandleProps = {
  /** Edge of the panel where it stays. */
  edge: "top" | "left";
  label: string;
  size: number;
  min: number;
  max: () => number;
  onResize: (size: number) => void;
};

const STEP = 24;

/** The edge of a panel, to drag or to move with the arrows. */
function ResizeHandle({ edge, label, size, min, max, onResize }: ResizeHandleProps) {
  const vertical = edge === "left";
  const change = (next: number) => onResize(Math.round(Math.max(min, Math.min(max(), next))));

  const drag = (event: PointerEvent<HTMLHRElement>) => {
    event.preventDefault();
    const handle = event.currentTarget;
    const from = vertical ? event.clientX : event.clientY;
    handle.setPointerCapture(event.pointerId);
    const move = (own: globalThis.PointerEvent) =>
      change(size + from - (vertical ? own.clientX : own.clientY));
    const stop = () => {
      handle.removeEventListener("pointermove", move);
      handle.removeEventListener("pointerup", stop);
      handle.removeEventListener("pointercancel", stop);
    };
    handle.addEventListener("pointermove", move);
    handle.addEventListener("pointerup", stop);
    handle.addEventListener("pointercancel", stop);
  };
  const press = (event: KeyboardEvent) => {
    const [grow, shrink] = vertical ? ["ArrowLeft", "ArrowRight"] : ["ArrowUp", "ArrowDown"];
    if (event.key === grow || event.key === shrink) {
      event.preventDefault();
      change(size + (event.key === grow ? STEP : -STEP));
    }
  };

  return (
    <hr
      tabIndex={0}
      aria-label={label}
      aria-orientation={vertical ? "vertical" : "horizontal"}
      aria-valuenow={size}
      aria-valuemin={min}
      aria-valuemax={max()}
      data-slot="resize-handle"
      className={cn(
        "absolute z-10 m-0 touch-none border-0 bg-transparent transition-colors outline-none hover:bg-accent-brand/60 focus-visible:bg-accent-brand",
        vertical
          ? "inset-y-0 -left-[3px] h-full w-1.5 cursor-col-resize"
          : "inset-x-0 -top-[3px] h-1.5 w-full cursor-row-resize",
      )}
      onPointerDown={drag}
      onKeyDown={press}
    />
  );
}

export { ResizeHandle };
