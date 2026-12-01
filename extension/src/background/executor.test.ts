import { expect, test, vi } from "vitest";
import { execute, type ExecCtx } from "./executor";
import { fakeBrowser } from "./fake";
import type { Command } from "./types";

function ctx(api: ExecCtx["api"]) {
  const render = vi.fn();
  const drawIcon = vi.fn((color: string, size: number) => ({ color, size }) as unknown as ImageData);
  return { api, render, now: () => 777, drawIcon } satisfies ExecCtx;
}

test("execute preserves order and awaits each call", async () => {
  const { api, calls } = fakeBrowser();
  const cmds: Command[] = [
    { type: "showTabs", tabIds: [20] },
    { type: "activateTab", tabId: 20 },
    { type: "hideTabs", tabIds: [10] },
  ];
  await execute(cmds, ctx(api));
  expect(calls.map((c) => c[0])).toEqual(["tabs.show", "tabs.update", "tabs.hide"]);
});

test("execute keeps going when a command throws", async () => {
  const { api, calls } = fakeBrowser({ failOn: ["tabs.hide"] });
  const err = vi.spyOn(console, "error").mockImplementation(() => {});
  await execute(
    [
      { type: "hideTabs", tabIds: [1] },
      { type: "persist", state: { version: 1, workspaces: [], settings: { tintEnabled: true, discardAfterMinutes: 15 }, onboardingDone: true } },
    ],
    ctx(api),
  );
  expect(calls.map((c) => c[0])).toEqual(["tabs.hide", "storage.local.set"]);
  expect(err).toHaveBeenCalled();
  err.mockRestore();
});

test("execute maps every command", async () => {
  const { api, calls } = fakeBrowser();
  const c = ctx(api);
  const colors = { frame: "#000000" } as never;
  const persisted = { version: 1, workspaces: [], settings: { tintEnabled: true, discardAfterMinutes: 15 }, onboardingDone: false };
  await execute(
    [
      { type: "setWindowWorkspace", windowId: 1, workspaceId: "a" },
      { type: "showTabs", tabIds: [1, 2] },
      { type: "activateTab", tabId: 3 },
      { type: "createTab", windowId: 1 },
      { type: "hideTabs", tabIds: [4] },
      { type: "closeTabs", tabIds: [5] },
      { type: "discardTabs", tabIds: [6] },
      { type: "moveTabsToWindow", tabIds: [7, 8], windowId: 2 },
      { type: "setTabWorkspace", tabId: 9, workspaceId: "b" },
      { type: "applyTheme", windowId: 1, colors },
      { type: "resetTheme", windowId: 2 },
      { type: "setActionIcon", windowId: 1, color: "#ff0000", title: "A" },
      { type: "persist", state: persisted },
      { type: "backupCorrupt", raw: "junk" },
      { type: "render" },
    ],
    c,
  );
  expect(calls).toEqual([
    ["sessions.setWindowValue", 1, "activeWorkspaceId", "a"],
    ["tabs.show", [1, 2]],
    ["tabs.update", 3, { active: true }],
    ["tabs.create", { windowId: 1, active: true }],
    ["tabs.hide", [4]],
    ["tabs.remove", [5]],
    ["tabs.discard", [6]],
    ["tabs.move", [7, 8], { windowId: 2, index: -1 }],
    ["sessions.setTabValue", 9, "workspaceId", "b"],
    ["theme.update", 1, { colors }],
    ["theme.reset", 2],
    ["action.setIcon", { windowId: 1, imageData: { 16: { color: "#ff0000", size: 16 }, 32: { color: "#ff0000", size: 32 } } }],
    ["action.setTitle", { windowId: 1, title: "A" }],
    ["storage.local.set", { state: persisted }],
    ["storage.local.set", { "backup-777": "junk" }],
  ]);
  expect(c.render).toHaveBeenCalledOnce();
});
