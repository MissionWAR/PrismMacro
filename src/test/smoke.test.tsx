import { readFileSync, existsSync } from "node:fs";
import path from "node:path";
import { useEffect, useState } from "react";
import { render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { emit, listen } from "@tauri-apps/api/event";
import { mockIPC } from "@tauri-apps/api/mocks";
import { Play, Terminal } from "lucide-react";

import { Alert, AlertDescription, AlertTitle } from "@/components/ui/alert";
import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import {
  Card,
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
import { Separator } from "@/components/ui/separator";
import { cn } from "@/lib/utils";

interface SmokeSnapshot {
  lifecycle: string;
  tick_count: number;
}

interface SmokeLogEvent {
  level: string;
  message: string;
}

interface SmokeIpcError {
  code: string;
  message: string;
  details: string | null;
}

function SnapshotAndLogHarness() {
  const [snapshot, setSnapshot] = useState<SmokeSnapshot | null>(null);
  const [logs, setLogs] = useState<SmokeLogEvent[]>([]);

  useEffect(() => {
    let active = true;
    const unlisteners: Array<() => void> = [];

    void invoke<SmokeSnapshot>("get_snapshot").then((initial) => {
      if (active) {
        setSnapshot(initial);
      }
    });

    void listen<SmokeSnapshot>("prism://snapshot", (event) => {
      if (active) {
        setSnapshot(event.payload);
      }
    }).then((dispose) => {
      if (active) {
        unlisteners.push(dispose);
      } else {
        dispose();
      }
    });

    void listen<SmokeLogEvent>("prism://log", (event) => {
      if (active) {
        setLogs((prev) => [...prev, event.payload]);
      }
    }).then((dispose) => {
      if (active) {
        unlisteners.push(dispose);
      } else {
        dispose();
      }
    });

    return () => {
      active = false;
      for (const dispose of unlisteners) {
        dispose();
      }
    };
  }, []);

  return (
    <div className="flex flex-col gap-2">
      <span data-testid="lifecycle">{snapshot?.lifecycle ?? "Connecting…"}</span>
      <span data-testid="ticks">{snapshot?.tick_count ?? 0}</span>
      <ul data-testid="logs">
        {logs.map((entry, idx) => (
          <li key={`${entry.level}-${idx}`}>
            {entry.level}: {entry.message}
          </li>
        ))}
      </ul>
    </div>
  );
}

describe("Prism Macro frontend foundation & headless test harness", () => {
  it("merges conditional classes and resolves conflicting Tailwind utilities via cn()", () => {
    const isHidden = false;
    expect(cn("px-2 py-1", isHidden && "hidden", "px-4")).toBe("py-1 px-4");
  });

  it("renders all 7 shadcn/ui Base UI primitives with Base UI render composition and data-icon", () => {
    render(
      <div className="flex flex-col gap-4">
        <div className="flex items-center gap-2">
          <Button>
            <Play data-icon="inline-start" />
            Start Macro
          </Button>
          <Button render={<a href="#docs" />} nativeButton={false}>
            Read Docs
          </Button>
          <Badge variant="secondary">Dry-Run</Badge>
        </div>

        <Separator />

        <Card>
          <CardHeader>
            <CardTitle>Engine Snapshot</CardTitle>
            <CardDescription>Live dry-run telemetry</CardDescription>
          </CardHeader>
          <CardContent>
            <span>Idle</span>
          </CardContent>
        </Card>

        <Alert variant="destructive">
          <AlertTitle>ENGINE_BUSY: Action blocked</AlertTitle>
          <AlertDescription>
            Check that the Prism Macro backend is running, then retry the action.
          </AlertDescription>
        </Alert>

        <ScrollArea className="h-40">
          <Empty>
            <EmptyHeader>
              <EmptyMedia variant="icon">
                <Terminal />
              </EmptyMedia>
              <EmptyTitle>No activity logged yet</EmptyTitle>
              <EmptyDescription>
                Select Start Macro to begin a dry-run session and stream live engine events here.
              </EmptyDescription>
            </EmptyHeader>
          </Empty>
        </ScrollArea>
      </div>,
    );

    const startButton = screen.getByRole("button", { name: "Start Macro" });
    expect(startButton).toBeInTheDocument();
    expect(startButton.querySelector('[data-icon="inline-start"]')).not.toBeNull();

    const docsLink = screen.getByRole("button", { name: "Read Docs" });
    expect(docsLink.tagName).toBe("A");
    expect(docsLink).toHaveAttribute("href", "#docs");

    expect(screen.getByText("Dry-Run")).toBeInTheDocument();
    expect(screen.getByRole("separator")).toBeInTheDocument();
    expect(screen.getByText("Engine Snapshot")).toBeInTheDocument();
    expect(screen.getByText("Live dry-run telemetry")).toBeInTheDocument();

    const alert = screen.getByRole("alert");
    expect(alert).toHaveTextContent("ENGINE_BUSY: Action blocked");
    expect(alert).toHaveTextContent(
      "Check that the Prism Macro backend is running, then retry the action.",
    );

    expect(screen.getByText("No activity logged yet")).toBeInTheDocument();
    expect(
      screen.getByText(
        "Select Start Macro to begin a dry-run session and stream live engine events here.",
      ),
    ).toBeInTheDocument();
  });

  it("provides cryptographic bytes via the jsdom window.crypto.getRandomValues shim", () => {
    const bytes = new Uint8Array(16);
    const result = window.crypto.getRandomValues(bytes);

    expect(result).toBe(bytes);
    expect(bytes.some((byte) => byte !== 0)).toBe(true);
  });

  it("mocks Tauri invoke responses, structured IpcError rejections, and prism:// event streams", async () => {
    const expectedError: SmokeIpcError = {
      code: "PROFILE_NOT_FOUND",
      message: "Profile does not exist",
      details: "missing.toml",
    };

    mockIPC(
      (cmd) => {
        if (cmd === "get_snapshot") {
          return { lifecycle: "Idle", tick_count: 0 } satisfies SmokeSnapshot;
        }
        if (cmd === "load_profile") {
          return Promise.reject(expectedError);
        }
        return null;
      },
      { shouldMockEvents: true },
    );

    render(<SnapshotAndLogHarness />);

    await waitFor(() => {
      expect(screen.getByTestId("lifecycle")).toHaveTextContent("Idle");
      expect(screen.getByTestId("ticks")).toHaveTextContent("0");
    });

    await expect(invoke("load_profile", { name: "missing" })).rejects.toEqual(
      expectedError,
    );

    await emit<SmokeSnapshot>("prism://snapshot", {
      lifecycle: "Running",
      tick_count: 12,
    });
    await emit<SmokeLogEvent>("prism://log", {
      level: "Info",
      message: "Dry-run gather step executed",
    });

    await waitFor(() => {
      expect(screen.getByTestId("lifecycle")).toHaveTextContent("Running");
      expect(screen.getByTestId("ticks")).toHaveTextContent("12");
      expect(screen.getByTestId("logs")).toHaveTextContent(
        "Info: Dry-run gather step executed",
      );
    });
  });

  it("clears Tauri IPC mocks between tests via afterEach clearMocks()", async () => {
    const internals = (
      window as Window & { __TAURI_INTERNALS__?: { invoke?: unknown } }
    ).__TAURI_INTERNALS__;
    expect(internals?.invoke).toBeUndefined();
    await expect(invoke("get_snapshot")).rejects.toThrow();
  });

  it("enforces offline-safe dark theme, OKLCH tokens, and Base UI primitive inventory on disk", () => {
    const repoRoot = process.cwd();
    const indexHtml = readFileSync(path.join(repoRoot, "index.html"), "utf8");
    const indexCss = readFileSync(path.join(repoRoot, "src/index.css"), "utf8");
    const componentsJson = JSON.parse(
      readFileSync(path.join(repoRoot, "components.json"), "utf8"),
    ) as { style: string };

    expect(indexHtml).toContain('class="dark"');
    expect(indexHtml).toContain("color-scheme: dark");
    expect(indexHtml).toContain("#111318");
    expect(indexHtml).not.toMatch(/https?:\/\//i);

    for (const token of [
      "--background",
      "--card",
      "--primary",
      "--destructive",
      "--ring",
      "prefers-reduced-motion",
    ]) {
      expect(indexCss).toContain(token);
    }
    expect(indexCss).not.toMatch(/https?:\/\//i);

    expect(componentsJson.style).toBe("base-nova");

    const requiredPrimitives = [
      "button.tsx",
      "badge.tsx",
      "card.tsx",
      "separator.tsx",
      "scroll-area.tsx",
      "alert.tsx",
      "empty.tsx",
    ];

    for (const primitive of requiredPrimitives) {
      const filePath = path.join(repoRoot, "src/components/ui", primitive);
      expect(existsSync(filePath), `Missing UI primitive: ${primitive}`).toBe(true);
      const source = readFileSync(filePath, "utf8");
      expect(source).not.toContain("@radix-ui/");
    }
  });
});
