import { t } from "../shared/i18n";
import type { BrowserApi } from "./types";

export const MENU_PARENT = "move-to";
export const MENU_PREFIX = "move-to:";

let lastSignature = "";

/** Rebuilds the "Move to workspace" tab context menu when the list changes. */
export async function syncMenus(api: BrowserApi, workspaces: { id: string; name: string }[]): Promise<void> {
  const signature = JSON.stringify(workspaces);
  if (signature === lastSignature) return;
  lastSignature = signature;
  await api.menus.removeAll();
  api.menus.create({ id: MENU_PARENT, title: t("menuMoveTo"), contexts: ["tab"] });
  for (const w of workspaces) {
    api.menus.create({ id: MENU_PREFIX + w.id, parentId: MENU_PARENT, title: w.name, contexts: ["tab"] });
  }
}
