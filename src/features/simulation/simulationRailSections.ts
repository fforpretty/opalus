/** Persist Simulation side-rail section open flags (localStorage). */

export const SIMULATION_RAIL_SECTIONS_KEY =
  "virelai.simulation.rail-sections.v1";

export type SimulationRailSectionId =
  | "playerIdentity"
  | "cast"
  | "sessionInstructions"
  | "sceneConfig"
  | "memory"
  | "sceneBrief";

export type SimulationRailSectionOpen = Record<
  SimulationRailSectionId,
  boolean
>;

export const DEFAULT_SIMULATION_RAIL_SECTIONS: SimulationRailSectionOpen = {
  playerIdentity: true,
  cast: true,
  sessionInstructions: true,
  sceneConfig: true,
  memory: true,
  sceneBrief: true,
};

export function readSimulationRailSections(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !==
  "undefined"
    ? localStorage
    : null,
): SimulationRailSectionOpen {
  if (!storage) {
    return { ...DEFAULT_SIMULATION_RAIL_SECTIONS };
  }
  try {
    const raw = storage.getItem(SIMULATION_RAIL_SECTIONS_KEY);
    if (!raw) {
      return { ...DEFAULT_SIMULATION_RAIL_SECTIONS };
    }
    const parsed = JSON.parse(raw) as Partial<SimulationRailSectionOpen>;
    return {
      playerIdentity:
        typeof parsed.playerIdentity === "boolean"
          ? parsed.playerIdentity
          : DEFAULT_SIMULATION_RAIL_SECTIONS.playerIdentity,
      cast:
        typeof parsed.cast === "boolean"
          ? parsed.cast
          : DEFAULT_SIMULATION_RAIL_SECTIONS.cast,
      sessionInstructions:
        typeof parsed.sessionInstructions === "boolean"
          ? parsed.sessionInstructions
          : DEFAULT_SIMULATION_RAIL_SECTIONS.sessionInstructions,
      sceneConfig:
        typeof parsed.sceneConfig === "boolean"
          ? parsed.sceneConfig
          : DEFAULT_SIMULATION_RAIL_SECTIONS.sceneConfig,
      memory:
        typeof parsed.memory === "boolean"
          ? parsed.memory
          : DEFAULT_SIMULATION_RAIL_SECTIONS.memory,
      sceneBrief:
        typeof parsed.sceneBrief === "boolean"
          ? parsed.sceneBrief
          : DEFAULT_SIMULATION_RAIL_SECTIONS.sceneBrief,
    };
  } catch {
    return { ...DEFAULT_SIMULATION_RAIL_SECTIONS };
  }
}

export function writeSimulationRailSections(
  next: SimulationRailSectionOpen,
  storage: Pick<Storage, "setItem"> | null = typeof localStorage !==
  "undefined"
    ? localStorage
    : null,
): void {
  if (!storage) {
    return;
  }
  try {
    storage.setItem(SIMULATION_RAIL_SECTIONS_KEY, JSON.stringify(next));
  } catch {
    // Ignore quota / private-mode failures.
  }
}
