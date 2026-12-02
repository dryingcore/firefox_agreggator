// @vitest-environment jsdom
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, expect, test, vi } from "vitest";
import { view, ws } from "./test-utils";

const send = vi.fn();
let current = view();
vi.mock("./useCoreView", () => ({ useCoreView: () => ({ view: current, windowId: 1, send }) }));
vi.mock("./useShortcuts", () => ({ useShortcuts: () => ({ panel: "Ctrl+Alt+W", switches: [] }) }));

const { App } = await import("./App");

beforeEach(() => {
  send.mockReset();
  current = view({
    workspaces: [ws({ id: "a", name: "GHZlog", color: "#123456", isActive: true, tabCount: 2 }), ws({ id: "b", name: "Pessoal", color: "#7c5cff" })],
  });
  window.close = vi.fn();
});

test("switching closes the panel", async () => {
  render(<App />);
  await userEvent.click(screen.getByRole("button", { name: "Pessoal" }));
  expect(send).toHaveBeenCalledWith({ type: "switch", windowId: 1, workspaceId: "b" });
  expect(window.close).toHaveBeenCalled();
});

test("edit opens a subview; saving an off-palette color untouched sends no recolor", async () => {
  render(<App />);
  await userEvent.click(screen.getByRole("button", { name: "Ações de GHZlog" }));
  await userEvent.click(await screen.findByRole("menuitem", { name: /Editar/ }));
  expect(screen.getByText("Editar workspace")).toBeInTheDocument();
  expect(screen.queryByRole("button", { name: "Pessoal" })).not.toBeInTheDocument();
  await userEvent.type(screen.getByLabelText("Nome"), " 2");
  await userEvent.click(screen.getByRole("button", { name: "Salvar" }));
  expect(send).toHaveBeenCalledWith({ type: "rename", id: "a", name: "GHZlog 2" });
  expect(send).not.toHaveBeenCalledWith(expect.objectContaining({ type: "recolor" }));
  expect(screen.getByRole("button", { name: "Pessoal" })).toBeInTheDocument();
  expect(window.close).not.toHaveBeenCalled();
});

test("settings subview opens and goes back", async () => {
  render(<App />);
  await userEvent.click(screen.getByRole("button", { name: "Configurações" }));
  expect(screen.getByRole("combobox")).toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Voltar" }));
  expect(screen.getByRole("button", { name: "GHZlog" })).toBeInTheDocument();
});
