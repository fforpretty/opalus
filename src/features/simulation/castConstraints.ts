import type { SimulationMode } from "../../types/simulation";

/** Modes that the create dialog offers. Legacy modes remain playable but are not listed. */
export const SUPPORTED_SIMULATION_MODES: readonly SimulationMode[] = [
  "roleplay",
] as const;

/** New + legacy Roleplay family — playable without Scene/Interactive. */
export function isSupportedSimulationMode(mode: SimulationMode): boolean {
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
  if (
    mode === "roleplay" ||
    mode === "character_rp" ||
    mode === "multi_rp"
  ) {
    return "simulation.mode.roleplay";
  }
  return `simulation.mode.${mode}`;
}

/** Whether the cast may accept another Knowledge character. */
export function canAddSimulationParticipant(
  mode: SimulationMode,
  _participantCount: number,
): boolean {
  return isSupportedSimulationMode(mode);
}

/** Cast size required before sending a turn for a supported mode. */
export function canSendSimulationTurn(
  mode: SimulationMode,
  participantCount: number,
): boolean {
  return isSupportedSimulationMode(mode) && participantCount >= 1;
}
