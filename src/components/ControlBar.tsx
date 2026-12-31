import { Pause, Play, Square } from "lucide-react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  selectIsCommandPending,
  selectIsHydrated,
  selectLifecycle,
  useMacroStore,
  type MacroStore,
} from "@/store/macroStore";
import type { LifecycleState } from "@/types/generated/LifecycleState";

const selectDryRun = (state: MacroStore): boolean | null =>
  state.snapshot?.dryRun ?? null;

function lifecycleBadgeVariant(
  hydrated: boolean,
  lifecycle: LifecycleState | null,
): "default" | "secondary" | "destructive" {
  if (!hydrated || lifecycle === null) {
    return "secondary";
  }
  switch (lifecycle) {
    case "Running":
      return "default";
    case "Stopping":
      return "destructive";
    case "Idle":
    case "Paused":
    case "Starting":
      return "secondary";
  }
}

export function ControlBar() {
  const lifecycle = useMacroStore(selectLifecycle);
  const hydrated = useMacroStore(selectIsHydrated);
  const pendingCommand = useMacroStore(selectIsCommandPending);
  const dryRun = useMacroStore(selectDryRun);

  const statusLabel = !hydrated ? "Connecting…" : (lifecycle ?? "Idle");
  const isPaused = hydrated && lifecycle === "Paused";
  const isStopping = hydrated && lifecycle === "Stopping";

  const canStart = hydrated && !pendingCommand && lifecycle === "Idle";
  const canResume = hydrated && !pendingCommand && isPaused;
  const canPause = hydrated && !pendingCommand && lifecycle === "Running";
  // Emergency halt (FOUND-02 / RELY-01): never gated by pendingCommand and never opens a dialog.
  const canStop =
    hydrated &&
    (lifecycle === "Running" ||
      lifecycle === "Paused" ||
      lifecycle === "Starting");

  return (
    <header className="flex h-14 shrink-0 items-center justify-between gap-4 border-b border-border bg-card px-4">
      <div className="flex min-w-0 items-center gap-2">
        <div aria-live="polite" className="flex min-w-0 items-center gap-2">
          <Badge
            variant={lifecycleBadgeVariant(hydrated, lifecycle)}
            className="truncate text-xs font-semibold"
          >
            {statusLabel}
          </Badge>
          {dryRun !== null ? (
            <Badge
              variant="outline"
              className="truncate text-xs font-semibold"
            >
              {dryRun ? "Dry-Run" : "Live"}
            </Badge>
          ) : null}
        </div>
      </div>

      <div className="flex shrink-0 items-center gap-2">
        {isPaused ? (
          <Button
            type="button"
            className="h-9"
            disabled={!canResume}
            onClick={() => {
              void useMacroStore.getState().resume();
            }}
          >
            <Play data-icon="inline-start" aria-hidden="true" />
            Resume Macro
          </Button>
        ) : (
          <Button
            type="button"
            className="h-9"
            disabled={!canStart}
            onClick={() => {
              void useMacroStore.getState().start();
            }}
          >
            <Play data-icon="inline-start" aria-hidden="true" />
            Start Macro
          </Button>
        )}

        <Button
          type="button"
          variant="outline"
          className="h-9"
          disabled={!canPause}
          onClick={() => {
            void useMacroStore.getState().pause();
          }}
        >
          <Pause data-icon="inline-start" aria-hidden="true" />
          Pause Macro
        </Button>

        <Button
          type="button"
          variant="destructive"
          className="h-9"
          disabled={!canStop}
          onClick={() => {
            void useMacroStore.getState().stop();
          }}
        >
          <Square data-icon="inline-start" aria-hidden="true" />
          {isStopping ? "Stopping…" : "Stop Macro"}
        </Button>
      </div>
    </header>
  );
}
