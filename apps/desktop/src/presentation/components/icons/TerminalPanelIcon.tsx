import { PanelFrame, type PanelIconProps } from "@/presentation/components/icons/PanelFrame";

/** The terminal: a prompt and its cursor. */
export function TerminalPanelIcon({ open }: PanelIconProps) {
  return (
    <PanelFrame open={open}>
      <path d="m7 9.25 2.75 2.75L7 14.75" />
      <path d="M13 15h4" />
    </PanelFrame>
  );
}
