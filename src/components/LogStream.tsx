import { Terminal } from "lucide-react";

import { formatVirtualMs } from "@/components/StatusSummary";
import { Badge } from "@/components/ui/badge";
import {
  Card,
  CardAction,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
} from "@/components/ui/card";
import {
  Empty,
  EmptyDescription,
  EmptyHeader,
  EmptyMedia,
  EmptyTitle,
} from "@/components/ui/empty";
import { ScrollArea } from "@/components/ui/scroll-area";
import { MAX_LOG_ENTRIES } from "@/lib/ipc";
import { cn } from "@/lib/utils";
import { selectLogs, useMacroStore } from "@/store/macroStore";
import type { LogLevel } from "@/types/generated/LogLevel";

export interface LogStreamProps {
  fullHeight?: boolean;
}

function severityBadgeVariant(
  level: LogLevel,
): "default" | "secondary" | "destructive" | "outline" {
  switch (level) {
    case "Error":
      return "destructive";
    case "Warn":
      return "default";
    case "Info":
      return "secondary";
    case "Debug":
    case "Trace":
      return "outline";
  }
}

export function LogStream({ fullHeight = false }: LogStreamProps) {
  const logs = useMacroStore(selectLogs);

  return (
    <Card
      className={cn(
        "flex min-h-0 flex-col",
        fullHeight ? "flex-1" : "shrink-0",
      )}
    >
      <CardHeader>
        <CardTitle className="text-[18px] font-semibold leading-[1.22] text-balance">
          Live Log Stream
        </CardTitle>
        <CardDescription>
          Capped ring buffer streamed over{" "}
          <span translate="no">prism://log</span>
        </CardDescription>
        <CardAction>
          <span className="shrink-0 font-mono text-xs font-semibold leading-[1.33] tabular-nums text-muted-foreground">
            {logs.length} / {MAX_LOG_ENTRIES}
          </span>
        </CardAction>
      </CardHeader>
      <CardContent className="flex min-h-0 flex-1 flex-col">
        <div
          className={cn(
            "flex min-h-0 flex-1 flex-col overflow-hidden rounded-md border border-border bg-background",
            fullHeight ? "min-h-64" : "h-64",
          )}
        >
          {logs.length === 0 ? (
            <Empty className="py-12">
              <EmptyHeader>
                <EmptyMedia variant="icon">
                  <Terminal aria-hidden="true" />
                </EmptyMedia>
                <EmptyTitle>No activity logged yet</EmptyTitle>
                <EmptyDescription>
                  Select Start Macro to begin a dry-run session and stream live
                  engine events here.
                </EmptyDescription>
              </EmptyHeader>
            </Empty>
          ) : (
            <ScrollArea className="h-full w-full">
              <ul
                aria-label="Live log entries"
                className="flex flex-col gap-1 p-3 font-mono text-sm leading-[1.5]"
              >
                {logs.map((entry, index) => (
                  <li
                    key={`${entry.timestampMs}-${entry.level}-${entry.target}-${index}`}
                    className="flex min-w-0 items-start gap-2"
                  >
                    <span className="shrink-0 text-xs leading-[1.5] tabular-nums text-muted-foreground">
                      {formatVirtualMs(entry.timestampMs)}
                    </span>
                    <Badge
                      variant={severityBadgeVariant(entry.level)}
                      className="shrink-0 text-xs font-semibold"
                    >
                      {entry.level}
                    </Badge>
                    <span className="max-w-40 shrink-0 truncate text-xs leading-[1.5] text-muted-foreground">
                      {entry.target}
                    </span>
                    <span className="min-w-0 flex-1 break-words text-foreground">
                      {entry.message}
                    </span>
                  </li>
                ))}
              </ul>
            </ScrollArea>
          )}
        </div>
      </CardContent>
    </Card>
  );
}
