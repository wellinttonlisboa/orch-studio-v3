import {
  FlaskConical,
  Globe,
  type LucideProps,
  Package,
  Play,
  SquareTerminal,
  Zap,
} from "lucide-react";
import type { ActionIcon } from "@/domain/projectAction/projectAction";

const GLYPHS = {
  play: Play,
  globe: Globe,
  flask: FlaskConical,
  package: Package,
  terminal: SquareTerminal,
  bolt: Zap,
} as const;

/** The picture of an action. */
export function ActionGlyph({ icon, ...props }: { icon: ActionIcon } & LucideProps) {
  const Glyph = GLYPHS[icon];
  return <Glyph aria-hidden {...props} />;
}
