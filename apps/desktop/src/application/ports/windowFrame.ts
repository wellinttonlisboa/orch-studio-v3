/** The frame of the window that holds the page. Only the desktop shell has one. */
export interface WindowFrame {
  /** Tells whether the buttons of the window sit over the page, now and when it changes. Gives back how to stop. */
  onButtonsOverPage(listener: (over: boolean) => void): () => void;
}
