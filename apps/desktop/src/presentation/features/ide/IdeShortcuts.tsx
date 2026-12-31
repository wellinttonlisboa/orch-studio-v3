import { useEffect } from "react";
import { useIdeStore } from "@/stores/ideStore";

export function IdeShortcuts() {
  const openComposer = useIdeStore((s) => s.openComposer);

  useEffect(() => {
    const onKey = (event: KeyboardEvent) => {
      const mod = event.metaKey || event.ctrlKey;
      if (!mod) {
        return;
      }
      if (!event.altKey && !event.shiftKey && event.key.toLowerCase() === "n") {
        event.preventDefault();
        openComposer("chat");
        return;
      }
      if (event.altKey && event.key === "1") {
        event.preventDefault();
        openComposer("card");
      }
      if (event.altKey && event.key === "2") {
        event.preventDefault();
        openComposer("chat");
      }
      if (event.altKey && event.key === "3") {
        event.preventDefault();
        openComposer("quick_task");
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [openComposer]);

  return null;
}
