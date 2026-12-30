import type { UnlistenFn } from "@tauri-apps/api/event";
import type { AppConfig } from "@/types/generated/AppConfig";
import type { EngineSnapshot } from "@/types/generated/EngineSnapshot";
import type { IpcError } from "@/types/generated/IpcError";
import type { IpcErrorCode } from "@/types/generated/IpcErrorCode";
import type { LogEvent } from "@/types/generated/LogEvent";

export type { UnlistenFn };

export const EVENT_SNAPSHOT = "prism://snapshot" as const;
export const EVENT_LOG = "prism://log" as const;
export const MAX_LOG_ENTRIES = 500 as const;
export const PROFILE_NAME_REGEX = /^[A-Za-z0-9_-]{1,64}$/;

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

export type IpcResult<T> =
  | { ok: true; data: T }
  | { ok: false; error: IpcError };

const NOT_IMPLEMENTED_ERROR: IpcError = {
  code: "UNSUPPORTED_IN_PHASE",
  message: "IPC wrapper not implemented yet.",
  details: null,
};

export function isIpcError(_value: unknown): _value is IpcError {
  return false;
}

export function normalizeIpcError(_err: unknown): IpcError {
  return { ...NOT_IMPLEMENTED_ERROR };
}

export function validateProfileName(_name: string): IpcError | null {
  return null;
}

export async function getSnapshot(): Promise<IpcResult<EngineSnapshot>> {
  return { ok: false, error: { ...NOT_IMPLEMENTED_ERROR } };
}

export async function startMacro(): Promise<IpcResult<EngineSnapshot>> {
  return { ok: false, error: { ...NOT_IMPLEMENTED_ERROR } };
}

export async function pauseMacro(): Promise<IpcResult<EngineSnapshot>> {
  return { ok: false, error: { ...NOT_IMPLEMENTED_ERROR } };
}

export async function resumeMacro(): Promise<IpcResult<EngineSnapshot>> {
  return { ok: false, error: { ...NOT_IMPLEMENTED_ERROR } };
}

export async function stopMacro(): Promise<IpcResult<EngineSnapshot>> {
  return { ok: false, error: { ...NOT_IMPLEMENTED_ERROR } };
}

export async function listProfiles(): Promise<IpcResult<string[]>> {
  return { ok: false, error: { ...NOT_IMPLEMENTED_ERROR } };
}

export async function loadProfile(_name: string): Promise<IpcResult<AppConfig>> {
  return { ok: false, error: { ...NOT_IMPLEMENTED_ERROR } };
}

export async function saveProfile(
  _name: string,
  _config: AppConfig,
): Promise<IpcResult<void>> {
  return { ok: false, error: { ...NOT_IMPLEMENTED_ERROR } };
}

export async function onSnapshot(
  _handler: (snapshot: EngineSnapshot) => void,
): Promise<UnlistenFn> {
  return () => {};
}

export async function onLog(
  _handler: (event: LogEvent) => void,
): Promise<UnlistenFn> {
  return () => {};
}
