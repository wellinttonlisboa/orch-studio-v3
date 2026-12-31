/** Built-in IDE chords that Settings and ⌘K list. */
export const IDE_SHORTCUTS = [
  { id: "command_palette", chord: "mod+k" },
  { id: "new_request", chord: "mod+n" },
  { id: "new_card", chord: "mod+alt+1" },
  { id: "new_chat", chord: "mod+alt+2" },
  { id: "new_quick_task", chord: "mod+alt+3" },
  { id: "close_tab", chord: "mod+w" },
  { id: "split_editor", chord: "mod+\\" },
  { id: "toggle_terminal", chord: "ctrl+`" },
  { id: "toggle_sidebar", chord: "mod+b" },
  { id: "toggle_right_sidebar", chord: "mod+alt+b" },
] as const;

export type IdeShortcutId = (typeof IDE_SHORTCUTS)[number]["id"];
