import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { AppConfig } from "@/types/generated/AppConfig";
import type { EngineSnapshot } from "@/types/generated/EngineSnapshot";
import type { GameplayPhase } from "@/types/generated/GameplayPhase";
import type { IpcError } from "@/types/generated/IpcError";
import type { IpcErrorCode } from "@/types/generated/IpcErrorCode";
import type { LifecycleState } from "@/types/generated/LifecycleState";
import type { LogEvent } from "@/types/generated/LogEvent";
import type { LogLevel } from "@/types/generated/LogLevel";
import type { RunMode } from "@/types/generated/RunMode";

export type { UnlistenFn };

export const EVENT_SNAPSHOT = "prism://snapshot" as const;
export const EVENT_LOG = "prism://log" as const;
export const MAX_LOG_ENTRIES = 500 as const;
export const PROFILE_NAME_REGEX = /^[A-Za-z0-9_-]{1,64}$/;

const MAX_ERROR_TEXT_LEN = 512;

export const IPC_ERROR_CODES: ReadonlySet<IpcErrorCode> = new Set<IpcErrorCode>([
  "INVALID_STATE",
  "INVALID_PROFILE_NAME",
  "PROFILE_NOT_FOUND",
  "CONFIG_IO_ERROR",
  "CONFIG_PARSE_ERROR",
  "UNSUPPORTED_IN_PHASE",
  "BACKEND_UNAVAILABLE",
  "INTERNAL_ERROR",
]);

const LIFECYCLE_STATES: ReadonlySet<LifecycleState> = new Set<LifecycleState>([
  "Idle",
  "Starting",
  "Running",
  "Paused",
  "Stopping",
]);

const GAMEPLAY_PHASES: ReadonlySet<GameplayPhase> = new Set<GameplayPhase>([
  "Idle",
  "ClaimingHive",
  "Navigating",
  "Gathering",
  "ReturningToHive",
  "Converting",
  "Recovering",
  "Reconnecting",
]);

const RUN_MODES: ReadonlySet<RunMode> = new Set<RunMode>(["DryRun", "Live"]);

const LOG_LEVELS: ReadonlySet<LogLevel> = new Set<LogLevel>([
  "Trace",
  "Debug",
  "Info",
  "Warn",
  "Error",
]);

