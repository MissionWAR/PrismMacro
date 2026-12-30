import { readFileSync, readdirSync } from "node:fs";
import path from "node:path";
import { emit } from "@tauri-apps/api/event";
import { mockIPC } from "@tauri-apps/api/mocks";
import { act, renderHook } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";

import {
  EVENT_LOG,
  EVENT_SNAPSHOT,
  IPC_ERROR_CODES,
  MAX_LOG_ENTRIES,
  PROFILE_NAME_REGEX,
  getSnapshot,
  isIpcError,
  listProfiles,
  loadProfile,
  normalizeIpcError,
  onLog,
  onSnapshot,
  pauseMacro,
  resumeMacro,
  saveProfile,
  startMacro,
  stopMacro,
  validateProfileName,
} from "@/lib/ipc";
import {
  NAV_SECTIONS,
  selectActiveSection,
  selectHasError,
  selectHasLogs,
  selectIsCommandPending,
  selectIsHydrated,
  selectLastError,
  selectLifecycle,
  selectLogCount,
  selectLogs,
  selectSnapshot,
  useMacroStore,
} from "@/store/macroStore";
import type { AppConfig } from "@/types/generated/AppConfig";
import type { EngineSnapshot } from "@/types/generated/EngineSnapshot";
import type { IpcError } from "@/types/generated/IpcError";
import type { LogEvent } from "@/types/generated/LogEvent";

function makeSnapshot(overrides: Partial<EngineSnapshot> = {}): EngineSnapshot {
  return {
    lifecycle: "Idle",
    phase: "Idle",
    runMode: "DryRun",
    dryRun: true,
    virtualMs: 0,
    tickCount: 0,
    heldKeyCount: 0,
    activeProfile: "default",
    activeStrategyId: "stub-gather-v1",
    ...overrides,
  };
}

function makeLogEvent(overrides: Partial<LogEvent> = {}): LogEvent {
  return {
    timestampMs: 1000,
    level: "Info",
    target: "prism_core::engine",
    message: "Dry-run tick executed",
    ...overrides,
  };
}

function makeAppConfig(overrides: Partial<AppConfig> = {}): AppConfig {
  return {
    schemaVersion: 1,
    profileName: "default",
    baseMovespeed: 28,
    hiveSlot: 3,
    gatherStrategyId: "stub-gather-v1",
    autoPauseOnFocusLoss: true,
    maxLogEntries: 500,
    ...overrides,
  };
}

