import type { MessageKey } from "./catalog";
import { getLocale } from "./localeStore";
import { t } from "./t";
import type { Locale } from "./types";

/**
 * Canonical English names for project default types (seeded on create_project).
 * Localized display maps by name until the user renames the type.
 */
export const DEFAULT_KNOWLEDGE_TYPE_NAMES = {
  character: "Character",
  location: "Location",
  event: "Event",
  object: "Object",
  organization: "Organization",
  worldRule: "World Rule",
} as const;

const DEFAULT_TYPE_NAME_KEYS: Record<string, MessageKey> = {
  [DEFAULT_KNOWLEDGE_TYPE_NAMES.character]: "knowledge.builtin.character",
  [DEFAULT_KNOWLEDGE_TYPE_NAMES.location]: "knowledge.builtin.location",
  [DEFAULT_KNOWLEDGE_TYPE_NAMES.event]: "knowledge.builtin.event",
  [DEFAULT_KNOWLEDGE_TYPE_NAMES.object]: "knowledge.builtin.object",
  [DEFAULT_KNOWLEDGE_TYPE_NAMES.organization]: "knowledge.builtin.organization",
  [DEFAULT_KNOWLEDGE_TYPE_NAMES.worldRule]: "knowledge.builtin.worldRule",
};

/** Stable schema keys seeded on defaults → localized labels. */
const DEFAULT_FIELD_LABEL_KEYS: Record<string, MessageKey> = {
  aliases: "knowledge.builtinField.aliases",
  age: "knowledge.builtinField.age",
  occupation: "knowledge.builtinField.occupation",
  affiliation: "knowledge.builtinField.affiliation",
  appearance: "knowledge.builtinField.appearance",
  personality: "knowledge.builtinField.personality",
  region: "knowledge.builtinField.region",
  climate: "knowledge.builtinField.climate",
  scale: "knowledge.builtinField.scale",
  landmarks: "knowledge.builtinField.landmarks",
  atmosphere: "knowledge.builtinField.atmosphere",
  when: "knowledge.builtinField.when",
  where: "knowledge.builtinField.where",
  participants: "knowledge.builtinField.participants",
  outcome: "knowledge.builtinField.outcome",
  ongoing: "knowledge.builtinField.ongoing",
  owner: "knowledge.builtinField.owner",
  origin: "knowledge.builtinField.origin",
  material: "knowledge.builtinField.material",
  powers: "knowledge.builtinField.powers",
  status: "knowledge.builtinField.status",
  leader: "knowledge.builtinField.leader",
  headquarters: "knowledge.builtinField.headquarters",
  purpose: "knowledge.builtinField.purpose",
  members_note: "knowledge.builtinField.membersNote",
  domain: "knowledge.builtinField.domain",
  severity: "knowledge.builtinField.severity",
  exceptions: "knowledge.builtinField.exceptions",
  consequences: "knowledge.builtinField.consequences",
  publicly_known: "knowledge.builtinField.publiclyKnown",
};

/**
 * Localized display label for a knowledge type.
 * Unrenamed project defaults map by English seed name; otherwise `name` is shown as stored.
 */
export function knowledgeTypeDisplayName(
  type: { id: string; name: string; is_builtin?: boolean },
  locale: Locale = getLocale(),
): string {
  const key = DEFAULT_TYPE_NAME_KEYS[type.name];
  if (key !== undefined) {
    return t(key, locale);
  }
  return type.name;
}

/**
 * Localized label for a schema field. Default seeded keys map by `key`;
 * other fields return `label` unchanged.
 */
export function knowledgeFieldDisplayLabel(
  field: { key: string; label: string },
  locale: Locale = getLocale(),
): string {
  const messageKey = DEFAULT_FIELD_LABEL_KEYS[field.key];
  if (messageKey !== undefined) {
    return t(messageKey, locale);
  }
  return field.label;
}
