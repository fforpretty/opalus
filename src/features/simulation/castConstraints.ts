import type { SimulationMode } from "../../types/simulation";

/** Modes that Phase 1.4 can create and run. */
export const SUPPORTED_SIMULATION_MODES: readonly SimulationMode[] = [
  "character_rp",
  "multi_rp",
] as const;

export function isSupportedSimulationMode(mode: SimulationMode): boolean {
  return mode === "character_rp" || mode === "multi_rp";
}

/** Whether the cast may accept another Knowledge character. */
export function canAddSimulationParticipant(
  mode: SimulationMode,
  participantCount: number,
): boolean {
  if (mode === "character_rp") {
    return participantCount < 1;
  }
  if (mode === "multi_rp") {
    return true;
  }
  return false;
}

/** Cast size required before sending a turn for a supported mode. */
export function canSendSimulationTurn(
  mode: SimulationMode,
  participantCount: number,
): boolean {
  if (mode === "character_rp") {
    return participantCount === 1;
  }
  if (mode === "multi_rp") {
    return participantCount >= 2;
  }
  return false;
}
