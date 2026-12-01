import type { TabView, View, WorkspaceView } from "../core-pkg/workspaces_core.js";

export function tabView(id: number, over: Partial<TabView> = {}): TabView {
  return { id, title: `Tab ${id}`, url: `https://example.com/${id}`, favIconUrl: undefined, active: false, discarded: false, ...over };
}

export function ws(over: Partial<WorkspaceView> = {}): WorkspaceView {
  return { id: "a", name: "Empresa A", color: "#5b8def", icon: undefined, tabCount: 0, isActive: false, tabs: [], ...over };
}

export function view(over: Partial<View> = {}): View {
  return {
    windowId: 1,
    activeId: "a",
    firstRun: false,
    otherWindowCount: 0,
    settings: { tintEnabled: true, discardAfterMinutes: 15 },
    workspaces: [ws({ isActive: true })],
    ...over,
  };
}
