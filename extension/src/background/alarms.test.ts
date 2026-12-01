import { expect, test } from "vitest";
import { DISCARD_ALARM, ensureDiscardAlarm } from "./alarms";
import { fakeBrowser } from "./fake";

test("creates the discard alarm when missing", async () => {
  const { api, calls } = fakeBrowser();
  await ensureDiscardAlarm(api);
  expect(calls).toEqual([["alarms.create", DISCARD_ALARM, { periodInMinutes: 1 }]]);
});

test("does not reschedule an existing alarm on every wake-up", async () => {
  const { api, calls } = fakeBrowser({ alarms: [DISCARD_ALARM] });
  await ensureDiscardAlarm(api);
  expect(calls).toEqual([]);
});
