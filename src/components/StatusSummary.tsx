import {
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import {
  selectIsHydrated,
  selectSnapshot,
  useMacroStore,
} from "@/store/macroStore";

function padTwo(value: number): string {
  return String(value).padStart(2, "0");
}

function padThree(value: number): string {
  return String(value).padStart(3, "0");
}

export function formatVirtualMs(ms: number): string {
  if (!Number.isFinite(ms) || ms < 0) {
    return "00:00.000";
  }

  const totalMs = Math.floor(ms);
  const milliseconds = totalMs % 1000;
  const totalSeconds = Math.floor(totalMs / 1000);
  const seconds = totalSeconds % 60;
  const totalMinutes = Math.floor(totalSeconds / 60);
  const minutes = totalMinutes % 60;
  const hours = Math.floor(totalMinutes / 60);

  if (hours > 0) {
    return `${padTwo(hours)}:${padTwo(minutes)}:${padTwo(seconds)}.${padThree(milliseconds)}`;
  }

  return `${padTwo(minutes)}:${padTwo(seconds)}.${padThree(milliseconds)}`;
}

export function StatusSummary() {
  const snapshot = useMacroStore(selectSnapshot);
  const hydrated = useMacroStore(selectIsHydrated);

  const lifecycleLabel = !hydrated
    ? "Connecting…"
    : (snapshot?.lifecycle ?? "Idle");
  const phaseLabel = !hydrated ? "Connecting…" : (snapshot?.phase ?? "Idle");
  const virtualTimeLabel = !hydrated
    ? "00:00.000"
    : formatVirtualMs(snapshot?.virtualMs ?? 0);
  const tickCountLabel = !hydrated ? "0" : String(snapshot?.tickCount ?? 0);

  return (
    <Card className="shrink-0">
      <CardHeader>
        <CardTitle className="text-[18px] font-semibold leading-[1.22] text-balance">
          Engine Snapshot
        </CardTitle>
        <CardDescription>
          Live backend telemetry streamed over{" "}
          <span translate="no">prism://snapshot</span>
        </CardDescription>
      </CardHeader>
      <CardContent>
        <div className="grid grid-cols-2 gap-4 lg:grid-cols-4">
          <div className="flex min-w-0 flex-col gap-1">
            <span className="text-xs font-semibold leading-[1.33] text-muted-foreground">
              Lifecycle
            </span>
            <span className="truncate text-2xl font-semibold leading-[1.2] tabular-nums">
              {lifecycleLabel}
            </span>
          </div>
          <div className="flex min-w-0 flex-col gap-1">
            <span className="text-xs font-semibold leading-[1.33] text-muted-foreground">
              Phase
            </span>
            <span className="truncate text-2xl font-semibold leading-[1.2] tabular-nums">
              {phaseLabel}
            </span>
          </div>
          <div className="flex min-w-0 flex-col gap-1">
            <span className="text-xs font-semibold leading-[1.33] text-muted-foreground">
              Virtual Time
            </span>
            <span className="truncate font-mono text-2xl font-semibold leading-[1.2] tabular-nums">
              {virtualTimeLabel}
            </span>
          </div>
          <div className="flex min-w-0 flex-col gap-1">
            <span className="text-xs font-semibold leading-[1.33] text-muted-foreground">
              Ticks
            </span>
            <span className="truncate font-mono text-2xl font-semibold leading-[1.2] tabular-nums">
              {tickCountLabel}
            </span>
          </div>
        </div>
      </CardContent>
    </Card>
  );
}
