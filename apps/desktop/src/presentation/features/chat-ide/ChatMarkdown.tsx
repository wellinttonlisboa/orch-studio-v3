import remarkGfm from "remark-gfm";
import { Streamdown } from "streamdown";
import "streamdown/styles.css";

type ChatMarkdownProps = {
  text: string;
  streaming: boolean;
};

/** Markdown of an agent message. Streaming keeps incomplete markup readable. */
export function ChatMarkdown({ text, streaming }: ChatMarkdownProps) {
  return (
    <Streamdown
      className="text-[12px] leading-[1.5] text-text-primary"
      mode={streaming ? "streaming" : "static"}
      remarkPlugins={[remarkGfm]}
    >
      {text}
    </Streamdown>
  );
}
