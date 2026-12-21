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
