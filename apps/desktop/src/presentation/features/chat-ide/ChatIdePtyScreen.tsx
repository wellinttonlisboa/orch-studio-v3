import { useQueryClient } from "@tanstack/react-query";
import { FitAddon } from "@xterm/addon-fit";
import { SearchAddon } from "@xterm/addon-search";
import { WebLinksAddon } from "@xterm/addon-web-links";
import { WebglAddon } from "@xterm/addon-webgl";
import { Terminal as Screen } from "@xterm/xterm";
import { useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { TERMINALS_KEY } from "@/application/useCases/terminal/useTerminals";
import { useUiStore } from "@/stores/uiStore";
import "@xterm/xterm/css/xterm.css";

function colorsOf(place: Element) {
  const style = getComputedStyle(place);
  const color = (name: string) => style.getPropertyValue(name).trim() || undefined;
  return {
    background: color("--surface-canvas"),
    foreground: color("--text-primary"),
    cursor: color("--text-primary"),
    cursorAccent: color("--surface-canvas"),
    selectionBackground: color("--surface-interactive"),
    red: color("--status-rose"),
    green: color("--status-emerald"),
    yellow: color("--status-amber"),
    blue: color("--status-blue"),
    magenta: color("--accent-brand-bright"),
  };
}

type ChatIdePtyScreenProps = {
  terminalId: string;
  title: string;
  search: string;
  onSize: (cols: number, rows: number) => void;
};

/** xterm.js screen of a card PTY, with fit, search, web-links, and WebGL. */
export function ChatIdePtyScreen({ terminalId, title, search, onSize }: ChatIdePtyScreenProps) {
  const { t } = useTranslation();
  const { terminal, externalLinks } = useGateways();
  const client = useQueryClient();
  const theme = useUiStore((s) => s.themePreference);
  const place = useRef<HTMLDivElement>(null);
  const screen = useRef<Screen | null>(null);
  const finder = useRef<SearchAddon | null>(null);

  useEffect(() => {
    const box = place.current;
    if (!box) {
      return;
    }
    const own = new Screen({
      cursorBlink: true,
      fontFamily: getComputedStyle(box).fontFamily,
      fontSize: 12,
      scrollback: 5_000,
      theme: colorsOf(box),
    });
    screen.current = own;
    const fit = new FitAddon();
    const searchAddon = new SearchAddon();
    finder.current = searchAddon;
    own.loadAddon(fit);
    own.loadAddon(searchAddon);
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

    let replaying = false;
    const typed = own.onData((data) => {
      if (!replaying) {
        terminal.write(terminalId, data).catch(() => {});
      }
    });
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
        onSize(own.cols, own.rows);
        terminal.resize(terminalId, own.rows, own.cols).catch(() => {});
      }
    };
    resize();
    const watch = new ResizeObserver(resize);
    watch.observe(box);
    own.focus();
    return () => {
      watch.disconnect();
      unfollow();
      typed.dispose();
      own.dispose();
      screen.current = null;
      finder.current = null;
    };
  }, [client, externalLinks, onSize, terminal, terminalId]);

  useEffect(() => {
    if (search.trim()) {
      finder.current?.findNext(search);
    }
  }, [search]);

  // biome-ignore lint/correctness/useExhaustiveDependencies: the colors come from the theme
  useEffect(() => {
    const frame = requestAnimationFrame(() => {
      if (screen.current && place.current) {
        screen.current.options.theme = colorsOf(place.current);
      }
    });
    return () => cancelAnimationFrame(frame);
  }, [theme]);

  return (
    <section
      aria-label={t("terminal.screen", { name: title })}
      className="relative min-h-0 min-w-0 flex-1 overflow-hidden bg-surface-canvas px-3 py-2 font-mono"
      data-testid="chat-ide-pty-screen"
    >
      <div ref={place} className="size-full" />
    </section>
  );
}
