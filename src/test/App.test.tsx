import { readFileSync } from "node:fs";
import { resolve } from "node:path";
import { Profiler } from "react";
import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { emit } from "@tauri-apps/api/event";
import { mockIPC } from "@tauri-apps/api/mocks";
import { beforeEach, describe, expect, it } from "vitest";

import { App } from "@/App";
import { ControlBar } from "@/components/ControlBar";
import { SidebarNav } from "@/components/SidebarNav";
import { StatusSummary, formatVirtualMs } from "@/components/StatusSummary";
import { EVENT_LOG, EVENT_SNAPSHOT, MAX_LOG_ENTRIES } from "@/lib/ipc";
import { NAV_SECTIONS, useMacroStore } from "@/store/macroStore";
import type { EngineSnapshot } from "@/types/generated/EngineSnapshot";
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
    activeStrategyId: "stub.v1",
    ...overrides,
  };
}

function makeLogEvent(overrides: Partial<LogEvent> = {}): LogEvent {
  return {
    timestampMs: 0,
    level: "Info",
    target: "prism_core::engine",
    message: "Dry-run tick completed",
    ...overrides,
  };
}

interface Deferred<T> {
  promise: Promise<T>;
  resolve: (value: T) => void;
  reject: (reason?: unknown) => void;
}

