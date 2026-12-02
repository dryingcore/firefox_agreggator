import { expect, test } from "vitest";
import { actionTitle, textColorFor } from "./labels";

test("icon text uses whichever of black/white contrasts more (10px letter needs 4.5:1)", () => {
  expect(textColorFor("#f5a524")).toBe("#000000"); // âmbar
  expect(textColorFor("#3bb4c8")).toBe("#000000"); // ciano
  expect(textColorFor("#5b8def")).toBe("#000000"); // azul: white would be 3.2:1
  expect(textColorFor("#e8743b")).toBe("#000000"); // laranja: white would be 3.0:1
  expect(textColorFor("#8b8d98")).toBe("#000000"); // cinza: white would be 3.3:1
  expect(textColorFor("#a0785a")).toBe("#000000"); // marrom: white would be 3.9:1
  expect(textColorFor("#1c1b22")).toBe("#ffffff");
});

test("every palette color gets at least 4.5:1 on its badge letter", async () => {
  const { PALETTE } = await import("../panel/palette");
  const { contrastWith } = await import("./labels");
  for (const c of PALETTE) expect(contrastWith(c.hex, textColorFor(c.hex)), c.hex).toBeGreaterThanOrEqual(4.5);
});

test("action title names the workspace and the shortcut when there is one", () => {
  expect(actionTitle("GHZlog", "Ctrl+Alt+W")).toBe("Workspaces: GHZlog (Ctrl+Alt+W)");
  expect(actionTitle("GHZlog", "")).toBe("Workspaces: GHZlog");
  expect(actionTitle("GHZlog", undefined)).toBe("Workspaces: GHZlog");
});
