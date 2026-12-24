import type { ProjectFileEntry } from "@/domain/projectFiles/projectFileEntry";
import type { ProjectFilePreview } from "@/domain/projectFiles/projectFilePreview";
import type {
  ProjectFileEntryDto,
  ProjectFilePreviewDto,
} from "@/infrastructure/generated/bindings";

export function mapProjectFileEntry(dto: ProjectFileEntryDto): ProjectFileEntry {
  return {
    name: dto.name,
    relativePath: dto.relative_path,
    isDirectory: dto.is_directory,
  };
}

export function mapProjectFilePreview(dto: ProjectFilePreviewDto): ProjectFilePreview {
  return {
    relativePath: dto.relative_path,
    sizeBytes: dto.size_bytes,
    isBinary: dto.is_binary,
    truncated: dto.truncated,
    content: dto.content,
  };
}
