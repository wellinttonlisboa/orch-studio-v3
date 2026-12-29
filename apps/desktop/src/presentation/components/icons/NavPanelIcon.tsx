import { PanelFrame, type PanelIconProps } from "@/presentation/components/icons/PanelFrame";

/** The side bar: wide while it has names, thin while it only has icons. */
export function NavPanelIcon({ open }: PanelIconProps) {
  return (
    <PanelFrame open={open}>
      <rect
        x="6"
        y="7.5"
        height="9"
        rx="1"
        width={open ? 5 : 2}
        fill="currentColor"
        stroke="none"
        className="transition-[width] motion-reduce:transition-none"
      />
    </PanelFrame>
  );
}
