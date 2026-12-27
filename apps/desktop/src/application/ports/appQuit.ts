/** The person wants to leave the app while agents work. Only the desktop shell asks. */
export interface AppQuit {
  /** Hears the question, also one that came before the page was ready. Gives back how to stop. */
  onAsked(listener: () => void): () => void;
  /** Leaves the app, or stays in it. */
  answer(quit: boolean): Promise<void>;
}
