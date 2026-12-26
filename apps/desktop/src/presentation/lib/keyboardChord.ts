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
  if (isEditableTarget(target)) {
    return true;
  }
  if (target instanceof Element && target.closest(".xterm") !== null) {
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
