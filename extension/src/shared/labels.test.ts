import { expect, test } from "vitest";
import { actionTitle, textColorFor } from "./labels";

test("icon text is black on light colors and white on dark ones", () => {
  expect(textColorFor("#f5a524")).toBe("#000000"); // âmbar
  expect(textColorFor("#3bb4c8")).toBe("#000000"); // ciano
  expect(textColorFor("#7c5cff")).toBe("#ffffff"); // índigo
  expect(textColorFor("#1c1b22")).toBe("#ffffff");
});

test("action title names the workspace and the shortcut when there is one", () => {
  expect(actionTitle("GHZlog", "Ctrl+Alt+W")).toBe("Workspaces: GHZlog (Ctrl+Alt+W)");
  expect(actionTitle("GHZlog", "")).toBe("Workspaces: GHZlog");
  expect(actionTitle("GHZlog", undefined)).toBe("Workspaces: GHZlog");
});
