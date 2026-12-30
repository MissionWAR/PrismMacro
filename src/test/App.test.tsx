import { act, render, screen, waitFor, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { emit } from "@tauri-apps/api/event";
import { mockIPC } from "@tauri-apps/api/mocks";
import { beforeEach, describe, expect, it } from "vitest";

import { App } from "@/App";
import { EVENT_SNAPSHOT } from "@/lib/ipc";
import { NAV_SECTIONS, useMacroStore } from "@/store/macroStore";
import type { EngineSnapshot } from "@/types/generated/EngineSnapshot";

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
});
