import { useQueryClient } from "@tanstack/react-query";
import { FitAddon } from "@xterm/addon-fit";
import { WebLinksAddon } from "@xterm/addon-web-links";
import { WebglAddon } from "@xterm/addon-webgl";
import { Terminal as Screen } from "@xterm/xterm";
import { Paperclip } from "lucide-react";
import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { TERMINALS_KEY } from "@/application/useCases/terminal/useTerminals";
import { Button } from "@/presentation/components/ui/button";
import { useMessageInboxStore } from "@/stores/messageInboxStore";
import { useUiStore } from "@/stores/uiStore";
import "@xterm/xterm/css/xterm.css";

/** The screen draws by itself, so the colors of the app have to be told to it. */
function colorsOf(place: Element) {
  const style = getComputedStyle(place);
  const color = (name: string) => style.getPropertyValue(name).trim() || undefined;
  return {
    background: color("--surface-docked"),
    foreground: color("--text-primary"),
    cursor: color("--text-primary"),
    cursorAccent: color("--surface-docked"),
    selectionBackground: color("--surface-interactive"),
    red: color("--status-rose"),
    green: color("--status-emerald"),
    yellow: color("--status-amber"),
    blue: color("--status-blue"),
    magenta: color("--accent-brand-bright"),
  };
}

type TerminalScreenProps = {
  terminalId: string;
  title: string;
  /** Takes the keyboard when it shows. */
  focused: boolean;
};

/** A terminal on the screen. What it wrote while nobody looked comes from the server. */
export function TerminalScreen({ terminalId, title, focused }: TerminalScreenProps) {
  const { t } = useTranslation();
  const { terminal, externalLinks } = useGateways();
  const client = useQueryClient();
  const theme = useUiStore((s) => s.themePreference);
  const place = useRef<HTMLDivElement>(null);
  const screen = useRef<Screen | null>(null);
  const [selected, setSelected] = useState("");
  const { open: writing, put } = useMessageInboxStore();

  useEffect(() => {
    const box = place.current;
    if (!box) {
      return;
    }
    const own = new Screen({
      cursorBlink: true,
      fontFamily: getComputedStyle(box).fontFamily,
      fontSize: 13,
      scrollback: 5_000,
      theme: colorsOf(box),
    });
    screen.current = own;
    const fit = new FitAddon();
    own.loadAddon(fit);
    // Programs write the addresses, so a click alone does not go there.
    own.loadAddon(
      new WebLinksAddon((event, url) => {
        if (event.metaKey || event.ctrlKey) {
          void externalLinks.open(url);
        }
      }),
    );
    own.open(box);
    try {
      const webgl = new WebglAddon();
      webgl.onContextLoss(() => webgl.dispose());
      own.loadAddon(webgl);
    } catch {
      // Without WebGL it draws slower.
    }

    // Programs ask the screen questions. The answer to one from the past would be typed now.
    let replaying = false;
    const typed = own.onData((data) => {
      if (!replaying) {
        // One that ended takes nothing more, and the panel says so.
        terminal.write(terminalId, data).catch(() => {});
      }
    });
    const picked = own.onSelectionChange(() => setSelected(own.getSelection().trimEnd()));
    const unfollow = terminal.follow(terminalId, {
      onPast: (bytes) => {
        replaying = true;
        own.reset();
        own.write(bytes, () => {
          replaying = false;
        });
      },
      onOutput: (bytes) => own.write(bytes),
      onEnded: () => void client.invalidateQueries({ queryKey: TERMINALS_KEY }),
    });

    let size = "";
    const resize = () => {
      if (box.clientWidth === 0 || box.clientHeight === 0) {
        return;
      }
      fit.fit();
      if (size !== `${own.rows}x${own.cols}`) {
        size = `${own.rows}x${own.cols}`;
        terminal.resize(terminalId, own.rows, own.cols).catch(() => {});
      }
    };
    resize();
    const watch = new ResizeObserver(resize);
    watch.observe(box);
    return () => {
      watch.disconnect();
      unfollow();
      typed.dispose();
      picked.dispose();
      setSelected("");
      own.dispose();
      screen.current = null;
    };
  }, [client, externalLinks, terminal, terminalId]);

  // biome-ignore lint/correctness/useExhaustiveDependencies: the colors come from the theme
  useEffect(() => {
    // The class of the theme changes in an effect of the shell.
    const frame = requestAnimationFrame(() => {
      if (screen.current && place.current) {
        screen.current.options.theme = colorsOf(place.current);
      }
    });
    return () => cancelAnimationFrame(frame);
  }, [theme]);

  useEffect(() => {
    if (focused) {
      screen.current?.focus();
    }
  }, [focused]);

  return (
    <section
      aria-label={t("terminal.screen", { name: title })}
      className="relative min-h-0 min-w-0 flex-1 overflow-hidden px-3 py-2 font-mono"
      data-testid="terminal-screen"
    >
      <div ref={place} className="size-full" />
      {writing && selected.trim() !== "" ? (
        <Button
          type="button"
          size="xs"
          variant="outline"
          className="absolute top-2 right-4 z-10 bg-surface-elevated font-sans shadow-md"
          onClick={() => {
            put({ type: "text", name: "", terminal: true, text: selected });
            screen.current?.clearSelection();
          }}
        >
          <Paperclip aria-hidden />
          {t("files.attach")}
        </Button>
      ) : null}
    </section>
  );
}