describe("src/lib/ipc typed IPC wrapper", () => {
  it("exports locked protocol constants and dispatches all 8 snake_case Tauri commands", async () => {
    expect(EVENT_SNAPSHOT).toBe("prism://snapshot");
    expect(EVENT_LOG).toBe("prism://log");
    expect(MAX_LOG_ENTRIES).toBe(500);
    expect(PROFILE_NAME_REGEX.test("default_1-a")).toBe(true);
    expect(IPC_ERROR_CODES.size).toBe(8);

    const sampleConfig = makeAppConfig();
    const idleSnap = makeSnapshot({ lifecycle: "Idle", tickCount: 0 });
    const runningSnap = makeSnapshot({
      lifecycle: "Running",
      phase: "Gathering",
      virtualMs: 500,
      tickCount: 1,
    });
    const pausedSnap = makeSnapshot({
      lifecycle: "Paused",
      phase: "Gathering",
      virtualMs: 1000,
      tickCount: 2,
    });
    const resumedSnap = makeSnapshot({
      lifecycle: "Running",
      phase: "Gathering",
      virtualMs: 1500,
      tickCount: 3,
    });
    const stoppedSnap = makeSnapshot({
      lifecycle: "Idle",
      phase: "Idle",
      virtualMs: 1500,
      tickCount: 3,
    });

    const recordedCalls: Array<{ cmd: string; args: unknown }> = [];

    mockIPC(
      (cmd, args) => {
        recordedCalls.push({ cmd, args });
        switch (cmd) {
          case "get_snapshot":
            return idleSnap;
          case "start_macro":
            return runningSnap;
          case "pause_macro":
            return pausedSnap;
          case "resume_macro":
            return resumedSnap;
          case "stop_macro":
            return stoppedSnap;
          case "list_profiles":
            return ["default", "blue-hive"];
          case "load_profile":
            return sampleConfig;
          case "save_profile":
            return null;
          default:
            throw new Error(`Unexpected command: ${cmd}`);
        }
      },
      { shouldMockEvents: true },
    );

    const r1 = await getSnapshot();
    const r2 = await startMacro();
    const r3 = await pauseMacro();
    const r4 = await resumeMacro();
    const r5 = await stopMacro();
    const r6 = await listProfiles();
    const r7 = await loadProfile("default");
    const r8 = await saveProfile("default", sampleConfig);

    expect(r1).toEqual({ ok: true, data: idleSnap });
    expect(r2).toEqual({ ok: true, data: runningSnap });
    expect(r3).toEqual({ ok: true, data: pausedSnap });
    expect(r4).toEqual({ ok: true, data: resumedSnap });
    expect(r5).toEqual({ ok: true, data: stoppedSnap });
    expect(r6).toEqual({ ok: true, data: ["default", "blue-hive"] });
    expect(r7).toEqual({ ok: true, data: sampleConfig });
    expect(r8).toEqual({ ok: true, data: undefined });

    expect(recordedCalls.map((c) => c.cmd)).toEqual([
      "get_snapshot",
      "start_macro",
      "pause_macro",
      "resume_macro",
      "stop_macro",
      "list_profiles",
      "load_profile",
      "save_profile",
    ]);
    expect(recordedCalls[6]?.args).toEqual({ name: "default" });
    expect(recordedCalls[7]?.args).toEqual({
      name: "default",
      config: sampleConfig,
    });
  });

  it("normalizes structured IpcError objects and JSON-serialized IpcError strings", async () => {
    const structuredError: IpcError = {
      code: "INVALID_STATE",
      message: "Macro is already running.",
      details: "lifecycle=Running",
    };

    expect(isIpcError(structuredError)).toBe(true);
    expect(
      isIpcError({ code: "INVALID_STATE", message: "Already running" }),
    ).toBe(true);
    expect(isIpcError({ code: "BOGUS", message: "Nope" })).toBe(false);

    mockIPC(
      (cmd) => {
        if (cmd === "start_macro") {
          return Promise.reject(structuredError);
        }
        if (cmd === "pause_macro") {
          return Promise.reject(
            JSON.stringify({
              code: "INVALID_STATE",
              message: "Cannot pause while idle.",
            }),
          );
        }
        return null;
      },
      { shouldMockEvents: true },
    );

    const objResult = await startMacro();
    expect(objResult).toEqual({
      ok: false,
      error: {
        code: "INVALID_STATE",
        message: "Macro is already running.",
        details: "lifecycle=Running",
      },
    });

    const jsonResult = await pauseMacro();
    expect(jsonResult).toEqual({
      ok: false,
      error: {
        code: "INVALID_STATE",
        message: "Cannot pause while idle.",
        details: null,
      },
    });
  });

  it("sanitizes unknown, spoofed, missing-runtime, and nullish rejections into safe IpcError envelopes", async () => {
    const spoofed = normalizeIpcError({
      code: "UNKNOWN_SPOOF",
      message: "bad actor payload",
    });
    expect(IPC_ERROR_CODES.has(spoofed.code)).toBe(true);
    expect(spoofed.code).toBe("INTERNAL_ERROR");
    expect(spoofed.message).not.toContain("UNKNOWN_SPOOF");

    const withStack = normalizeIpcError(
      new Error("Secret panic\n    at internal.ts:42:9\n    at bridge.ts:11:3"),
    );
    expect(withStack.code).toBe("INTERNAL_ERROR");
    expect(withStack.message).not.toContain("\n");
    expect(withStack.message).not.toContain("internal.ts:42");
    expect(withStack.details).not.toContain("\n");
    expect(withStack.details).not.toContain("internal.ts:42");

    const missingBridge = normalizeIpcError(
      new TypeError(
        "Cannot read properties of undefined (reading 'invoke') on __TAURI_INTERNALS__",
      ),
    );
    expect(missingBridge.code).toBe("BACKEND_UNAVAILABLE");
    expect(missingBridge.message).not.toContain("__TAURI_INTERNALS__");

    const nullish = normalizeIpcError(null);
    expect(nullish.code).toBe("INTERNAL_ERROR");
    expect(nullish.details).toBeNull();

    const undef = normalizeIpcError(undefined);
    expect(undef.code).toBe("INTERNAL_ERROR");
    expect(undef.details).toBeNull();

    mockIPC(
      () => Promise.reject(new Error("boom\n    at leak.ts:99")),
      { shouldMockEvents: true },
    );

    const wrapped = await startMacro();
    expect(wrapped.ok).toBe(false);
    if (!wrapped.ok) {
      expect(IPC_ERROR_CODES.has(wrapped.error.code)).toBe(true);
      expect(wrapped.error.code).toBe("INTERNAL_ERROR");
      expect(wrapped.error.message).not.toContain("leak.ts:99");
      expect(wrapped.error.message).not.toContain("\n");
    }
  });

  it("rejects invalid profile names client-side with INVALID_PROFILE_NAME without invoking Tauri", async () => {
    const invokeSpy = vi.fn(() => makeAppConfig());
    mockIPC(invokeSpy, { shouldMockEvents: true });

    const invalidNames = ["../evil", "bad/name", "", "a\\b", "has space", "a".repeat(65)];

    for (const invalid of invalidNames) {
      const validationError = validateProfileName(invalid);
      expect(validationError).not.toBeNull();
      expect(validationError?.code).toBe("INVALID_PROFILE_NAME");

      const loadRes = await loadProfile(invalid);
      expect(loadRes.ok).toBe(false);
      if (!loadRes.ok) {
        expect(loadRes.error.code).toBe("INVALID_PROFILE_NAME");
      }
    }

    const saveRes = await saveProfile("a\\b", makeAppConfig());
    expect(saveRes.ok).toBe(false);
    if (!saveRes.ok) {
      expect(saveRes.error.code).toBe("INVALID_PROFILE_NAME");
    }

    expect(invokeSpy).not.toHaveBeenCalled();
  });

  it("subscribes to prism://snapshot and prism://log broadcast events and stops delivery after unlisten", async () => {
    mockIPC(() => null, { shouldMockEvents: true });

    const receivedSnapshots: EngineSnapshot[] = [];
    const receivedLogs: LogEvent[] = [];

    const unlistenSnapshot = await onSnapshot((snap) => {
      receivedSnapshots.push(snap);
    });
    const unlistenLog = await onLog((event) => {
      receivedLogs.push(event);
    });

    const firstSnap = makeSnapshot({
      lifecycle: "Running",
      phase: "Gathering",
      virtualMs: 1250,
      tickCount: 5,
    });
    const firstLog = makeLogEvent({
      timestampMs: 1250,
      level: "Warn",
      target: "prism_core::input",
      message: "Focus lost during hold",
    });

    await emit(EVENT_SNAPSHOT, firstSnap);
    await emit(EVENT_LOG, firstLog);

    expect(receivedSnapshots).toEqual([firstSnap]);
    expect(typeof receivedSnapshots[0]?.virtualMs).toBe("number");
    expect(typeof receivedSnapshots[0]?.tickCount).toBe("number");
    expect(receivedLogs).toEqual([firstLog]);
    expect(typeof receivedLogs[0]?.timestampMs).toBe("number");

    unlistenSnapshot();
    unlistenLog();

    await emit(
      EVENT_SNAPSHOT,
      makeSnapshot({ lifecycle: "Paused", virtualMs: 2500, tickCount: 10 }),
    );
    await emit(
      EVENT_LOG,
      makeLogEvent({ timestampMs: 2500, message: "After teardown" }),
    );

    expect(receivedSnapshots).toHaveLength(1);
    expect(receivedLogs).toHaveLength(1);
  });
});

