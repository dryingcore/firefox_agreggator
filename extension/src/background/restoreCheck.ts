import { TAB_KEY } from "./snapshot";
import type { BrowserApi } from "./types";

export const RESTORE_CHECK_MS = 1500;

/**
 * Session restore (undo close tab, reopened window) may apply a tab's stored
 * workspace only after onCreated. Re-read it a moment later and report it, so
 * the tab can be moved back to where it belongs.
 */
export function scheduleRestoreCheck(
  api: BrowserApi,
  tabId: number,
  onFound: (workspaceId: string, tab: { active: boolean; windowId: number }) => void,
): void {
  setTimeout(() => {
    void (async () => {
      const tab = await api.tabs.get(tabId);
      const v = await api.sessions.getTabValue(tabId, TAB_KEY);
      if (typeof v === "string" && v && tab.windowId !== undefined) {
        onFound(v, { active: !!tab.active, windowId: tab.windowId });
      }
    })().catch(() => undefined); // tab closed meanwhile
  }, RESTORE_CHECK_MS);
}
