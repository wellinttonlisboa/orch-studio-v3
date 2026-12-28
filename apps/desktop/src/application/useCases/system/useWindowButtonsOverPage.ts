import { useEffect, useState } from "react";
import { useGateways } from "@/application/gateways";

/** Whether the page has to leave room for the buttons of the window. */
export function useWindowButtonsOverPage(): boolean {
  const { windowFrame } = useGateways();
  const [over, setOver] = useState(false);
  useEffect(() => windowFrame.onButtonsOverPage(setOver), [windowFrame]);
  return over;
}
