export type ProjectFilePreview = {
  relativePath: string;
  sizeBytes: number;
  isBinary: boolean;
  truncated: boolean;
  content: string;
};
