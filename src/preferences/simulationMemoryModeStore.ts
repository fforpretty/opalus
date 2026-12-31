import type { SimulationGlobalMemoryMode } from "../types/simulation";

export const SIMULATION_SCENE_MEMORY_MODE_STORAGE_KEY =
  "virelai.simulation.sceneMemoryMode";

export const SIMULATION_GLOBAL_MEMORY_MODE_VALUES = [
  "auto",
  "hybrid",
] as const satisfies readonly SimulationGlobalMemoryMode[];

/** Keep in sync with Rust `SimulationGlobalMemoryMode::DEFAULT`. */
export const DEFAULT_SIMULATION_GLOBAL_MEMORY_MODE: SimulationGlobalMemoryMode =
  "hybrid";

let simulationGlobalMemoryMode: SimulationGlobalMemoryMode =
  DEFAULT_SIMULATION_GLOBAL_MEMORY_MODE;
const listeners = new Set<(mode: SimulationGlobalMemoryMode) => void>();

export function isSimulationGlobalMemoryMode(
  value: string,
): value is SimulationGlobalMemoryMode {
  return (SIMULATION_GLOBAL_MEMORY_MODE_VALUES as readonly string[]).includes(
    value,
  );
}

export function getSimulationGlobalMemoryMode(): SimulationGlobalMemoryMode {
  return simulationGlobalMemoryMode;
}

export function setSimulationGlobalMemoryModeState(
  mode: SimulationGlobalMemoryMode,
): void {
  if (simulationGlobalMemoryMode === mode) {
    return;
  }
  simulationGlobalMemoryMode = mode;
  for (const listener of listeners) {
    listener(mode);
  }
}

export function subscribeSimulationGlobalMemoryMode(
  listener: (mode: SimulationGlobalMemoryMode) => void,
): () => void {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

export function readStoredSimulationGlobalMemoryMode(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): SimulationGlobalMemoryMode | null {
  if (!storage) {
    return null;
  }
  try {
    const raw = storage.getItem(SIMULATION_SCENE_MEMORY_MODE_STORAGE_KEY);
    if (raw == null) {
      return null;
    }
    if (isSimulationGlobalMemoryMode(raw)) {
      return raw;
    }
  } catch {
    // ignore
  }
  return null;
}

export function writeStoredSimulationGlobalMemoryMode(
  mode: SimulationGlobalMemoryMode,
  storage: Pick<Storage, "setItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): void {
  if (!storage) {
    return;
  }
  try {
    storage.setItem(SIMULATION_SCENE_MEMORY_MODE_STORAGE_KEY, mode);
  } catch {
    // ignore
  }
}

export function resolveInitialSimulationGlobalMemoryMode(
  storage: Pick<Storage, "getItem"> | null = typeof localStorage !== "undefined"
    ? localStorage
    : null,
): SimulationGlobalMemoryMode {
  return (
    readStoredSimulationGlobalMemoryMode(storage) ??
    DEFAULT_SIMULATION_GLOBAL_MEMORY_MODE
  );
}

export function setAndPersistSimulationGlobalMemoryMode(
  mode: SimulationGlobalMemoryMode,
): void {
  writeStoredSimulationGlobalMemoryMode(mode);
  setSimulationGlobalMemoryModeState(mode);
}

export function bootstrapSimulationGlobalMemoryModePreference(): SimulationGlobalMemoryMode {
  const mode = resolveInitialSimulationGlobalMemoryMode();
  setSimulationGlobalMemoryModeState(mode);
  return mode;
}
