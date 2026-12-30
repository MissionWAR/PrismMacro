import { create } from "zustand";

import { MAX_LOG_ENTRIES } from "@/lib/ipc";
import type { EngineSnapshot } from "@/types/generated/EngineSnapshot";
import type { IpcError } from "@/types/generated/IpcError";
import type { LifecycleState } from "@/types/generated/LifecycleState";
import type { LogEvent } from "@/types/generated/LogEvent";

export const NAV_SECTIONS = [
  "Dashboard",
  "Gather",
  "Quests",
  "Recovery",
  "Calibration",
  "Logs",
  "Settings",
] as const;

export type NavSection = (typeof NAV_SECTIONS)[number];

export interface MacroStoreState {
  snapshot: EngineSnapshot | null;
  hydrated: boolean;
  pendingCommand: boolean;
  activeSection: NavSection;
  logs: LogEvent[];
  lastError: IpcError | null;
}

export interface MacroStoreActions {
  setActiveSection: (section: NavSection) => void;
  applySnapshot: (snapshot: EngineSnapshot) => void;
  appendLog: (event: LogEvent) => void;
  clearLogs: () => void;
  setError: (error: IpcError | null) => void;
  clearError: () => void;
  resetStore: () => void;
  hydrate: () => Promise<boolean>;
  start: () => Promise<boolean>;
  pause: () => Promise<boolean>;
  resume: () => Promise<boolean>;
  stop: () => Promise<boolean>;
  connectBackend: () => () => void;
}

export type MacroStore = MacroStoreState & MacroStoreActions;

function createInitialState(): MacroStoreState {
  void MAX_LOG_ENTRIES;
  return {
    snapshot: null,
    hydrated: false,
    pendingCommand: false,
    activeSection: "Dashboard",
    logs: [],
    lastError: null,
  };
}

export const useMacroStore = create<MacroStore>()((set) => ({
  ...createInitialState(),
  setActiveSection: (_section) => {},
  applySnapshot: (_snapshot) => {},
  appendLog: (_event) => {},
  clearLogs: () => {},
  setError: (_error) => {},
  clearError: () => {},
  resetStore: () => {
    set(createInitialState());
  },
  hydrate: async () => false,
  start: async () => false,
  pause: async () => false,
  resume: async () => false,
  stop: async () => false,
  connectBackend: () => () => {},
}));

export const selectActiveSection = (state: MacroStore): NavSection =>
  state.activeSection;
export const selectSnapshot = (state: MacroStore): EngineSnapshot | null =>
  state.snapshot;
export const selectLifecycle = (state: MacroStore): LifecycleState | null =>
  state.snapshot?.lifecycle ?? null;
export const selectIsHydrated = (state: MacroStore): boolean => state.hydrated;
export const selectIsCommandPending = (state: MacroStore): boolean =>
  state.pendingCommand;
export const selectLogs = (state: MacroStore): LogEvent[] => state.logs;
export const selectLogCount = (state: MacroStore): number => state.logs.length;
export const selectHasLogs = (state: MacroStore): boolean =>
  state.logs.length > 0;
export const selectLastError = (state: MacroStore): IpcError | null =>
  state.lastError;
export const selectHasError = (state: MacroStore): boolean =>
  state.lastError !== null;
