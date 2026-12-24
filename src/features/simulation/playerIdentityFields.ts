import type { KnowledgeField } from "../knowledge/knowledgeSchema";
import {
  parseKnowledgeCustomFields,
  parseKnowledgeSchema,
} from "../knowledge/knowledgeSchema";
import type { ParticipantSnapshot } from "../../types/simulation";

/** Keep card summary in sync after the dedicated summary field was removed (matches Knowledge). */
export function summaryPreviewFromContent(content: string): string {
  const trimmed = content.trim().replace(/\s+/g, " ");
  if (!trimmed) {
    return "";
  }
  return trimmed.length > 120 ? `${trimmed.slice(0, 120)}…` : trimmed;
}

export function parseSnapshotCustomFields(
  snapshot: ParticipantSnapshot | null,
): Record<string, unknown> {
  if (!snapshot) {
    return {};
  }
  const parsed = parseKnowledgeCustomFields(snapshot.custom_fields);
  return parsed.ok ? parsed.value : {};
}

export function serializeCustomFieldsDraft(
  draft: Record<string, unknown>,
): string {
  const cleaned: Record<string, unknown> = {};
  for (const [key, value] of Object.entries(draft)) {
    if (value === undefined) {
      continue;
    }
    cleaned[key] = value;
  }
  return JSON.stringify(cleaned);
}

/** Schema fields from a Knowledge type, or empty when unavailable. */
export function schemaFieldsFromTypeSchema(
  schemaJson: string | null | undefined,
): KnowledgeField[] {
  if (!schemaJson) {
    return [];
  }
  const parsed = parseKnowledgeSchema(schemaJson);
  return parsed.ok ? parsed.fields : [];
}

/**
 * Field definitions for the identity editor: schema fields first, then orphan
 * keys present in the snapshot but missing from the schema (as text).
 */
export function identityFieldDefinitions(
  schemaFields: readonly KnowledgeField[],
  values: Readonly<Record<string, unknown>>,
): KnowledgeField[] {
  const seen = new Set(schemaFields.map((field) => field.key));
  const orphans: KnowledgeField[] = [];
  for (const key of Object.keys(values)) {
    if (seen.has(key)) {
      continue;
    }
    orphans.push({ key, label: key, type: "text" });
  }
  return [...schemaFields, ...orphans];
}