const BACKEND_UNAVAILABLE_PATTERN =
  /__TAURI_INTERNALS__|tauri.*internal|backend\s+unavailable|reading\s+['"]?invoke['"]?|invoke\s+is\s+not\s+a\s+function/i;

export type IpcResult<T> =
  | { ok: true; data: T }
  | { ok: false; error: IpcError };

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function isStringInSet<T extends string>(
  value: unknown,
  allowed: ReadonlySet<T>,
): value is T {
  return typeof value === "string" && allowed.has(value as T);
}

function isFiniteNonNegativeNumber(value: unknown): value is number {
  return typeof value === "number" && Number.isFinite(value) && value >= 0;
}

function sanitizeText(raw: string, maxLen = MAX_ERROR_TEXT_LEN): string {
  const collapsed = raw
    .replace(/[\u0000-\u001F\u007F]+/g, " ")
    .replace(/\s+/g, " ")
    .trim();
  return collapsed.length > maxLen ? collapsed.slice(0, maxLen) : collapsed;
}

function sanitizeOptionalFirstLine(raw: string): string | null {
  const firstLine =
    raw
      .split(/\r?\n/)
      .map((line) => line.trim())
      .find((line) => line.length > 0) ?? "";
  const cleaned = sanitizeText(firstLine);
  return cleaned.length > 0 ? cleaned : null;
}

function normalizeOptionalDetails(details: unknown): string | null {
  if (typeof details !== "string") {
    return null;
  }
  const cleaned = sanitizeText(details);
  return cleaned.length > 0 ? cleaned : null;
}

function isIpcErrorCode(value: unknown): value is IpcErrorCode {
  return isStringInSet(value, IPC_ERROR_CODES);
}

export function isIpcError(value: unknown): value is IpcError {
  if (!isRecord(value)) {
    return false;
  }
  if (!isIpcErrorCode(value.code)) {
    return false;
  }
  if (typeof value.message !== "string" || value.message.trim().length === 0) {
    return false;
  }
  return (
    value.details === undefined ||
    value.details === null ||
    typeof value.details === "string"
  );
}

function normalizeStructuredError(err: IpcError): IpcError {
  return {
    code: err.code,
    message: sanitizeText(err.message),
    details: normalizeOptionalDetails(err.details),
  };
}

function classifyRawMessage(raw: string): IpcError {
  const details = sanitizeOptionalFirstLine(raw);
  if (BACKEND_UNAVAILABLE_PATTERN.test(raw)) {
    return {
      code: "BACKEND_UNAVAILABLE",
      message: "The Prism Macro backend is unavailable.",
      details,
    };
  }
  return {
    code: "INTERNAL_ERROR",
    message: "An unexpected backend error occurred.",
    details,
  };
}

export function normalizeIpcError(err: unknown): IpcError {
  if (isIpcError(err)) {
    return normalizeStructuredError(err);
  }

  if (typeof err === "string") {
    const trimmed = err.trim();
    if (trimmed.startsWith("{")) {
      try {
        const parsed: unknown = JSON.parse(trimmed);
        if (isIpcError(parsed)) {
          return normalizeStructuredError(parsed);
        }
      } catch {
        // Fall through to raw string sanitization.
      }
    }
    return classifyRawMessage(err);
  }

  if (err instanceof Error) {
    return classifyRawMessage(err.message);
  }

  if (isRecord(err) && typeof err.message === "string") {
    return classifyRawMessage(err.message);
  }

  return {
    code: "INTERNAL_ERROR",
    message: "An unexpected backend error occurred.",
    details: null,
  };
}

export function validateProfileName(name: string): IpcError | null {
  if (PROFILE_NAME_REGEX.test(name)) {
    return null;
  }
  return {
    code: "INVALID_PROFILE_NAME",
    message:
      "Profile name must be 1 to 64 letters, numbers, hyphens, or underscores.",
    details: null,
  };
}

function isEngineSnapshotPayload(value: unknown): value is EngineSnapshot {
  if (!isRecord(value)) {
    return false;
  }
  return (
    isStringInSet(value.lifecycle, LIFECYCLE_STATES) &&
    isStringInSet(value.phase, GAMEPLAY_PHASES) &&
    isStringInSet(value.runMode, RUN_MODES) &&
    typeof value.dryRun === "boolean" &&
    isFiniteNonNegativeNumber(value.virtualMs) &&
    isFiniteNonNegativeNumber(value.tickCount) &&
    isFiniteNonNegativeNumber(value.heldKeyCount) &&
    typeof value.activeProfile === "string" &&
    typeof value.activeStrategyId === "string"
  );
}

function isLogEventPayload(value: unknown): value is LogEvent {
  if (!isRecord(value)) {
    return false;
  }
  return (
    isFiniteNonNegativeNumber(value.timestampMs) &&
    isStringInSet(value.level, LOG_LEVELS) &&
    typeof value.target === "string" &&
    typeof value.message === "string"
  );
}

async function invokeSafe<T>(
  command: string,
  args?: Record<string, unknown>,
): Promise<IpcResult<T>> {
  try {
    const data =
      args === undefined
        ? await invoke<T>(command)
        : await invoke<T>(command, args);
    return { ok: true, data };
  } catch (err: unknown) {
    return { ok: false, error: normalizeIpcError(err) };
  }
}

export function getSnapshot(): Promise<IpcResult<EngineSnapshot>> {
  return invokeSafe<EngineSnapshot>("get_snapshot");
}

export function startMacro(): Promise<IpcResult<EngineSnapshot>> {
  return invokeSafe<EngineSnapshot>("start_macro");
}

export function pauseMacro(): Promise<IpcResult<EngineSnapshot>> {
  return invokeSafe<EngineSnapshot>("pause_macro");
}

export function resumeMacro(): Promise<IpcResult<EngineSnapshot>> {
  return invokeSafe<EngineSnapshot>("resume_macro");
}

export function stopMacro(): Promise<IpcResult<EngineSnapshot>> {
  return invokeSafe<EngineSnapshot>("stop_macro");
}

export function listProfiles(): Promise<IpcResult<string[]>> {
  return invokeSafe<string[]>("list_profiles");
}

export async function loadProfile(
  name: string,
): Promise<IpcResult<AppConfig>> {
  const validationError = validateProfileName(name);
  if (validationError !== null) {
    return { ok: false, error: validationError };
  }
  return invokeSafe<AppConfig>("load_profile", { name });
}

export async function saveProfile(
  name: string,
  config: AppConfig,
): Promise<IpcResult<void>> {
  const validationError = validateProfileName(name);
  if (validationError !== null) {
    return { ok: false, error: validationError };
  }
  const result = await invokeSafe<unknown>("save_profile", { name, config });
  if (!result.ok) {
    return result;
  }
  return { ok: true, data: undefined };
}

export function onSnapshot(
  handler: (snapshot: EngineSnapshot) => void,
): Promise<UnlistenFn> {
  return listen<unknown>(EVENT_SNAPSHOT, (event) => {
    if (isEngineSnapshotPayload(event.payload)) {
      handler(event.payload);
    }
  });
}

export function onLog(
  handler: (event: LogEvent) => void,
): Promise<UnlistenFn> {
  return listen<unknown>(EVENT_LOG, (event) => {
    if (isLogEventPayload(event.payload)) {
      handler(event.payload);
    }
  });
}
