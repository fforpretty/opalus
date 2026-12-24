import type { ParticipantSnapshot, SimulationParticipant } from "../../types/simulation";

export function parseParticipantSnapshot(
  participant: SimulationParticipant,
): ParticipantSnapshot | null {
  try {
    const parsed = JSON.parse(participant.snapshot_json) as ParticipantSnapshot;
    if (
      typeof parsed !== "object" ||
      parsed === null ||
      typeof parsed.name !== "string"
    ) {
      return null;
    }
    return parsed;
  } catch {
    return null;
  }
}

export function participantSummaryLine(participant: SimulationParticipant): string {
  const snapshot = parseParticipantSnapshot(participant);
  if (snapshot?.summary?.trim()) {
    return snapshot.summary.trim();
  }
  return "";
}

/** Source project label for cast cards (empty when missing on older snapshots). */
export function participantSourceProject(
  participant: SimulationParticipant,
): string {
  const snapshot = parseParticipantSnapshot(participant);
  const name = snapshot?.project_name?.trim();
  return name || "";
}

/**
 * Deep-link target for opening the linked Knowledge entry.
 * Uses snapshot `project_id` when present (cross-project cast); otherwise
 * `fallbackProjectId` (current simulation project).
 */
export function participantKnowledgeTarget(
  participant: SimulationParticipant,
  fallbackProjectId: string,
): { projectId: string; entryId: string } | null {
  const entryId = participant.knowledge_entry_id?.trim();
  if (!entryId) {
    return null;
  }
  const snapshot = parseParticipantSnapshot(participant);
  const projectId =
    snapshot?.project_id?.trim() || fallbackProjectId.trim();
  if (!projectId) {
    return null;
  }
  return { projectId, entryId };
}
