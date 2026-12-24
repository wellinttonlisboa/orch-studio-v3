import { describe, expect, it } from "vitest";
import {
  mapProjectFileEntry,
  mapProjectFilePreview,
} from "@/infrastructure/transport/mappers/projectFilesMapper";

describe("projectFilesMapper", () => {
  it("maps file entry DTO fields", () => {
    expect(
      mapProjectFileEntry({
        name: "README.md",
        relative_path: "README.md",
        is_directory: false,
      }),
    ).toEqual({
      name: "README.md",
      relativePath: "README.md",
      isDirectory: false,
    });
  });

  it("maps file preview DTO fields", () => {
    expect(
      mapProjectFilePreview({
        relative_path: "src/main.ts",
        size_bytes: 42,
        is_binary: false,
        truncated: true,
        content: "hello",
      }),
    ).toEqual({
      relativePath: "src/main.ts",
      sizeBytes: 42,
      isBinary: false,
      truncated: true,
      content: "hello",
    });
  });
});
