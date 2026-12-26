/** Opens pages in the person's own browser. */
export interface ExternalLinks {
  open(url: string): Promise<void>;
}
