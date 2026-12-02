// @vitest-environment jsdom
import { render, screen } from "@testing-library/react";
import { expect, test } from "vitest";
import { formatSwitchShortcuts, ShortcutsFooter } from "./ShortcutsFooter";

test("consecutive digit shortcuts collapse into a range", () => {
  expect(formatSwitchShortcuts(["Ctrl+Alt+1", "Ctrl+Alt+2", "Ctrl+Alt+3", "Ctrl+Alt+4"])).toBe("Ctrl+Alt+1…4");
  expect(formatSwitchShortcuts(["Ctrl+Alt+1"])).toBe("Ctrl+Alt+1");
  expect(formatSwitchShortcuts(["Alt+Shift+Q", "Ctrl+Alt+2"])).toBe("Alt+Shift+Q, Ctrl+Alt+2");
  expect(formatSwitchShortcuts([])).toBe("");
});

test("footer shows the real shortcuts", () => {
  render(<ShortcutsFooter panel="Ctrl+Alt+W" switches={["Ctrl+Alt+1", "Ctrl+Alt+2", "Ctrl+Alt+3", "Ctrl+Alt+4"]} />);
  expect(screen.getByText("Ctrl+Alt+W")).toBeInTheDocument();
  expect(screen.getByText(/abre este painel/)).toBeInTheDocument();
  expect(screen.getByText("Ctrl+Alt+1…4")).toBeInTheDocument();
  expect(screen.getByText(/troca de workspace/)).toBeInTheDocument();
});

test("footer omits shortcuts the user removed", () => {
  const { container } = render(<ShortcutsFooter panel={undefined} switches={[]} />);
  expect(container).toBeEmptyDOMElement();
});
