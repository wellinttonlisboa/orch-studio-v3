import { type RefObject, useEffect, useState } from "react";
import { linesOfPiece } from "@/domain/agentSession/attachment";

/** First and last line of what is selected in an element that has only a text. */
export function useSelectedLines(place: RefObject<HTMLElement | null>): [number, number] | null {
  const [lines, setLines] = useState<[number, number] | null>(null);
  useEffect(() => {
    const look = () => {
      const selection = document.getSelection();
      const box = place.current;
      if (!box || !selection || selection.isCollapsed || selection.rangeCount === 0) {
        setLines(null);
        return;
      }
      const range = selection.getRangeAt(0);
      if (!box.contains(range.commonAncestorContainer)) {
        setLines(null);
        return;
      }
      const before = range.cloneRange();
      before.selectNodeContents(box);
      before.setEnd(range.startContainer, range.startOffset);
      const start = before.toString().length;
      setLines(linesOfPiece(box.textContent ?? "", start, start + range.toString().length));
    };
    document.addEventListener("selectionchange", look);
    return () => document.removeEventListener("selectionchange", look);
  }, [place]);
  return lines;
}
