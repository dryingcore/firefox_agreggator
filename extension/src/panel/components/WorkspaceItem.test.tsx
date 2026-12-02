// @vitest-environment jsdom
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { tabView, ws } from "../test-utils";
import { WorkspaceItem } from "./WorkspaceItem";

test("clicking a workspace sends Switch for this window", async () => {
  const send = vi.fn();
  render(<WorkspaceItem ws={ws({ id: "b", name: "Empresa B", tabCount: 7 })} windowId={1} send={send} />);
  await userEvent.click(screen.getByRole("button", { name: "Empresa B" }));
  expect(send).toHaveBeenCalledWith({ type: "switch", windowId: 1, workspaceId: "b" });
});

test("active workspace is marked and shows its color", () => {
  render(<WorkspaceItem ws={ws({ isActive: true })} windowId={1} send={vi.fn()} />);
  const main = screen.getByRole("button", { name: "Empresa A" });
  expect(main).toHaveAttribute("aria-current", "true");
  expect(main.closest("[data-workspace]")).toHaveStyle({ "--ws-color": "#5b8def" });
});

test("tab count is shown", () => {
  render(<WorkspaceItem ws={ws({ tabCount: 7 })} windowId={1} send={vi.fn()} />);
  expect(screen.getByText("7")).toBeInTheDocument();
});

test("expanding lists tabs and clicking a tab sends FocusTab", async () => {
  const send = vi.fn();
  render(
    <WorkspaceItem
      ws={ws({ tabCount: 2, tabs: [tabView(10, { title: "Jira – Board" }), tabView(11, { title: "PR #412" })] })}
      windowId={1}
      send={send}
    />,
  );
  expect(screen.queryByText("PR #412")).not.toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Mostrar abas de Empresa A" }));
  await userEvent.click(screen.getByText("PR #412"));
  expect(send).toHaveBeenCalledWith({ type: "focusTab", windowId: 1, tabId: 11 });
});

test("the active workspace starts expanded", () => {
  render(<WorkspaceItem ws={ws({ isActive: true, tabCount: 1, tabs: [tabView(10, { title: "Grafana" })] })} windowId={1} send={vi.fn()} />);
  expect(screen.getByText("Grafana")).toBeInTheDocument();
});

test("navigating calls onNavigate after sending", async () => {
  const send = vi.fn();
  const onNavigate = vi.fn();
  render(<WorkspaceItem ws={ws({ isActive: true, tabCount: 1, tabs: [tabView(10, { title: "Grafana" })] })} windowId={1} send={send} onNavigate={onNavigate} />);
  await userEvent.click(screen.getByText("Grafana"));
  expect(send).toHaveBeenCalledWith({ type: "focusTab", windowId: 1, tabId: 10 });
  expect(onNavigate).toHaveBeenCalledOnce();
});
