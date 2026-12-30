import { emit } from "@tauri-apps/api/event";
import { mockIPC } from "@tauri-apps/api/mocks";
import { describe, expect, it, vi } from "vitest";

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
