import type { SimulationMode } from "../../types/simulation";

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