function createDeferred<T>(): Deferred<T> {
  let resolve!: (value: T) => void;
  let reject!: (reason?: unknown) => void;
  const promise = new Promise<T>((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

describe("Prism Macro desktop shell", () => {
  beforeEach(() => {
    useMacroStore.getState().resetStore();
  });

  it("shows Connecting… while hydrating, then enables Start Macro and navigates all 7 sidebar sections", async () => {
    const user = userEvent.setup();
    const initialSnapshot = createDeferred<EngineSnapshot>();

    mockIPC(
      (cmd) => {
        if (cmd === "get_snapshot") {
          return initialSnapshot.promise;
        }
        return makeSnapshot();
      },
      { shouldMockEvents: true },
    );

    render(<App />);

    const header = screen.getByRole("banner");
    expect(within(header).getByText("Connecting…")).toBeInTheDocument();
    expect(
      within(header).getByRole("button", { name: "Start Macro" }),
    ).toBeDisabled();
    expect(
      within(header).getByRole("button", { name: "Pause Macro" }),
    ).toBeDisabled();
    expect(
      within(header).getByRole("button", { name: "Stop Macro" }),
    ).toBeDisabled();

    await act(async () => {
      initialSnapshot.resolve(
        makeSnapshot({ lifecycle: "Idle", dryRun: true, activeProfile: "default" }),
      );
      await initialSnapshot.promise;
    });

    await waitFor(() => {
      expect(
        within(header).getByRole("button", { name: "Start Macro" }),
      ).toBeEnabled();
    });

    expect(within(header).getByText("Idle")).toBeInTheDocument();
    expect(within(header).getByText("Dry-Run")).toBeInTheDocument();
    expect(
      within(header).getByRole("button", { name: "Pause Macro" }),
    ).toBeDisabled();
    expect(
      within(header).getByRole("button", { name: "Stop Macro" }),
    ).toBeDisabled();
    expect(screen.getByText("Profile: default")).toBeInTheDocument();

    const nav = screen.getByRole("navigation", { name: "Primary navigation" });
    const navButtons = within(nav).getAllByRole("button");
    expect(navButtons.map((btn) => btn.textContent?.trim())).toEqual([
      ...NAV_SECTIONS,
    ]);
    expect(
      within(nav).getByRole("button", { name: "Dashboard" }),
    ).toHaveAttribute("aria-current", "page");

    for (const section of NAV_SECTIONS) {
      const btn = within(nav).getByRole("button", { name: section });
      await user.click(btn);
      expect(btn).toHaveAttribute("aria-current", "page");
      expect(
        screen.getByRole("heading", { level: 1, name: section }),
      ).toBeInTheDocument();
    }
  });

  it("drives Start/Pause/Resume/Stop over mockIPC and dispatches emergency Stop Macro immediately with zero confirmation dialog", async () => {
    const user = userEvent.setup();
    const invoked: string[] = [];
    let pauseDeferred: Deferred<EngineSnapshot> | null = null;
    let pauseCallCount = 0;

    mockIPC(
      (cmd) => {
        invoked.push(cmd);
        switch (cmd) {
          case "get_snapshot":
            return makeSnapshot({ lifecycle: "Idle" });
          case "start_macro":
            return makeSnapshot({ lifecycle: "Running", phase: "Gathering" });
          case "pause_macro":
            pauseCallCount += 1;
            if (pauseCallCount === 2) {
              pauseDeferred = createDeferred<EngineSnapshot>();
              return pauseDeferred.promise;
            }
            return makeSnapshot({ lifecycle: "Paused", phase: "Gathering" });
          case "resume_macro":
            return makeSnapshot({ lifecycle: "Running", phase: "Gathering" });
          case "stop_macro":
            return makeSnapshot({ lifecycle: "Stopping", phase: "Idle" });
          default:
            return null;
        }
      },
      { shouldMockEvents: true },
    );

    render(<App />);

    const header = screen.getByRole("banner");
    await waitFor(() => {
      expect(
        within(header).getByRole("button", { name: "Start Macro" }),
      ).toBeEnabled();
    });

    await user.click(within(header).getByRole("button", { name: "Start Macro" }));
    expect(invoked).toContain("start_macro");

    await act(async () => {
      await emit(
        EVENT_SNAPSHOT,
        makeSnapshot({ lifecycle: "Running", phase: "Gathering", tickCount: 1 }),
      );
    });

    expect(within(header).getByText("Running")).toBeInTheDocument();
    expect(
      within(header).getByRole("button", { name: "Start Macro" }),
    ).toBeDisabled();
    expect(
      within(header).getByRole("button", { name: "Pause Macro" }),
    ).toBeEnabled();
    expect(
      within(header).getByRole("button", { name: "Stop Macro" }),
    ).toBeEnabled();

    await user.click(within(header).getByRole("button", { name: "Pause Macro" }));
    expect(invoked).toContain("pause_macro");

    await act(async () => {
      await emit(
        EVENT_SNAPSHOT,
        makeSnapshot({ lifecycle: "Paused", phase: "Gathering", tickCount: 2 }),
      );
    });

    expect(within(header).getByText("Paused")).toBeInTheDocument();
    expect(
      within(header).getByRole("button", { name: "Resume Macro" }),
    ).toBeEnabled();
    expect(
      within(header).getByRole("button", { name: "Stop Macro" }),
    ).toBeEnabled();

    await user.click(within(header).getByRole("button", { name: "Resume Macro" }));
    expect(invoked).toContain("resume_macro");

    await act(async () => {
      await emit(
        EVENT_SNAPSHOT,
        makeSnapshot({ lifecycle: "Running", phase: "Gathering", tickCount: 3 }),
      );
    });

    // Start an in-flight pause command, then verify emergency Stop Macro still fires immediately with no confirmation dialog.
    await user.click(within(header).getByRole("button", { name: "Pause Macro" }));
    expect(pauseDeferred).not.toBeNull();
    expect(
      within(header).getByRole("button", { name: "Pause Macro" }),
    ).toBeDisabled();
    expect(
      within(header).getByRole("button", { name: "Stop Macro" }),
    ).toBeEnabled();

    await user.click(within(header).getByRole("button", { name: "Stop Macro" }));
    expect(screen.queryByRole("dialog")).not.toBeInTheDocument();
    expect(screen.queryByRole("alertdialog")).not.toBeInTheDocument();
    expect(invoked).toContain("stop_macro");

    await act(async () => {
      pauseDeferred?.resolve(makeSnapshot({ lifecycle: "Stopping" }));
      await emit(
        EVENT_SNAPSHOT,
        makeSnapshot({ lifecycle: "Stopping", phase: "Idle", tickCount: 4 }),
      );
    });

    expect(within(header).getByText("Stopping")).toBeInTheDocument();
    expect(
      within(header).getByRole("button", { name: "Stopping…" }),
    ).toBeDisabled();
    expect(
      within(header).getByRole("button", { name: "Start Macro" }),
    ).toBeDisabled();
    expect(
      within(header).getByRole("button", { name: "Pause Macro" }),
    ).toBeDisabled();

    await act(async () => {
      await emit(
        EVENT_SNAPSHOT,
        makeSnapshot({ lifecycle: "Idle", phase: "Idle", tickCount: 4 }),
      );
    });

    expect(within(header).getByText("Idle")).toBeInTheDocument();
    expect(
      within(header).getByRole("button", { name: "Start Macro" }),
    ).toBeEnabled();
    expect(
      within(header).getByRole("button", { name: "Stop Macro" }),
    ).toBeDisabled();
  });

  it("renders StatusSummary pre-hydration defaults and updates all 4 tabular telemetry cells across 0, 1, and many ticks", async () => {
    expect(formatVirtualMs(-50)).toBe("00:00.000");
    expect(formatVirtualMs(Number.NaN)).toBe("00:00.000");
    expect(formatVirtualMs(0)).toBe("00:00.000");
    expect(formatVirtualMs(1500)).toBe("00:01.500");
    expect(formatVirtualMs(3_661_250)).toBe("01:01:01.250");

    const initialSnapshot = createDeferred<EngineSnapshot>();

    mockIPC(
      (cmd) => {
        if (cmd === "get_snapshot") {
          return initialSnapshot.promise;
        }
        return makeSnapshot();
      },
      { shouldMockEvents: true },
    );

    render(<App />);

    const summaryCard = screen
      .getByText("Engine Snapshot")
      .closest('[data-slot="card"]');
    expect(summaryCard).not.toBeNull();
    const summary = within(summaryCard as HTMLElement);

    expect(summary.getByText("Lifecycle")).toBeInTheDocument();
    expect(summary.getByText("Phase")).toBeInTheDocument();
    expect(summary.getByText("Virtual Time")).toBeInTheDocument();
    expect(summary.getByText("Ticks")).toBeInTheDocument();
    expect(summary.getAllByText("Connecting…")).toHaveLength(2);
    expect(summary.getByText("00:00.000")).toHaveClass("tabular-nums");
    expect(summary.getByText("0")).toHaveClass("tabular-nums");

    await act(async () => {
      initialSnapshot.resolve(
        makeSnapshot({ lifecycle: "Idle", phase: "Idle", virtualMs: 0, tickCount: 0 }),
      );
      await initialSnapshot.promise;
    });

    await waitFor(() => {
      expect(summary.getAllByText("Idle")).toHaveLength(2);
    });
    expect(summary.getByText("00:00.000")).toBeInTheDocument();
    expect(summary.getByText("0")).toBeInTheDocument();

    // 1 tick with empty log stream (partial state)
    await act(async () => {
      await emit(
        EVENT_SNAPSHOT,
        makeSnapshot({
          lifecycle: "Running",
          phase: "Gathering",
          virtualMs: 1500,
          tickCount: 1,
        }),
      );
    });

    expect(summary.getByText("Running")).toBeInTheDocument();
    expect(summary.getByText("Gathering")).toBeInTheDocument();
    expect(summary.getByText("00:01.500")).toHaveClass("tabular-nums");
    expect(summary.getByText("1")).toHaveClass("tabular-nums");

    // Many ticks (>= 1 hour virtual time)
    await act(async () => {
      await emit(
        EVENT_SNAPSHOT,
        makeSnapshot({
          lifecycle: "Running",
          phase: "Converting",
          virtualMs: 3_661_250,
          tickCount: 42,
        }),
      );
    });

    expect(summary.getByText("Converting")).toBeInTheDocument();
    expect(summary.getByText("01:01:01.250")).toHaveClass("tabular-nums");
    expect(summary.getByText("42")).toHaveClass("tabular-nums");
  });

  it("renders LogStream Empty at 0 entries, single formatted row at 1, and enforces 500-entry FIFO ring-buffer cap on overflow", async () => {
    mockIPC(
      (cmd) => (cmd === "get_snapshot" ? makeSnapshot() : null),
      { shouldMockEvents: true },
    );

    render(<App />);

    await waitFor(() => {
      expect(screen.getByText(`0 / ${MAX_LOG_ENTRIES}`)).toBeInTheDocument();
    });

    expect(screen.getByText("No activity logged yet")).toBeInTheDocument();
    expect(
      screen.getByText(
        "Select Start Macro to begin a dry-run session and stream live engine events here.",
      ),
    ).toBeInTheDocument();

    // 1 entry
    await act(async () => {
      await emit(
        EVENT_LOG,
        makeLogEvent({
          timestampMs: 1500,
          level: "Warn",
          target: "prism_core::input",
          message: "Log entry #0",
        }),
      );
    });

    expect(screen.queryByText("No activity logged yet")).not.toBeInTheDocument();
    expect(screen.getByText(`1 / ${MAX_LOG_ENTRIES}`)).toHaveClass("tabular-nums");
    const logList = screen.getByRole("list", { name: "Live log entries" });
    expect(within(logList).getAllByRole("listitem")).toHaveLength(1);
    expect(within(logList).getByText("00:01.500")).toHaveClass("tabular-nums");
    const warnBadge = within(logList).getByText("Warn");
    expect(warnBadge).toBeInTheDocument();
    expect(warnBadge).not.toHaveClass("bg-primary");
    expect(within(logList).getByText("prism_core::input")).toBeInTheDocument();
    expect(within(logList).getByText("Log entry #0")).toBeInTheDocument();

    // Overflow: emit 515 additional entries (516 total -> capped at 500, oldest 16 evicted FIFO)
    await act(async () => {
      const emissions: Promise<void>[] = [];
      for (let i = 1; i <= 515; i += 1) {
        emissions.push(
          emit(
            EVENT_LOG,
            makeLogEvent({
              timestampMs: i * 100,
              level: i % 10 === 0 ? "Error" : "Info",
              target: "prism_core::sim",
              message: `Log entry #${i}`,
            }),
          ),
        );
      }
      await Promise.all(emissions);
    });

    expect(
      screen.getByText(`${MAX_LOG_ENTRIES} / ${MAX_LOG_ENTRIES}`),
    ).toBeInTheDocument();
    const updatedList = screen.getByRole("list", { name: "Live log entries" });
    const rows = within(updatedList).getAllByRole("listitem");
    expect(rows).toHaveLength(MAX_LOG_ENTRIES);
    expect(within(updatedList).queryByText("Log entry #0")).not.toBeInTheDocument();
    expect(within(updatedList).queryByText("Log entry #15")).not.toBeInTheDocument();
    expect(within(updatedList).getByText("Log entry #16")).toBeInTheDocument();
    expect(within(updatedList).getByText("Log entry #515")).toBeInTheDocument();
  });

  it("expands LogStream on the Logs section without StatusSummary and renders malicious HTML payloads as inert text", async () => {
    const user = userEvent.setup();

    mockIPC(
      (cmd) => (cmd === "get_snapshot" ? makeSnapshot() : null),
      { shouldMockEvents: true },
    );

    const { container } = render(<App />);

    await waitFor(() => {
      expect(screen.getByText("Engine Snapshot")).toBeInTheDocument();
    });

    const xssPayload = "<img src=x onerror=alert(1)><script>window.__xss=1</script>";
    await act(async () => {
      await emit(
        EVENT_LOG,
        makeLogEvent({
          timestampMs: 2500,
          level: "Error",
          target: "prism_core::parser",
          message: xssPayload,
        }),
      );
    });

    const nav = screen.getByRole("navigation", { name: "Primary navigation" });
    await user.click(within(nav).getByRole("button", { name: "Logs" }));

    expect(
      screen.getByRole("heading", { level: 1, name: "Logs" }),
    ).toBeInTheDocument();
    expect(screen.queryByText("Engine Snapshot")).not.toBeInTheDocument();
    expect(screen.getByText("Live Log Stream")).toBeInTheDocument();
    expect(screen.getByText(`1 / ${MAX_LOG_ENTRIES}`)).toBeInTheDocument();
    expect(screen.getByText(xssPayload)).toBeInTheDocument();

    // T-01-15: zero injected DOM elements from untrusted backend strings
    expect(container.querySelector("img")).toBeNull();
    expect(container.querySelector("script")).toBeNull();
  });

  it("renders IpcErrorAlert with escaped details, accessible dismiss, and omits details when null", async () => {
    const user = userEvent.setup();
    let startAttempts = 0;

    mockIPC(
      (cmd) => {
        if (cmd === "get_snapshot") {
          return makeSnapshot({ lifecycle: "Idle" });
        }
        if (cmd === "start_macro") {
          startAttempts += 1;
          if (startAttempts === 1) {
            return Promise.reject({
              code: "INVALID_STATE",
              message: "Macro is already running.",
              details: "lifecycle=Running <script>x</script>",
            });
          }
          return Promise.reject({
            code: "BACKEND_UNAVAILABLE",
            message: "Backend IPC disconnected.",
            details: null,
          });
        }
        return null;
      },
      { shouldMockEvents: true },
    );

    const { container } = render(<App />);

    const header = screen.getByRole("banner");
    await waitFor(() => {
      expect(
        within(header).getByRole("button", { name: "Start Macro" }),
      ).toBeEnabled();
    });

    await user.click(within(header).getByRole("button", { name: "Start Macro" }));

    const alert = await screen.findByRole("alert");
    expect(alert).toHaveAttribute("aria-live", "polite");
    expect(
      within(alert).getByText("INVALID_STATE: Macro is already running."),
    ).toBeInTheDocument();
    expect(
      within(alert).getByText(
        "Check that the Prism Macro backend is running, then retry the action.",
      ),
    ).toBeInTheDocument();
    const detailsEl = within(alert).getByTestId("ipc-error-details");
    expect(detailsEl).toHaveTextContent("lifecycle=Running <script>x</script>");
    expect(container.querySelector("script")).toBeNull();

    await user.click(
      within(alert).getByRole("button", { name: "Dismiss error alert" }),
    );
    expect(screen.queryByRole("alert")).not.toBeInTheDocument();

    // Subsequent error with details: null omits the details element cleanly
    await user.click(within(header).getByRole("button", { name: "Start Macro" }));
    const secondAlert = await screen.findByRole("alert");
    expect(
      within(secondAlert).getByText(
        "BACKEND_UNAVAILABLE: Backend IPC disconnected.",
      ),
    ).toBeInTheDocument();
    expect(
      within(secondAlert).queryByTestId("ipc-error-details"),
    ).not.toBeInTheDocument();
  });

  it("renders DeferredSectionCard across all 5 deferred Phase 7 sections while keeping ControlBar live", async () => {
    const user = userEvent.setup();
    const invoked: string[] = [];

    mockIPC(
      (cmd) => {
        invoked.push(cmd);
        if (cmd === "get_snapshot") {
          return makeSnapshot({ lifecycle: "Idle" });
        }
        if (cmd === "start_macro") {
          return makeSnapshot({ lifecycle: "Running", phase: "Gathering" });
        }
        return makeSnapshot();
      },
      { shouldMockEvents: true },
    );

    render(<App />);

    const header = screen.getByRole("banner");
    await waitFor(() => {
      expect(
        within(header).getByRole("button", { name: "Start Macro" }),
      ).toBeEnabled();
    });

    const nav = screen.getByRole("navigation", { name: "Primary navigation" });
    const deferredSections = [
      "Gather",
      "Quests",
      "Recovery",
      "Calibration",
      "Settings",
    ] as const;

    for (const section of deferredSections) {
      await user.click(within(nav).getByRole("button", { name: section }));
      expect(
        screen.getByText(`${section} controls are planned for Phase 7`),
      ).toBeInTheDocument();
      expect(
        screen.getByText(
          "This workspace shell verifies navigation and live IPC status. Return to Dashboard or Logs to run and inspect dry-run sessions.",
        ),
      ).toBeInTheDocument();
    }

    // Top transport bar remains live on deferred sections
    await user.click(within(header).getByRole("button", { name: "Start Macro" }));
    expect(invoked).toContain("start_macro");

    await user.click(
      screen.getByRole("button", { name: "Return to Dashboard" }),
    );
    expect(
      screen.getByRole("heading", { level: 1, name: "Dashboard" }),
    ).toBeInTheDocument();
    expect(screen.getByText("Engine Snapshot")).toBeInTheDocument();

    // Also verify quick navigation to Logs
    await user.click(within(nav).getByRole("button", { name: "Gather" }));
    await user.click(screen.getByRole("button", { name: "Open Logs" }));
    expect(
      screen.getByRole("heading", { level: 1, name: "Logs" }),
    ).toBeInTheDocument();
    expect(screen.getByText("Live Log Stream")).toBeInTheDocument();
  });

  it("handles long unspaced strings cleanly with min-w-0, truncate, break-words, and root overflow-x-hidden", async () => {
    const longProfile = "p".repeat(64);
    const longTarget = "prism_core::" + "segment_".repeat(36);
    const longMessage = "M".repeat(300);
    const longDetails = "D".repeat(300);

    mockIPC(
      (cmd) =>
        cmd === "get_snapshot"
          ? makeSnapshot({ lifecycle: "Running", activeProfile: longProfile })
          : null,
      { shouldMockEvents: true },
    );

    const { container } = render(<App />);

    await waitFor(() => {
      expect(screen.getByText(`Profile: ${longProfile}`)).toBeInTheDocument();
    });

    const shellRoot = container.firstElementChild;
    expect(shellRoot).not.toBeNull();
    expect(shellRoot).toHaveClass("overflow-x-hidden");

    const profileEl = screen.getByText(`Profile: ${longProfile}`);
    expect(profileEl).toHaveClass("truncate", "min-w-0");

    await act(async () => {
      await emit(
        EVENT_LOG,
        makeLogEvent({
          timestampMs: 500,
          level: "Info",
          target: longTarget,
          message: longMessage,
        }),
      );
      useMacroStore.getState().setError({
        code: "INTERNAL_ERROR",
        message: "Long error payload",
        details: longDetails,
      });
    });

    const targetEl = screen.getByText(longTarget);
    expect(targetEl).toHaveClass("truncate");

    const messageEl = screen.getByText(longMessage);
    expect(messageEl).toHaveClass("min-w-0", "break-words");

    const detailsEl = screen.getByTestId("ipc-error-details");
    expect(detailsEl).toHaveTextContent(longDetails);
    expect(detailsEl).toHaveClass("break-words");

    // 4-column telemetry grid stays intact
    const summaryCard = screen
      .getByText("Engine Snapshot")
      .closest('[data-slot="card"]');
    expect(summaryCard).not.toBeNull();
    expect(
      within(summaryCard as HTMLElement).getByText("Lifecycle"),
    ).toBeInTheDocument();
    expect(
      within(summaryCard as HTMLElement).getByText("Phase"),
    ).toBeInTheDocument();
    expect(
      within(summaryCard as HTMLElement).getByText("Virtual Time"),
    ).toBeInTheDocument();
    expect(
      within(summaryCard as HTMLElement).getByText("Ticks"),
    ).toBeInTheDocument();
  });

  it("isolates SidebarNav and ControlBar with 0 extra re-renders across 10 Hz prism://snapshot ticks", async () => {
    let sidebarRenders = 0;
    let controlBarRenders = 0;
    let summaryRenders = 0;

    mockIPC(
      (cmd) =>
        cmd === "get_snapshot"
          ? makeSnapshot({
              lifecycle: "Running",
              phase: "Gathering",
              dryRun: true,
              activeProfile: "default",
              virtualMs: 100,
              tickCount: 1,
            })
          : null,
      { shouldMockEvents: true },
    );

    const disconnect = useMacroStore.getState().connectBackend();
    try {
      render(
        <div>
          <Profiler
            id="sidebar"
            onRender={() => {
              sidebarRenders += 1;
            }}
          >
            <SidebarNav />
          </Profiler>
          <Profiler
            id="control-bar"
            onRender={() => {
              controlBarRenders += 1;
            }}
          >
            <ControlBar />
          </Profiler>
          <Profiler
            id="status-summary"
            onRender={() => {
              summaryRenders += 1;
            }}
          >
            <StatusSummary />
          </Profiler>
        </div>,
      );

      await waitFor(() => {
        expect(screen.getByText("00:00.100")).toBeInTheDocument();
      });

      // Emit tick 1 to confirm steady-state baseline, then reset counters for ticks 2..10
      await act(async () => {
        await emit(
          EVENT_SNAPSHOT,
          makeSnapshot({
            lifecycle: "Running",
            phase: "Gathering",
            dryRun: true,
            activeProfile: "default",
            virtualMs: 100,
            tickCount: 1,
          }),
        );
      });

      const baselineSidebar = sidebarRenders;
      const baselineControl = controlBarRenders;
      const baselineSummary = summaryRenders;

      for (let tick = 2; tick <= 10; tick += 1) {
        await act(async () => {
          await emit(
            EVENT_SNAPSHOT,
            makeSnapshot({
              lifecycle: "Running",
              phase: "Gathering",
              dryRun: true,
              activeProfile: "default",
              virtualMs: tick * 100,
              tickCount: tick,
            }),
          );
        });
      }

      expect(screen.getByText("00:01.000")).toBeInTheDocument();
      expect(screen.getByText("10")).toBeInTheDocument();
      expect(summaryRenders).toBeGreaterThan(baselineSummary);
      expect(sidebarRenders - baselineSidebar).toBe(0);
      expect(controlBarRenders - baselineControl).toBe(0);
    } finally {
      disconnect();
    }
  });

  it("enforces static shadcn Base UI, semantic-token, IPC-boundary, and XSS-hygiene compliance across all shell files", () => {
    const shellFiles = [
      "src/main.tsx",
      "src/App.tsx",
      "src/components/SidebarNav.tsx",
      "src/components/ControlBar.tsx",
      "src/components/StatusSummary.tsx",
      "src/components/LogStream.tsx",
      "src/components/IpcErrorAlert.tsx",
      "src/components/DeferredSectionCard.tsx",
    ];

    const rawPaletteRegex =
      /\b(?:bg|text|border|ring|fill|stroke)-(?:slate|gray|zinc|neutral|stone|red|orange|amber|yellow|lime|green|emerald|teal|cyan|sky|blue|indigo|violet|purple|fuchsia|pink|rose)-\d{2,3}\b/;
    const hexColorRegex = /#[0-9a-fA-F]{3,8}\b/;
    const darkOverrideRegex = /\bdark:/;
    const spaceHelperRegex = /\bspace-[xy]-/;

    for (const relPath of shellFiles) {
      const absPath = resolve(process.cwd(), relPath);
      const source = readFileSync(absPath, "utf8");

      // (a) Zero direct @tauri-apps/api imports in UI files (D-15)
      expect(source, `${relPath} must not import @tauri-apps/api`).not.toMatch(
        /@tauri-apps\/api/,
      );

      // (b) shadcn Base UI & semantic styling rules (D-16)
      expect(source, `${relPath} must not use Radix asChild`).not.toMatch(
        /\basChild\b/,
      );
      expect(source, `${relPath} must not use space-x-/space-y-`).not.toMatch(
        spaceHelperRegex,
      );
      expect(
        source,
        `${relPath} must not use raw Tailwind palette color classes`,
      ).not.toMatch(rawPaletteRegex);
      expect(
        source,
        `${relPath} must not use hardcoded hex colors`,
      ).not.toMatch(hexColorRegex);
      expect(
        source,
        `${relPath} must not use manual dark: overrides`,
      ).not.toMatch(darkOverrideRegex);

      // (c) XSS hygiene (T-01-15)
      expect(
        source,
        `${relPath} must not use dangerouslySetInnerHTML`,
      ).not.toMatch(/dangerouslySetInnerHTML/);
      expect(source, `${relPath} must not assign innerHTML`).not.toMatch(
        /\.innerHTML\b/,
      );
      expect(source, `${relPath} must not embed javascript: URIs`).not.toMatch(
        /javascript:/i,
      );
    }
  });

  it("prevents stale command responses and late hydration from stomping newer snapshot state", async () => {
    const initialSnapshot = createDeferred<EngineSnapshot>();
    const pauseDeferred = createDeferred<EngineSnapshot>();
    const stopDeferred = createDeferred<EngineSnapshot>();

    mockIPC(
      (cmd) => {
        switch (cmd) {
          case "get_snapshot":
            return initialSnapshot.promise;
          case "pause_macro":
            return pauseDeferred.promise;
          case "stop_macro":
            return stopDeferred.promise;
          default:
            return makeSnapshot();
        }
      },
      { shouldMockEvents: true },
    );

    const disconnect = useMacroStore.getState().connectBackend();
    try {
      // Wait a microtask for event listeners to attach before emitting live snapshot.
      await act(async () => {
        await Promise.resolve();
      });

      // Live Running snapshot arrives BEFORE initial get_snapshot hydration resolves.
      await act(async () => {
        await emit(
          EVENT_SNAPSHOT,
          makeSnapshot({
            lifecycle: "Running",
            phase: "Gathering",
            tickCount: 3,
            virtualMs: 600,
          }),
        );
      });
      expect(useMacroStore.getState().snapshot?.lifecycle).toBe("Running");
      expect(useMacroStore.getState().snapshot?.tickCount).toBe(3);

      // Late get_snapshot resolves with stale Idle — must NOT stomp Running.
      await act(async () => {
        initialSnapshot.resolve(
          makeSnapshot({ lifecycle: "Idle", phase: "Idle", tickCount: 0 }),
        );
        await initialSnapshot.promise;
      });
      expect(useMacroStore.getState().snapshot?.lifecycle).toBe("Running");
      expect(useMacroStore.getState().snapshot?.tickCount).toBe(3);

      // Dispatch pause(), then emergency stop() concurrently; stop resolves first with Idle.
      const pausePromise = useMacroStore.getState().pause();
      const stopPromise = useMacroStore.getState().stop();

      await act(async () => {
        stopDeferred.resolve(
          makeSnapshot({ lifecycle: "Idle", phase: "Idle", tickCount: 3 }),
        );
        await stopPromise;
      });
      expect(useMacroStore.getState().snapshot?.lifecycle).toBe("Idle");

      // Superseded pause() resolves late with Paused — must NOT stomp Idle.
      await act(async () => {
        pauseDeferred.resolve(
          makeSnapshot({ lifecycle: "Paused", phase: "Gathering", tickCount: 3 }),
        );
        await pausePromise;
      });
      expect(useMacroStore.getState().snapshot?.lifecycle).toBe("Idle");
      expect(useMacroStore.getState().pendingCommand).toBe(false);
    } finally {
      disconnect();
    }
  });
});
