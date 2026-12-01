// @vitest-environment jsdom
import { act, renderHook, waitFor } from "@testing-library/react";
import { afterEach, expect, test, vi } from "vitest";
import { view } from "./test-utils";
import { useCoreView } from "./useCoreView";

function fakePort() {
  const listeners: Array<(m: unknown) => void> = [];
  const disconnect: Array<() => void> = [];
  return {
    name: "",
    postMessage: vi.fn(),
    onMessage: { addListener: (f: (m: unknown) => void) => listeners.push(f) },
    onDisconnect: { addListener: (f: () => void) => disconnect.push(f) },
    disconnect: vi.fn(),
    emit: (m: unknown) => listeners.forEach((f) => f(m)),
  };
}

const original = (globalThis as { browser?: unknown }).browser;
afterEach(() => {
  (globalThis as { browser?: unknown }).browser = original;
});

test("connects with the window id, exposes the view and sends actions", async () => {
  const port = fakePort();
  const connect = vi.fn((o: { name: string }) => ((port.name = o.name), port));
  (globalThis as { browser?: unknown }).browser = {
    ...(original as object),
    windows: { getCurrent: async () => ({ id: 7 }) },
    runtime: { connect },
  };
  const { result } = renderHook(() => useCoreView());
  await waitFor(() => expect(connect).toHaveBeenCalledWith({ name: "sidebar:7" }));
  expect(result.current.view).toBeNull();
  act(() => port.emit({ type: "view", view: view({ windowId: 7 }) }));
  expect(result.current.view?.windowId).toBe(7);
  expect(result.current.windowId).toBe(7);
  result.current.send({ type: "dismissOnboarding" });
  expect(port.postMessage).toHaveBeenCalledWith({ type: "action", action: { type: "dismissOnboarding" } });
});
