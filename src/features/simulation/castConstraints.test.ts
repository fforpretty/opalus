import { describe, expect, it } from "vitest";
import type { SimulationParticipant } from "../../types/simulation";
import {
  canAddSimulationParticipant,
  canSendSimulationTurn,
  isRoleplaySimulationMode,
  isSupportedSimulationMode,
  npcParticipants,
  sessionSupportsMemory,
  simulationModeLabelKey,
  SUPPORTED_SIMULATION_MODES,
  userAvatarParticipant,
} from "./castConstraints";

function participant(
  role: SimulationParticipant["role"],
  id: string,
): SimulationParticipant {
  return {
    id,
    session_id: "s1",
    knowledge_entry_id: role === "npc" ? `e-${id}` : null,
    display_name: id,
    snapshot_json: "{}",
    snapshot_entry_updated_at: null,
    role,
    sort_order: 0,
    created_at: "t",
  };
}

describe("simulation castConstraints", () => {
  it("exposes roleplay and scene as creatable modes", () => {
    expect([...SUPPORTED_SIMULATION_MODES]).toEqual(["roleplay", "scene"]);
    expect(isSupportedSimulationMode("roleplay")).toBe(true);
    expect(isSupportedSimulationMode("character_rp")).toBe(true);
    expect(isSupportedSimulationMode("multi_rp")).toBe(true);
    expect(isSupportedSimulationMode("scene")).toBe(true);
    expect(isSupportedSimulationMode("interactive")).toBe(false);
  });

  it("maps legacy modes to the unified roleplay label", () => {
    expect(simulationModeLabelKey("roleplay")).toBe("simulation.mode.roleplay");
    expect(simulationModeLabelKey("character_rp")).toBe(
      "simulation.mode.roleplay",
    );
    expect(simulationModeLabelKey("multi_rp")).toBe("simulation.mode.roleplay");
    expect(simulationModeLabelKey("scene")).toBe("simulation.mode.scene");
    expect(isRoleplaySimulationMode("roleplay")).toBe(true);
    expect(isRoleplaySimulationMode("scene")).toBe(false);
  });

  it("send gates count NPC cast only", () => {
    for (const mode of [
      "roleplay",
      "character_rp",
      "multi_rp",
      "scene",
    ] as const) {
      expect(canSendSimulationTurn(mode, 0)).toBe(false);
      expect(canSendSimulationTurn(mode, 1)).toBe(true);
      expect(canSendSimulationTurn(mode, 2)).toBe(true);
      expect(canAddSimulationParticipant(mode, 0)).toBe(true);
      expect(canAddSimulationParticipant(mode, 5)).toBe(true);
      expect(sessionSupportsMemory(mode)).toBe(true);
    }
    expect(sessionSupportsMemory("interactive")).toBe(false);
  });

  it("splits player identity from NPC cast", () => {
    const cast = [
      participant("user_avatar", "me"),
      participant("npc", "ada"),
      participant("npc", "ben"),
    ];
    expect(userAvatarParticipant(cast)?.id).toBe("me");
    expect(npcParticipants(cast).map((item) => item.id)).toEqual([
      "ada",
      "ben",
    ]);
    expect(userAvatarParticipant([participant("npc", "ada")])).toBeNull();
  });
});
