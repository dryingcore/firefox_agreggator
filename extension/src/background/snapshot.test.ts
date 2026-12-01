import { expect, test } from "vitest";
import { fakeBrowser } from "./fake";
import { buildInit } from "./snapshot";

test("buildInit reads storage, windows and session values", async () => {
  const state = { version: 1, workspaces: [{ id: "a", name: "A", color: "#5b8def" }] };
  const { api } = fakeBrowser({
    storage: { state },
    windows: [
      {
        id: 1,
        tabs: [
          { id: 10, active: true, pinned: false, hidden: false, lastAccessed: 5, title: "T", url: "https://x" },
          { id: 11, active: false, pinned: false, hidden: true, lastAccessed: 3, openerTabId: 10 },
        ],
      },
    ],
    tabValues: { 10: "a" },
    windowValues: { 1: "a" },
  });
  const env = await buildInit(api, "id-1", 123);
  expect(env.nowMs).toBe(123);
  expect(env.event).toMatchObject({
    type: "init",
    freshId: "id-1",
    persisted: state,
    windows: [
      {
        id: 1,
        activeWorkspace: "a",
        tabs: [
          { id: 10, windowId: 1, workspace: "a", active: true, hidden: false, lastAccessed: 5, title: "T" },
          { id: 11, windowId: 1, workspace: null, hidden: true, openerTabId: 10 },
        ],
      },
    ],
  });
});

test("buildInit passes null when nothing is stored", async () => {
  const { api } = fakeBrowser({ windows: [] });
  const env = await buildInit(api, "x", 1);
  expect(env.event).toMatchObject({ type: "init", persisted: null, windows: [] });
});
