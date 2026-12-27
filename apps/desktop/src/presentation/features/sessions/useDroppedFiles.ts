import { useEffect, useRef, useState } from "react";

/** Takes the files that are dropped anywhere in the window. Tells while there are some above it. */
export function useDroppedFiles(onFiles: (files: File[]) => void): boolean {
  const [above, setAbove] = useState(false);
  const take = useRef(onFiles);
  take.current = onFiles;
  useEffect(() => {
    const hasFiles = (event: DragEvent) => event.dataTransfer?.types.includes("Files") ?? false;
    const over = (event: DragEvent) => {
      if (hasFiles(event)) {
        // Without this the window would open the file.
        event.preventDefault();
        setAbove(true);
      }
    };
    const leave = (event: DragEvent) => {
      if (event.relatedTarget === null) {
        setAbove(false);
      }
    };
    const drop = (event: DragEvent) => {
      setAbove(false);
      if (hasFiles(event)) {
        event.preventDefault();
        take.current([...(event.dataTransfer?.files ?? [])]);
      }
    };
    window.addEventListener("dragover", over);
    window.addEventListener("dragleave", leave);
    window.addEventListener("drop", drop);
    return () => {
      window.removeEventListener("dragover", over);
      window.removeEventListener("dragleave", leave);
      window.removeEventListener("drop", drop);
    };
  }, []);
  return above;
}
