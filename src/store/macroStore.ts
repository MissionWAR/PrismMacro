import { create } from "zustand";

import {
  MAX_LOG_ENTRIES,
  getSnapshot,
  normalizeIpcError,
  onLog,
  onSnapshot,
  pauseMacro,
  resumeMacro,
  startMacro,
  stopMacro,
  type IpcResult,
  type UnlistenFn,
} from "@/lib/ipc";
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
  return {
    snapshot: null,
    hydrated: false,
    pendingCommand: false,
    activeSection: "Dashboard",
    logs: [],
    lastError: null,
  };
}

function appendLogEntry(logs: LogEvent[], event: LogEvent): LogEvent[] {
  if (logs.length >= MAX_LOG_ENTRIES) {
    return [...logs.slice(logs.length - MAX_LOG_ENTRIES + 1), event];
  }
  return [...logs, event];
}

export const useMacroStore = create<MacroStore>()((set, get) => {
  let inFlightCommands = 0;
  let stateGeneration = 0;

  function applyHydrationResult(
    result: IpcResult<EngineSnapshot>,
    requestGeneration: number,
  ): boolean {
    if (requestGeneration !== stateGeneration) {
      if (!get().hydrated) {
        set({ hydrated: true });
      }
      return result.ok;
    }

    stateGeneration += 1;
    if (result.ok) {
      set({
        snapshot: result.data,
        hydrated: true,
        lastError: null,
      });
      return true;
    }
    set({
      hydrated: true,
      lastError: result.error,
    });
    return false;
  }

  async function runTransportCommand(
    dispatch: () => Promise<IpcResult<EngineSnapshot>>,
    allowConcurrent: boolean,
  ): Promise<boolean> {
    if (!allowConcurrent && get().pendingCommand) {
      return false;
    }

    stateGeneration += 1;
    const commandGeneration = stateGeneration;
    inFlightCommands += 1;
    set({ pendingCommand: true });

    try {
      const result = await dispatch();
      if (commandGeneration !== stateGeneration) {
        // Superseded by a newer command or live prism://snapshot event.
        return result.ok;
      }

      if (result.ok) {
        set({
          snapshot: result.data,
          hydrated: true,
          lastError: null,
        });
        return true;
      }
      set({ lastError: result.error });
      return false;
    } finally {
      inFlightCommands = Math.max(0, inFlightCommands - 1);
      set({ pendingCommand: inFlightCommands > 0 });
    }
  }

  return {
    ...createInitialState(),

    setActiveSection: (section) => {
      set({ activeSection: section });
    },

    applySnapshot: (snapshot) => {
      stateGeneration += 1;
      set({ snapshot, hydrated: true });
    },

    appendLog: (event) => {
      set((state) => ({
        logs: appendLogEntry(state.logs, event),
      }));
    },

    clearLogs: () => {
      set({ logs: [] });
    },

    setError: (error) => {
      set({ lastError: error });
    },

    clearError: () => {
      set({ lastError: null });
    },

    resetStore: () => {
      inFlightCommands = 0;
      stateGeneration = 0;
      set(createInitialState());
    },

    hydrate: async () => {
      const requestGeneration = stateGeneration;
      const result = await getSnapshot();
      return applyHydrationResult(result, requestGeneration);
    },

    start: () => runTransportCommand(startMacro, false),

    pause: () => runTransportCommand(pauseMacro, false),

    resume: () => runTransportCommand(resumeMacro, false),

    // Emergency safety halt (FOUND-02 / RELY-01): never blocked by in-flight commands.
    stop: () => runTransportCommand(stopMacro, true),

    connectBackend: () => {
      let disposed = false;
      const unlisteners: UnlistenFn[] = [];

      const attachListener = (promise: Promise<UnlistenFn>) => {
        void promise
          .then((unlisten) => {
            if (disposed) {
              unlisten();
            } else {
              unlisteners.push(unlisten);
            }
          })
          .catch((err: unknown) => {
            if (!disposed) {
              set({ lastError: normalizeIpcError(err) });
            }
          });
      };

      attachListener(
        onSnapshot((snapshot) => {
          if (!disposed) {
            get().applySnapshot(snapshot);
          }
        }),
      );

      attachListener(
        onLog((event) => {
          if (!disposed) {
            get().appendLog(event);
          }
        }),
      );

      const hydrationGeneration = stateGeneration;
      void getSnapshot().then((result) => {
        if (!disposed) {
          applyHydrationResult(result, hydrationGeneration);
        }
      });

      return () => {
        if (disposed) {
          return;
        }
        disposed = true;
        while (unlisteners.length > 0) {
          const unlisten = unlisteners.pop();
          unlisten?.();
        }
      };
    },
  };
});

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
