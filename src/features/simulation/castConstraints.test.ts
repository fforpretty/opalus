import { describe, expect, it } from "vitest";
import {
  canAddSimulationParticipant,
  canSendSimulationTurn,
  isSupportedSimulationMode,
  SUPPORTED_SIMULATION_MODES,
} from "./castConstraints";

describe("simulation castConstraints", () => {
  it("only exposes character_rp and multi_rp as creatable modes", () => {
    expect([...SUPPORTED_SIMULATION_MODES]).toEqual([
      "character_rp",
      "multi_rp",
    ]);
    expect(isSupportedSimulationMode("character_rp")).toBe(true);
    expect(isSupportedSimulationMode("multi_rp")).toBe(true);
    expect(isSupportedSimulationMode("scene")).toBe(false);
    expect(isSupportedSimulationMode("interactive")).toBe(false);
  });

  it("requires exactly one participant for character roleplay send", () => {
    expect(canSendSimulationTurn("character_rp", 0)).toBe(false);
    expect(canSendSimulationTurn("character_rp", 1)).toBe(true);
    expect(canSendSimulationTurn("character_rp", 2)).toBe(false);
    expect(canAddSimulationParticipant("character_rp", 0)).toBe(true);
    expect(canAddSimulationParticipant("character_rp", 1)).toBe(false);
  });

  it("requires at least two participants for multi-character roleplay send", () => {
    expect(canSendSimulationTurn("multi_rp", 0)).toBe(false);
    expect(canSendSimulationTurn("multi_rp", 1)).toBe(false);
    expect(canSendSimulationTurn("multi_rp", 2)).toBe(true);
    expect(canAddSimulationParticipant("multi_rp", 5)).toBe(true);
  });

  it("blocks unsupported modes from cast/send", () => {
    expect(canAddSimulationParticipant("scene", 0)).toBe(false);
    expect(canSendSimulationTurn("interactive", 3)).toBe(false);
  });
});
