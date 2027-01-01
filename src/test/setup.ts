import "@testing-library/jest-dom/vitest";
import { randomFillSync } from "node:crypto";
import { afterEach, beforeAll } from "vitest";
import { cleanup } from "@testing-library/react";
import { clearMocks } from "@tauri-apps/api/mocks";

beforeAll(() => {
  Object.defineProperty(window, "crypto", {
    configurable: true,
    value: {
      getRandomValues: <T extends ArrayBufferView>(buffer: T): T => {
        randomFillSync(
          new Uint8Array(buffer.buffer, buffer.byteOffset, buffer.byteLength),
        );
        return buffer;
      },
    },
  });
});

afterEach(() => {
  cleanup();
  clearMocks();
});
