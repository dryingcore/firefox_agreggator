/** Minimal recording fake of the WebExtension API for unit tests. */
import type { BrowserApi } from "./types";

export type Call = [string, ...unknown[]];

export function fakeBrowser(opts: {
  storage?: Record<string, unknown>;
  windows?: Array<{ id: number; tabs: Array<Partial<browser.tabs.Tab> & { id: number }> }>;
  tabValues?: Record<number, string | undefined>;
  windowValues?: Record<number, string | undefined>;
  failOn?: string[];
  alarms?: string[];
} = {}) {
  const calls: Call[] = [];
  const rec =
    (name: string, result?: unknown) =>
    async (...args: unknown[]) => {
      calls.push([name, ...args]);
      if (opts.failOn?.includes(name)) throw new Error(`${name} failed`);
      return result;
    };
  const api = {
    storage: {
      local: {
        get: async (key: string) => ({ [key]: opts.storage?.[key] }),
        set: rec("storage.local.set"),
      },
    },
    windows: {
      getAll: async () =>
        (opts.windows ?? []).map((w) => ({ id: w.id, type: "normal", tabs: w.tabs.map((t) => ({ windowId: w.id, ...t })) })),
    },
    sessions: {
      getTabValue: async (id: number) => opts.tabValues?.[id],
      getWindowValue: async (id: number) => opts.windowValues?.[id],
      setTabValue: rec("sessions.setTabValue"),
      setWindowValue: rec("sessions.setWindowValue"),
    },
    tabs: {
      show: rec("tabs.show"),
      hide: rec("tabs.hide"),
      update: rec("tabs.update"),
      create: rec("tabs.create"),
      remove: rec("tabs.remove"),
      discard: rec("tabs.discard"),
      move: rec("tabs.move"),
      get: async (id: number) => {
        for (const w of opts.windows ?? []) {
          const t = w.tabs.find((x) => x.id === id);
          if (t) return { windowId: w.id, ...t };
        }
        throw new Error("no tab");
      },
    },
    theme: { update: rec("theme.update"), reset: rec("theme.reset") },
    alarms: {
      get: async (name: string) => (opts.alarms?.includes(name) ? { name, scheduledTime: 0, periodInMinutes: 1 } : undefined),
      create: rec("alarms.create"),
    },
    action: { setIcon: rec("action.setIcon"), setTitle: rec("action.setTitle") },
  };
  return { api: api as unknown as BrowserApi, calls };
}
