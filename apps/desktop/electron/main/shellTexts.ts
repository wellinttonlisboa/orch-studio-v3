import en from "../../../../locales/desktop/en.json" with { type: "json" };
import es from "../../../../locales/desktop/es.json" with { type: "json" };
import ptBR from "../../../../locales/desktop/pt-BR.json" with { type: "json" };

export type ShellTexts = typeof en;

/** What the shell says before there is a page to say it, in the language of the computer. */
export function shellTexts(locale: string): ShellTexts {
  const language = locale.slice(0, 2).toLowerCase();
  if (language === "pt") {
    return ptBR;
  }
  return language === "es" ? es : en;
}
