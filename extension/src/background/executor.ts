import { STATE_KEY, TAB_KEY, WINDOW_KEY } from "./snapshot";
import { actionTitle } from "../shared/labels";
import type { BrowserApi, Command } from "./types";

export interface ExecCtx {
  api: BrowserApi;
  /** Pushes the current view to the sidebars and refreshes menus. */
  render(): void;
  now(): number;
  drawIcon(color: string, label: string, size: 16 | 32): ImageData;
  /** Current shortcut that opens the panel, if any. */
  shortcut(): string | undefined;
}

async function run(cmd: Command, { api, render, now, drawIcon, shortcut }: ExecCtx): Promise<void> {
  switch (cmd.type) {
    case "setWindowWorkspace":
      return api.sessions.setWindowValue(cmd.windowId, WINDOW_KEY, cmd.workspaceId);
    case "showTabs":
      await api.tabs.show(cmd.tabIds);
      return;
    case "activateTab":
      await api.tabs.update(cmd.tabId, { active: true });
      return;
    case "createTab":
      await api.tabs.create({ windowId: cmd.windowId, active: true });
      return;
    case "hideTabs":
      await api.tabs.hide(cmd.tabIds);
      return;
    case "closeTabs":
      return api.tabs.remove(cmd.tabIds);
    case "discardTabs":
      return api.tabs.discard(cmd.tabIds);
    case "moveTabsToWindow":
      await api.tabs.move(cmd.tabIds, { windowId: cmd.windowId, index: -1 });
      return;
    case "setTabWorkspace":
      return api.sessions.setTabValue(cmd.tabId, TAB_KEY, cmd.workspaceId);
    case "setActionIcon":
      await api.action.setIcon({
        windowId: cmd.windowId,
        imageData: { 16: drawIcon(cmd.color, cmd.label, 16), 32: drawIcon(cmd.color, cmd.label, 32) } as never,
      });
      await api.action.setTitle({ windowId: cmd.windowId, title: actionTitle(cmd.title, shortcut()) });
      return;
    case "persist":
      return api.storage.local.set({ [STATE_KEY]: cmd.state });
    case "backupCorrupt":
      return api.storage.local.set({ [`backup-${now()}`]: cmd.raw });
    case "render":
      render();
      return;
  }
}

/** Runs commands strictly in order; a failing command is logged and skipped. */
export async function execute(cmds: Command[], ctx: ExecCtx): Promise<void> {
  for (const cmd of cmds) {
    try {
      await run(cmd, ctx);
    } catch (e) {
      console.error(`[workspaces] command ${cmd.type} failed`, e, cmd);
    }
  }
}
