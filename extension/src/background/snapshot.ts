import type { BrowserApi, Envelope, TabSnapshot, WindowSnapshot } from "./types";

export const TAB_KEY = "workspaceId";
export const WINDOW_KEY = "activeWorkspaceId";
export const STATE_KEY = "state";

export async function tabSnapshot(api: BrowserApi, tab: browser.tabs.Tab): Promise<TabSnapshot> {
  const id = tab.id!;
  const workspace = (await api.sessions.getTabValue(id, TAB_KEY).catch(() => undefined)) as string | undefined;
  return {
    id,
    windowId: tab.windowId!,
    workspace: (workspace ?? null) as never,
    pinned: !!tab.pinned,
    active: !!tab.active,
    hidden: !!tab.hidden,
    discarded: !!tab.discarded,
    audible: !!tab.audible,
    lastAccessed: tab.lastAccessed ?? 0,
    title: tab.title ?? "",
    url: tab.url ?? "",
    favIconUrl: (tab.favIconUrl ?? null) as never,
    openerTabId: (tab.openerTabId ?? null) as never,
  };
}

/** Reads everything the core needs to rebuild its state after a (re)start. */
export async function buildInit(api: BrowserApi, freshId: string, nowMs: number): Promise<Envelope> {
  const stored = await api.storage.local.get(STATE_KEY);
  const all = await api.windows.getAll({ populate: true, windowTypes: ["normal"] });
  const windows: WindowSnapshot[] = [];
  for (const w of all) {
    if (w.id === undefined) continue;
    const active = (await api.sessions.getWindowValue(w.id, WINDOW_KEY).catch(() => undefined)) as string | undefined;
    const tabs = await Promise.all((w.tabs ?? []).map((t) => tabSnapshot(api, t)));
    windows.push({ id: w.id, activeWorkspace: (active ?? null) as never, tabs });
  }
  return { nowMs, event: { type: "init", persisted: stored[STATE_KEY] ?? null, windows, freshId } };
}
