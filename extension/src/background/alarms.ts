import type { BrowserApi } from "./types";

export const DISCARD_ALARM = "discard-tick";

/**
 * Creating an alarm that already exists reschedules it, and the event page
 * wakes up often — so only create it when missing, or it might never fire.
 */
export async function ensureDiscardAlarm(api: BrowserApi): Promise<void> {
  if (await api.alarms.get(DISCARD_ALARM)) return;
  await api.alarms.create(DISCARD_ALARM, { periodInMinutes: 1 });
}
