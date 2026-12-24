import type {
  SimulationMode,
  SimulationParticipant,
} from "../../types/simulation";

/** Modes that the create dialog offers. Legacy modes remain playable but are not listed. */
export const SUPPORTED_SIMULATION_MODES: readonly SimulationMode[] = [
  "roleplay",
  "scene",
] as const;

/** New + legacy Roleplay family and Scene — playable without Interactive. */
export function isSupportedSimulationMode(mode: SimulationMode): boolean {
  return (
    mode === "roleplay" ||
    mode === "character_rp" ||
    mode === "multi_rp" ||
    mode === "scene"
  );
}

/** Unified Roleplay family (new + legacy cast modes). */
export function isRoleplaySimulationMode(mode: SimulationMode): boolean {
  return (
    mode === "roleplay" ||
    mode === "character_rp" ||
    mode === "multi_rp"
  );
}

/** Display key: hide legacy mode names behind the unified Roleplay label. */
export function simulationModeLabelKey(
  mode: SimulationMode,
): `simulation.mode.${SimulationMode}` | "simulation.mode.roleplay" {
  if (isRoleplaySimulationMode(mode)) {
    return "simulation.mode.roleplay";
  }
  return `simulation.mode.${mode}`;
}

/** NPC cast members (excludes player identity). */
export function npcParticipants(
  participants: readonly SimulationParticipant[],
): SimulationParticipant[] {
  return participants.filter((item) => item.role === "npc");
}

/** Roleplay player identity, if present. */
export function userAvatarParticipant(
  participants: readonly SimulationParticipant[],
): SimulationParticipant | null {
  return participants.find((item) => item.role === "user_avatar") ?? null;
}

/** Whether the cast may accept another Knowledge character. */
export function canAddSimulationParticipant(
  mode: SimulationMode,
  _npcCount: number,
): boolean {
  return isSupportedSimulationMode(mode);
}

/** NPC cast size required before sending a turn for a supported mode. */
export function canSendSimulationTurn(
  mode: SimulationMode,
  npcCount: number,
): boolean {
  return isSupportedSimulationMode(mode) && npcCount >= 1;
}

/** Confirmed session memory (inject + extract) — Roleplay family and Scene. */
export function sessionSupportsMemory(mode: SimulationMode): boolean {
  return isSupportedSimulationMode(mode);
}

export function emptySceneConfig(): {
  location: string;
  time: string;
  atmosphere: string;
  background: string;
  objective: string;
  conflict: string;
  constraints: string;
} {
  return {
    location: "",
    time: "",
    atmosphere: "",
    background: "",
    objective: "",
    conflict: "",
    constraints: "",
  };
}
