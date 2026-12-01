// @vitest-environment jsdom
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { ws } from "../test-utils";
import { DeleteWorkspaceDialog } from "./DeleteWorkspaceDialog";

test("delete dialog states how many tabs will close", async () => {
  const onConfirm = vi.fn();
  render(<DeleteWorkspaceDialog open onOpenChange={vi.fn()} ws={ws({ tabCount: 12 })} canDelete onConfirm={onConfirm} />);
  expect(screen.getByText("Excluir “Empresa A”?")).toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Fechar 12 abas e excluir" }));
  expect(onConfirm).toHaveBeenCalledOnce();
});

test("delete dialog uses singular for one tab and plain label for none", () => {
  const { rerender } = render(<DeleteWorkspaceDialog open onOpenChange={vi.fn()} ws={ws({ tabCount: 1 })} canDelete onConfirm={vi.fn()} />);
  expect(screen.getByRole("button", { name: "Fechar 1 aba e excluir" })).toBeInTheDocument();
  rerender(<DeleteWorkspaceDialog open onOpenChange={vi.fn()} ws={ws({ tabCount: 0 })} canDelete onConfirm={vi.fn()} />);
  expect(screen.getByRole("button", { name: "Excluir" })).toBeInTheDocument();
});

test("delete is disabled when it is the only workspace", () => {
  render(<DeleteWorkspaceDialog open onOpenChange={vi.fn()} ws={ws({ tabCount: 3 })} canDelete={false} onConfirm={vi.fn()} />);
  expect(screen.getByRole("button", { name: "Fechar 3 abas e excluir" })).toBeDisabled();
  expect(screen.getByText(/único workspace/)).toBeInTheDocument();
});
