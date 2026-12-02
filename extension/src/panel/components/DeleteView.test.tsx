// @vitest-environment jsdom
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { ws } from "../test-utils";
import { DeleteView } from "./DeleteView";

test("states how many tabs will close and confirms", async () => {
  const onConfirm = vi.fn();
  render(<DeleteView ws={ws({ tabCount: 12 })} canDelete onConfirm={onConfirm} onBack={vi.fn()} />);
  expect(screen.getByText("Excluir “Empresa A”?")).toBeInTheDocument();
  await userEvent.click(screen.getByRole("button", { name: "Fechar 12 abas e excluir" }));
  expect(onConfirm).toHaveBeenCalledOnce();
});

test("singular, empty and only-workspace variants", () => {
  const { rerender } = render(<DeleteView ws={ws({ tabCount: 1 })} canDelete onConfirm={vi.fn()} onBack={vi.fn()} />);
  expect(screen.getByRole("button", { name: "Fechar 1 aba e excluir" })).toBeInTheDocument();
  rerender(<DeleteView ws={ws({ tabCount: 0 })} canDelete onConfirm={vi.fn()} onBack={vi.fn()} />);
  expect(screen.getByRole("button", { name: "Excluir" })).toBeInTheDocument();
  rerender(<DeleteView ws={ws({ tabCount: 3 })} canDelete={false} onConfirm={vi.fn()} onBack={vi.fn()} />);
  expect(screen.getByRole("button", { name: "Fechar 3 abas e excluir" })).toBeDisabled();
  expect(screen.getByText(/único workspace/)).toBeInTheDocument();
});
