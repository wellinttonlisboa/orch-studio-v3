/** Something that needs the person, told outside the window. */
export type PersonNotice = {
  id: string;
  title: string;
  text: string;
};

/** Reaches a person who is looking at something else. */
export interface PersonNotices {
  /** Whether the person has the app in front of them. */
  isWatching(): boolean;
  tell(notice: PersonNotice): Promise<void>;
  /** Hears which notice the person opened. Gives back how to stop. */
  onOpened(listener: (id: string) => void): () => void;
}
