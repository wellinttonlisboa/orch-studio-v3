const MODIFIER_KEYS = new Set(["mod", "meta", "ctrl", "control", "alt", "shift"]);

function isEditableTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) {
    return false;
  }
  const tag = target.tagName;
  if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") {
    return true;
  }
  return target.isContentEditable;
}

/** Returns true when Settings `/` quick-search should not steal focus (modifiers or editable targets). */
export function shouldIgnoreSlashQuickSearch(event: KeyboardEvent): boolean {
  if (event.metaKey || event.ctrlKey) {
    return true;
  }
  return shouldIgnoreGlobalShortcut(event);
}

/** Returns true when a global shortcut should be ignored (focused field, xterm, modifiers). */
export function shouldIgnoreGlobalShortcut(event: KeyboardEvent): boolean {
  if (event.altKey || event.shiftKey) {
    return true;
  }
  const target = event.target;
  const inTerminal = target instanceof Element && target.closest(".xterm") !== null;
  if (inTerminal) {
    return !(event.metaKey || event.ctrlKey);
  }
  if (isEditableTarget(target)) {
    return true;
  }
  return false;
}

function eventKeyToken(event: KeyboardEvent): string {
  if (event.key === " ") {
    return "space";
  }
  return event.key.length === 1 ? event.key.toLowerCase() : event.key.toLowerCase();
}

/** Matches `mod+k` style chords against a keyboard event. */
export function keyboardEventMatchesChord(event: KeyboardEvent, chord: string): boolean {
  const parts = chord
    .toLowerCase()
    .split("+")
    .map((part) => part.trim())
    .filter(Boolean);
  if (parts.length === 0) {
    return false;
  }
  let needsMod = false;
  let needsMeta = false;
  let needsCtrl = false;
  let needsAlt = false;
  let needsShift = false;
  let keyPart: string | undefined;

  for (const part of parts) {
    if (MODIFIER_KEYS.has(part)) {
      if (part === "mod") {
        needsMod = true;
      } else if (part === "meta") {
        needsMeta = true;
      } else if (part === "ctrl" || part === "control") {
        needsCtrl = true;
      } else if (part === "alt") {
        needsAlt = true;
      } else if (part === "shift") {
        needsShift = true;
      }
    } else {
      keyPart = part;
    }
  }

  if (!keyPart) {
    return false;
  }

  const modOk = needsMod ? event.metaKey || event.ctrlKey : true;
  const metaOk = needsMeta ? event.metaKey : true;
  const ctrlOk = needsCtrl ? event.ctrlKey : true;
  const altOk = needsAlt ? event.altKey : !event.altKey;
  const shiftOk = needsShift ? event.shiftKey : !event.shiftKey;

  return modOk && metaOk && ctrlOk && altOk && shiftOk && eventKeyToken(event) === keyPart;
}

export const DEFAULT_SHORTCUT_CHORDS: Record<string, string> = {
  command_palette: "mod+k",
  project_switcher: "mod+p",
  new_card: "mod+n",
  new_terminal: "mod+t",
};

/** Keys of a chord as the keyboard of the person names them. */
export function formatChordLabel(chord: string): string {
  if (!chord) {
    return "";
  }
  const isMac = typeof navigator !== "undefined" && /Mac/i.test(navigator.platform);
  return chord
    .split("+")
    .map((part) => {
      if (part === "mod") {
        return isMac ? "⌘" : "Ctrl";
      }
      if (part === "meta") {
        return "⌘";
      }
      if (part === "alt") {
        return isMac ? "⌥" : "Alt";
      }
      if (part === "ctrl" || part === "control") {
        return "Ctrl";
      }
      return part.length === 1 ? part.toUpperCase() : part;
    })
    .join(isMac ? "" : "+");
}

/**
 * The digit of `Alt+1` to `Alt+9`, by its place on the keyboard: with this modifier a Mac types
 * other characters. A field where the person writes keeps its keys, but a terminal does not.
 */
export function actionDigit(event: KeyboardEvent): number | null {
  if (!event.altKey || event.ctrlKey || event.metaKey || event.shiftKey || event.repeat) {
    return null;
  }
  const inTerminal = event.target instanceof Element && event.target.closest(".xterm") !== null;
  if (isEditableTarget(event.target) && !inTerminal) {
    return null;
  }
  const digit = /^Digit([1-9])$/.exec(event.code)?.[1];
  return digit ? Number(digit) : null;
}
