import type { LibraryKnowledgeEntry } from "../types/library";
import { invokeCommand } from "./tauri";

export function listLibraryKnowledgeEntries(input: {
  projectId?: string | null;
  typeName?: string | null;
  query?: string | null;
}): Promise<LibraryKnowledgeEntry[]> {
  return invokeCommand<LibraryKnowledgeEntry[]>(
    "list_library_knowledge_entries",
    {
      input: {
        projectId: input.projectId ?? null,
        typeName: input.typeName ?? null,
        query: input.query ?? null,
      },
    },
  );
}

export function listLibraryTypeNames(): Promise<string[]> {
  return invokeCommand<string[]>("list_library_type_names");
}
