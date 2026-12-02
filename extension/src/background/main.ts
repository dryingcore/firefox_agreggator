/**
 * Background event page. Every listener is registered synchronously at the top
 * level (MV3 event pages are unloaded when idle and re-run on the next event);
 * the core state is rebuilt from the browser by an Init on every start.
 */
import initWasm, { Core } from "../core-pkg/workspaces_core.js";
import { DISCARD_ALARM, ensureDiscardAlarm } from "./alarms";
import { execute, type ExecCtx } from "./executor";
import { badgeImageData } from "./icon";
import { MENU_PREFIX, syncMenus } from "./menus";
import { createQueue } from "./queue";
import { scheduleRestoreCheck } from "./restoreCheck";
import { buildInit, tabSnapshot } from "./snapshot";
import type { CoreEvent, UiAction } from "./types";

const api = browser;
const enqueue = createQueue();
const ports = new Map<browser.runtime.Port, number>();
let core: Core | undefined;
let panelShortcut: string | undefined;

async function loadShortcut(): Promise<void> {
  const all = await api.commands.getAll();
  panelShortcut = all.find((c) => c.name === "_execute_action")?.shortcut || undefined;
}

const ctx: ExecCtx = {
  api,
  now: () => Date.now(),
  drawIcon: badgeImageData,
  shortcut: () => panelShortcut,
  render() {
    if (!core) return;
    for (const [port, windowId] of ports) {
      port.postMessage({ type: "view", view: core.view(windowId) });
    }
    const { workspaces } = core.view(-1);
    void syncMenus(api, workspaces.map((w) => ({ id: w.id, name: w.name })));
  },
};

async function start(): Promise<void> {
  await initWasm();
  await loadShortcut().catch(() => undefined);
  core = new Core();
  const env = await buildInit(api, crypto.randomUUID(), Date.now());
  const cmds = core.handle(env);
  await execute(cmds, ctx);
  console.info(`[workspaces] ready: ${core.view(-1).workspaces.length} workspace(s), ${cmds.length} startup command(s)`);
  await ensureDiscardAlarm(api);
}

const ready = enqueue(start).catch((e) => console.error("[workspaces] init failed", e));

/** Queues an event; `make` may be async (e.g. to read session values). */
function dispatch(make: () => CoreEvent | Promise<CoreEvent>): void {
  void enqueue(async () => {
    await ready;
    if (!core) return;
    const event = await make();
    await execute(core.handle({ nowMs: Date.now(), event }), ctx);
  }).catch((e) => console.error("[workspaces] event failed", e));
}

function action(a: UiAction): void {
  dispatch(() => ({ type: "action", action: a }));
}

async function focusedWindowId(): Promise<number | undefined> {
  return (await api.windows.getLastFocused({ windowTypes: ["normal"] })).id;
}

// ---- browser events -------------------------------------------------------

api.tabs.onCreated.addListener((tab) =>
  dispatch(async () => {
    const snap = await tabSnapshot(api, tab);
    if (!snap.workspace && !snap.pinned) {
      // Our own SetTabWorkspace makes this a no-op; a value restored later moves the tab back.
      scheduleRestoreCheck(api, snap.id, (workspaceId, { active, windowId }) => {
        action({ type: "moveTab", tabId: snap.id, workspaceId });
        // A reopened tab the user is looking at: follow it instead of letting it vanish.
        if (active) action({ type: "focusTab", windowId, tabId: snap.id });
      });
    }
    return { type: "tabCreated", tab: snap };
  }),
);

api.tabs.onRemoved.addListener((tabId, info) =>
  dispatch(() => ({ type: "tabRemoved", tabId, windowId: info.windowId, windowClosing: info.isWindowClosing })),
);

api.tabs.onActivated.addListener(({ tabId, windowId }) => dispatch(() => ({ type: "tabActivated", tabId, windowId })));

api.tabs.onUpdated.addListener(
  (tabId, change) =>
    dispatch(() => ({
      type: "tabUpdated",
      tabId,
      pinned: change.pinned,
      audible: change.audible,
      discarded: change.discarded,
      hidden: change.hidden,
      title: change.title,
      url: change.url,
      favIconUrl: change.favIconUrl,
    })),
  { properties: ["pinned", "audible", "discarded", "hidden", "title", "url", "favIconUrl"] },
);

api.tabs.onAttached.addListener((tabId, info) => dispatch(() => ({ type: "tabAttached", tabId, windowId: info.newWindowId })));

api.windows.onFocusChanged.addListener((windowId) => {
  if (windowId !== api.windows.WINDOW_ID_NONE) dispatch(() => ({ type: "windowFocused", windowId }));
});

api.windows.onRemoved.addListener((windowId) => dispatch(() => ({ type: "windowRemoved", windowId })));

api.alarms.onAlarm.addListener((alarm) => {
  if (alarm.name === DISCARD_ALARM) dispatch(() => ({ type: "tick" }));
});

// ---- user entry points ----------------------------------------------------

// Keep the shortcut shown in the button tooltip in sync with user remapping.
api.commands.onChanged?.addListener(() => void loadShortcut());

api.commands.onCommand.addListener(async (name) => {
  const windowId = await focusedWindowId();
  if (windowId === undefined) return;
  const m = /^ws-(\d)$/.exec(name);
  if (m) action({ type: "switchIndex", windowId, index: Number(m[1]) - 1 });
  else if (name === "ws-next") action({ type: "switchRelative", windowId, delta: 1 });
  else if (name === "ws-prev") action({ type: "switchRelative", windowId, delta: -1 });
});

api.menus.onClicked.addListener((info, tab) => {
  const id = String(info.menuItemId);
  if (tab?.id !== undefined && id.startsWith(MENU_PREFIX)) {
    action({ type: "moveTab", tabId: tab.id, workspaceId: id.slice(MENU_PREFIX.length) });
  }
});

api.runtime.onConnect.addListener((port) => {
  const m = /^panel:(-?\d+)$/.exec(port.name);
  if (!m) return;
  ports.set(port, Number(m[1]));
  port.onDisconnect.addListener(() => ports.delete(port));
  port.onMessage.addListener((msg) => {
    const message = msg as { type?: string; action?: UiAction };
    if (message.type === "action" && message.action) action(message.action);
  });
  void ready.then(() => core && port.postMessage({ type: "view", view: core.view(Number(m[1])) }));
});