function createDeferred<T>() {
  let resolve!: (value: T | PromiseLike<T>) => void;
  let reject!: (reason?: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

async function flushMicrotasks(rounds = 4): Promise<void> {
  for (let i = 0; i < rounds; i += 1) {
    await Promise.resolve();
  }
}

describe("macroStore Zustand state, ring buffer, and event lifecycle", () => {
  beforeEach(() => {
    useMacroStore.getState().resetStore();
  });

  it("initializes default state, exposes all 7 NAV_SECTIONS, and updates activeSection cleanly", () => {
    const state = useMacroStore.getState();

    expect(NAV_SECTIONS).toEqual([
      "Dashboard",
      "Gather",
      "Quests",
      "Recovery",
      "Calibration",
      "Logs",
      "Settings",
    ]);
    expect(selectSnapshot(state)).toBeNull();
    expect(selectLifecycle(state)).toBeNull();
    expect(selectIsHydrated(state)).toBe(false);
    expect(selectIsCommandPending(state)).toBe(false);
    expect(selectActiveSection(state)).toBe("Dashboard");
    expect(selectLogs(state)).toEqual([]);
    expect(selectLogCount(state)).toBe(0);
    expect(selectHasLogs(state)).toBe(false);
    expect(selectLastError(state)).toBeNull();
    expect(selectHasError(state)).toBe(false);

    const existingLogsRef = state.logs;
    state.setActiveSection("Logs");

    const updated = useMacroStore.getState();
    expect(selectActiveSection(updated)).toBe("Logs");
    expect(updated.snapshot).toBeNull();
    expect(updated.logs).toBe(existingLogsRef);
  });

  it("hydrates snapshot on success, records sanitized IpcError on failure without deadlocking, and clears errors", async () => {
    const initialSnap = makeSnapshot({
      lifecycle: "Idle",
      phase: "Idle",
      virtualMs: 250,
      tickCount: 1,
    });

    mockIPC(
      (cmd) => {
        if (cmd === "get_snapshot") {
          return initialSnap;
        }
        return null;
      },
      { shouldMockEvents: true },
    );

    useMacroStore.getState().setError({
      code: "INTERNAL_ERROR",
      message: "Stale error",
      details: null,
    });

    const ok = await useMacroStore.getState().hydrate();
    expect(ok).toBe(true);
    expect(useMacroStore.getState().snapshot).toEqual(initialSnap);
    expect(useMacroStore.getState().hydrated).toBe(true);
    expect(useMacroStore.getState().lastError).toBeNull();

    useMacroStore.getState().resetStore();

    const ipcFailure: IpcError = {
      code: "BACKEND_UNAVAILABLE",
      message: "Supervisor is offline.",
      details: "socket closed",
    };

    mockIPC(
      (cmd) => {
        if (cmd === "get_snapshot") {
          return Promise.reject(ipcFailure);
        }
        return null;
      },
      { shouldMockEvents: true },
    );

    const failed = await useMacroStore.getState().hydrate();
    expect(failed).toBe(false);
    expect(useMacroStore.getState().hydrated).toBe(true);
    expect(useMacroStore.getState().snapshot).toBeNull();
    expect(useMacroStore.getState().lastError).toEqual(ipcFailure);
    expect(selectHasError(useMacroStore.getState())).toBe(true);

    useMacroStore.getState().clearError();
    expect(useMacroStore.getState().lastError).toBeNull();
    expect(selectHasError(useMacroStore.getState())).toBe(false);
  });

  it("tracks pendingCommand, guards re-entrant non-stop commands, and always dispatches emergency stop immediately", async () => {
    const deferredStart = createDeferred<EngineSnapshot>();
    const deferredStop = createDeferred<EngineSnapshot>();
    const dispatched: string[] = [];

    const runningSnap = makeSnapshot({
      lifecycle: "Running",
      phase: "Gathering",
      virtualMs: 500,
      tickCount: 2,
    });
    const pausedSnap = makeSnapshot({
      lifecycle: "Paused",
      phase: "Gathering",
      virtualMs: 750,
      tickCount: 3,
    });
    const stoppedSnap = makeSnapshot({
      lifecycle: "Idle",
      phase: "Idle",
      virtualMs: 750,
      tickCount: 3,
    });

    mockIPC(
      (cmd) => {
        dispatched.push(cmd);
        switch (cmd) {
          case "start_macro":
            return deferredStart.promise;
          case "stop_macro":
            return deferredStop.promise;
          case "pause_macro":
            return pausedSnap;
          case "resume_macro":
            return Promise.reject({
              code: "INVALID_STATE",
              message: "Cannot resume after stop.",
              details: null,
            } satisfies IpcError);
          default:
            return null;
        }
      },
      { shouldMockEvents: true },
    );

    const startPromise = useMacroStore.getState().start();
    expect(useMacroStore.getState().pendingCommand).toBe(true);

    // Re-entrant non-emergency commands are ignored while pendingCommand === true
    const ignoredPause = await useMacroStore.getState().pause();
    expect(ignoredPause).toBe(false);
    expect(dispatched).toEqual(["start_macro"]);

    // Emergency stop() MUST always dispatch even while start() is still in flight
    const stopPromise = useMacroStore.getState().stop();
    expect(dispatched).toEqual(["start_macro", "stop_macro"]);
    expect(useMacroStore.getState().pendingCommand).toBe(true);

    // Resolving start while stop is still pending must keep pendingCommand === true
    deferredStart.resolve(runningSnap);
    expect(await startPromise).toBe(true);
    expect(useMacroStore.getState().pendingCommand).toBe(true);

    deferredStop.resolve(stoppedSnap);
    expect(await stopPromise).toBe(true);
    expect(useMacroStore.getState().pendingCommand).toBe(false);
    expect(useMacroStore.getState().snapshot).toEqual(stoppedSnap);
    expect(useMacroStore.getState().lastError).toBeNull();

    // Pause succeeds once idle
    expect(await useMacroStore.getState().pause()).toBe(true);
    expect(useMacroStore.getState().snapshot).toEqual(pausedSnap);

    // Resume failure stores sanitized IpcError and clears pendingCommand in finally
    expect(await useMacroStore.getState().resume()).toBe(false);
    expect(useMacroStore.getState().pendingCommand).toBe(false);
    expect(useMacroStore.getState().lastError).toEqual({
      code: "INVALID_STATE",
      message: "Cannot resume after stop.",
      details: null,
    });
  });

  it("caps live logs strictly at MAX_LOG_ENTRIES (500) with immutable FIFO eviction", async () => {
    mockIPC(
      (cmd) => {
        if (cmd === "get_snapshot") {
          return makeSnapshot();
        }
        return null;
      },
      { shouldMockEvents: true },
    );

    const disconnect = useMacroStore.getState().connectBackend();
    await flushMicrotasks();

    let previousRef = useMacroStore.getState().logs;
    const totalEvents = MAX_LOG_ENTRIES + 25;

    for (let i = 0; i < totalEvents; i += 1) {
      await emit(
        EVENT_LOG,
        makeLogEvent({
          timestampMs: i * 10,
          message: `log-${i}`,
        }),
      );
      const nextRef = useMacroStore.getState().logs;
      expect(nextRef).not.toBe(previousRef);
      previousRef = nextRef;
    }

    const logs = useMacroStore.getState().logs;
    expect(logs).toHaveLength(MAX_LOG_ENTRIES);
    expect(logs[0]?.message).toBe("log-25");
    expect(logs[logs.length - 1]?.message).toBe(`log-${totalEvents - 1}`);
    expect(selectLogCount(useMacroStore.getState())).toBe(500);
    expect(selectHasLogs(useMacroStore.getState())).toBe(true);

    useMacroStore.getState().clearLogs();
    expect(useMacroStore.getState().logs).toEqual([]);
    expect(selectHasLogs(useMacroStore.getState())).toBe(false);

    disconnect();
  });

  it("streams live snapshot/log updates via connectBackend() and prevents React 19 StrictMode listener leaks", async () => {
    const initialSnap = makeSnapshot({ lifecycle: "Idle", tickCount: 0 });
    mockIPC(
      (cmd) => {
        if (cmd === "get_snapshot") {
          return initialSnap;
        }
        return null;
      },
      { shouldMockEvents: true },
    );

    // Simulate React 19 StrictMode immediate mount -> synchronous unmount BEFORE listen() resolves
    const strictDisconnect = useMacroStore.getState().connectBackend();
    strictDisconnect();
    await flushMicrotasks();

    await emit(
      EVENT_SNAPSHOT,
      makeSnapshot({ lifecycle: "Running", virtualMs: 100, tickCount: 1 }),
    );
    await emit(
      EVENT_LOG,
      makeLogEvent({ timestampMs: 100, message: "should-not-leak" }),
    );

    // Neither leaked listener nor late hydration should stomp torn-down store state
    expect(useMacroStore.getState().snapshot).toBeNull();
    expect(useMacroStore.getState().logs).toEqual([]);

    // Now mount cleanly and verify live streaming + clean disconnect
    const disconnect = useMacroStore.getState().connectBackend();
    await flushMicrotasks();

    expect(useMacroStore.getState().hydrated).toBe(true);
    expect(useMacroStore.getState().snapshot).toEqual(initialSnap);

    const liveSnap = makeSnapshot({
      lifecycle: "Running",
      phase: "Gathering",
      virtualMs: 600,
      tickCount: 4,
    });
    const liveLog = makeLogEvent({
      timestampMs: 600,
      message: "live-event",
    });

    await emit(EVENT_SNAPSHOT, liveSnap);
    await emit(EVENT_LOG, liveLog);

    expect(useMacroStore.getState().snapshot).toEqual(liveSnap);
    expect(useMacroStore.getState().logs).toEqual([liveLog]);

    // Disconnect (idempotent) stops all further deliveries
    disconnect();
    disconnect();

    await emit(
      EVENT_SNAPSHOT,
      makeSnapshot({ lifecycle: "Paused", virtualMs: 900, tickCount: 6 }),
    );
    await emit(
      EVENT_LOG,
      makeLogEvent({ timestampMs: 900, message: "after-disconnect" }),
    );

    expect(useMacroStore.getState().snapshot).toEqual(liveSnap);
    expect(useMacroStore.getState().logs).toEqual([liveLog]);
  });
});

function collectSourceFiles(dir: string): string[] {
  const entries = readdirSync(dir, { withFileTypes: true });
  const files: string[] = [];
  for (const entry of entries) {
    const fullPath = path.join(dir, entry.name);
    if (entry.isDirectory()) {
      files.push(...collectSourceFiles(fullPath));
    } else if (entry.isFile() && /\.(ts|tsx)$/.test(entry.name)) {
      files.push(fullPath);
    }
  }
  return files;
}

describe("IPC hardening: selector isolation, payload guards, and static boundary audit", () => {
  beforeEach(() => {
    useMacroStore.getState().resetStore();
  });

  it("isolates atomic and derived selectors with 0 extra re-renders across 10 Hz snapshot ticks", async () => {
    mockIPC(
      (cmd) => {
        if (cmd === "get_snapshot") {
          return makeSnapshot({
            lifecycle: "Running",
            phase: "Gathering",
            virtualMs: 100,
            tickCount: 1,
          });
        }
        return null;
      },
      { shouldMockEvents: true },
    );

    const disconnect = useMacroStore.getState().connectBackend();
    await flushMicrotasks();

    let activeSectionRenders = 0;
    let lifecycleRenders = 0;
    let hasLogsRenders = 0;
    let snapshotRenders = 0;

    const sectionHook = renderHook(() => {
      activeSectionRenders += 1;
      return useMacroStore(selectActiveSection);
    });
    const lifecycleHook = renderHook(() => {
      lifecycleRenders += 1;
      return useMacroStore(selectLifecycle);
    });
    const hasLogsHook = renderHook(() => {
      hasLogsRenders += 1;
      return useMacroStore(selectHasLogs);
    });
    const snapshotHook = renderHook(() => {
      snapshotRenders += 1;
      return useMacroStore(selectSnapshot);
    });

    expect(sectionHook.result.current).toBe("Dashboard");
    expect(lifecycleHook.result.current).toBe("Running");
    expect(hasLogsHook.result.current).toBe(false);
    expect(snapshotHook.result.current?.tickCount).toBe(1);

    const baselineSection = activeSectionRenders;
    const baselineLifecycle = lifecycleRenders;
    const baselineHasLogs = hasLogsRenders;
    const baselineSnapshot = snapshotRenders;

    // Emit ticks 2..10 at 10 Hz intervals while lifecycle stays "Running"
    for (let tick = 2; tick <= 10; tick += 1) {
      await act(async () => {
        await emit(
          EVENT_SNAPSHOT,
          makeSnapshot({
            lifecycle: "Running",
            phase: "Gathering",
            virtualMs: tick * 100,
            tickCount: tick,
          }),
        );
      });
    }

    expect(activeSectionRenders - baselineSection).toBe(0);
    expect(lifecycleRenders - baselineLifecycle).toBe(0);
    expect(hasLogsRenders - baselineHasLogs).toBe(0);
    expect(snapshotRenders - baselineSnapshot).toBe(9);
    expect(snapshotHook.result.current?.tickCount).toBe(10);
    expect(snapshotHook.result.current?.virtualMs).toBe(1000);

    sectionHook.unmount();
    lifecycleHook.unmount();
    hasLogsHook.unmount();
    snapshotHook.unmount();
    disconnect();
  });

  it("drops malformed prism://snapshot and prism://log payloads without throwing or corrupting store state", async () => {
    const validSnap = makeSnapshot({
      lifecycle: "Running",
      phase: "Gathering",
      virtualMs: 500,
      tickCount: 5,
    });
    const validLog = makeLogEvent({
      timestampMs: 500,
      level: "Info",
      message: "Healthy baseline log",
    });

    mockIPC(
      (cmd) => {
        if (cmd === "get_snapshot") {
          return validSnap;
        }
        return null;
      },
      { shouldMockEvents: true },
    );

    const disconnect = useMacroStore.getState().connectBackend();
    await flushMicrotasks();

    await emit(EVENT_LOG, validLog);
    expect(useMacroStore.getState().snapshot).toEqual(validSnap);
    expect(useMacroStore.getState().logs).toEqual([validLog]);

    const malformedSnapshots: unknown[] = [
      null,
      undefined,
      {},
      { lifecycle: "Running", virtualMs: "not-a-number" },
      { ...validSnap, lifecycle: "Exploded" },
      { ...validSnap, phase: "UnknownPhase" },
      { ...validSnap, runMode: "Turbo" },
      { ...validSnap, virtualMs: Number.NaN },
      { ...validSnap, tickCount: Number.POSITIVE_INFINITY },
      { ...validSnap, heldKeyCount: -1 },
      { ...validSnap, dryRun: "yes" },
    ];

    const malformedLogs: unknown[] = [
      null,
      undefined,
      {},
      { timestampMs: 10, level: "INVALID_LEVEL", target: "x", message: "y" },
      { timestampMs: Number.NaN, level: "Info", target: "x", message: "y" },
      { timestampMs: -5, level: "Info", target: "x", message: "y" },
      { timestampMs: 10, level: "Info", target: 123, message: "y" },
      { timestampMs: 10, level: "Info", target: "x", message: null },
    ];

    for (const payload of malformedSnapshots) {
      await emit(EVENT_SNAPSHOT, payload);
    }
    for (const payload of malformedLogs) {
      await emit(EVENT_LOG, payload);
    }

    expect(useMacroStore.getState().snapshot).toEqual(validSnap);
    expect(useMacroStore.getState().logs).toEqual([validLog]);

    disconnect();
  });

  it("enforces static IPC boundary isolation, zero hand-duplicated DTOs, and MAX_LOG_ENTRIES = 500 on disk", () => {
    const repoRoot = process.cwd();
    const ipcPath = path.join(repoRoot, "src/lib/ipc.ts");
    const storePath = path.join(repoRoot, "src/store/macroStore.ts");
    const ipcSource = readFileSync(ipcPath, "utf8");
    const storeSource = readFileSync(storePath, "utf8");

    // (a) Zero @tauri-apps/api imports outside src/lib/ipc.ts (excluding src/test/*)
    expect(storeSource).not.toContain("@tauri-apps/api");
    const nonTestFiles = collectSourceFiles(path.join(repoRoot, "src")).filter(
      (file) => {
        const rel = path.relative(repoRoot, file).replace(/\\/g, "/");
        return !rel.startsWith("src/test/") && rel !== "src/lib/ipc.ts";
      },
    );
    for (const file of nonTestFiles) {
      const content = readFileSync(file, "utf8");
      expect(
        content,
        `Unexpected direct @tauri-apps/api import in ${file}`,
      ).not.toContain("@tauri-apps/api");
    }

    // (b) Broadcast-only listen/emit transport (never emitTo / emit_filter)
    for (const source of [ipcSource, storeSource]) {
      expect(source).not.toContain("emitTo");
      expect(source).not.toContain("emit_filter");
      expect(source).not.toMatch(/\bas\s+any\b|:\s*any\b/);
    }

    // (c) All wire DTOs imported from @/types/generated/* with zero hand-written duplicates
    for (const dto of [
      "EngineSnapshot",
      "IpcError",
      "IpcErrorCode",
      "LogEvent",
      "AppConfig",
    ]) {
      expect(ipcSource).toContain(`@/types/generated/${dto}`);
      expect(ipcSource).not.toMatch(
        new RegExp(`\\b(?:interface|type)\\s+${dto}\\b`),
      );
      expect(storeSource).not.toMatch(
        new RegExp(`\\b(?:interface|type)\\s+${dto}\\b`),
      );
    }

    // (d) Ring buffer cap locked to 500
    expect(MAX_LOG_ENTRIES).toBe(500);
    expect(storeSource).toContain('from "@/lib/ipc"');
    expect(storeSource).toContain("MAX_LOG_ENTRIES");
  });
});
