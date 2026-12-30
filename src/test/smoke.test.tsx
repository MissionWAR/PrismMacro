import { useEffect, useState } from "react";
import { render, screen, waitFor } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { invoke } from "@tauri-apps/api/core";
import { emit, listen } from "@tauri-apps/api/event";
import { mockIPC } from "@tauri-apps/api/mocks";

interface TracerSnapshot {
  lifecycle: string;
  tick_count: number;
}

function SnapshotTracer() {
  const [snapshot, setSnapshot] = useState<TracerSnapshot | null>(null);

  useEffect(() => {
    let active = true;
    let unlisten: (() => void) | undefined;

    void invoke<TracerSnapshot>("get_snapshot").then((initial) => {
      if (active) {
        setSnapshot(initial);
      }
    });

    void listen<TracerSnapshot>("prism://snapshot", (event) => {
      if (active) {
        setSnapshot(event.payload);
      }
    }).then((dispose) => {
      if (active) {
        unlisten = dispose;
      } else {
        dispose();
      }
    });

    return () => {
      active = false;
      unlisten?.();
    };
  }, []);

  if (!snapshot) {
    return <div>Connecting…</div>;
  }

  return (
    <div>
      <span data-testid="lifecycle">{snapshot.lifecycle}</span>
      <span data-testid="ticks">{snapshot.tick_count}</span>
    </div>
  );
}

describe("frontend vertical tracer", () => {
  it("hydrates via mocked invoke and receives prism://snapshot events headlessly", async () => {
    mockIPC(
      (cmd) => {
        if (cmd === "get_snapshot") {
          return { lifecycle: "Idle", tick_count: 0 } satisfies TracerSnapshot;
        }
        return null;
      },
      { shouldMockEvents: true },
    );

    render(<SnapshotTracer />);

    await waitFor(() => {
      expect(screen.getByTestId("lifecycle")).toHaveTextContent("Idle");
      expect(screen.getByTestId("ticks")).toHaveTextContent("0");
    });

    await emit<TracerSnapshot>("prism://snapshot", {
      lifecycle: "Running",
      tick_count: 7,
    });

    await waitFor(() => {
      expect(screen.getByTestId("lifecycle")).toHaveTextContent("Running");
      expect(screen.getByTestId("ticks")).toHaveTextContent("7");
    });
  });
});
