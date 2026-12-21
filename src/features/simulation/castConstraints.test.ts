import { describe, expect, it } from "vitest";
import {
  canAddSimulationParticipant,
  canSendSimulationTurn,
  isSupportedSimulationMode,
  simulationModeLabelKey,
  SUPPORTED_SIMULATION_MODES,
} from "./castConstraints";

describe("simulation castConstraints", () => {
  it("only exposes roleplay as a creatable mode", () => {
    expect([...SUPPORTED_SIMULATION_MODES]).toEqual(["roleplay"]);
    expect(isSupportedSimulationMode("roleplay")).toBe(true);
    expect(isSupportedSimulationMode("character_rp")).toBe(true);
    expect(isSupportedSimulationMode("multi_rp")).toBe(true);
    expect(isSupportedSimulationMode("scene")).toBe(false);
    expect(isSupportedSimulationMode("interactive")).toBe(false);
  });

  it("maps legacy modes to the unified roleplay label", () => {
    expect(simulationModeLabelKey("roleplay")).toBe("simulation.mode.roleplay");
    expect(simulationModeLabelKey("character_rp")).toBe(
      "simulation.mode.roleplay",
    );
    expect(simulationModeLabelKey("multi_rp")).toBe("simulation.mode.roleplay");
    expect(simulationModeLabelKey("scene")).toBe("simulation.mode.scene");
  });

  it("roleplay family needs at least one cast member and allows adding more", () => {
    for (const mode of ["roleplay", "character_rp", "multi_rp"] as const) {
      expect(canSendSimulationTurn(mode, 0)).toBe(false);
      expect(canSendSimulationTurn(mode, 1)).toBe(true);
      expect(canSendSimulationTurn(mode, 2)).toBe(true);
      expect(canAddSimulationParticipant(mode, 0)).toBe(true);
      expect(canAddSimulationParticipant(mode, 5)).toBe(true);
    }
  });
});
