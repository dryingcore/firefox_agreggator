import { afterEach, beforeEach, expect, test, vi } from "vitest";
import { fakeBrowser } from "./fake";
import { RESTORE_CHECK_MS, scheduleRestoreCheck } from "./restoreCheck";

beforeEach(() => vi.useFakeTimers());
afterEach(() => vi.useRealTimers());

test("reports a workspace value that appears after the tab was created", async () => {
  const tabValues: Record<number, string | undefined> = {};
  const { api } = fakeBrowser({ tabValues, windows: [{ id: 3, tabs: [{ id: 42, active: true }] }] });
  const found = vi.fn();
  scheduleRestoreCheck(api, 42, found);
  tabValues[42] = "b"; // session restore applied it after onCreated
  await vi.advanceTimersByTimeAsync(RESTORE_CHECK_MS);
  expect(found).toHaveBeenCalledWith("b", { active: true, windowId: 3 });
});

test("stays quiet when the tab has no value", async () => {
  const { api } = fakeBrowser();
  const found = vi.fn();
  scheduleRestoreCheck(api, 42, found);
  await vi.advanceTimersByTimeAsync(RESTORE_CHECK_MS);
  expect(found).not.toHaveBeenCalled();
});

test("stays quiet when the tab is gone", async () => {
  const { api } = fakeBrowser({ tabValues: { 42: "b" } });
  const found = vi.fn();
  scheduleRestoreCheck(api, 42, found);
  await vi.advanceTimersByTimeAsync(RESTORE_CHECK_MS);
  expect(found).not.toHaveBeenCalled();
});
