// @vitest-environment jsdom
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { EditorView } from "./EditorView";

test("create requires a non-empty trimmed name and submits the chosen color", async () => {
  const onSubmit = vi.fn();
  render(<EditorView mode="create" initial={{ name: "", color: "#5b8def" }} onSubmit={onSubmit} onBack={vi.fn()} />);
  const create = screen.getByRole("button", { name: "Criar" });
  await userEvent.type(screen.getByLabelText("Nome"), "   ");
  expect(create).toBeDisabled();
  await userEvent.type(screen.getByLabelText("Nome"), "Empresa B ");
  await userEvent.click(screen.getByRole("radio", { name: "Roxo" }));
  await userEvent.click(create);
  expect(onSubmit).toHaveBeenCalledWith({ name: "Empresa B", color: "#a259ff", icon: undefined });
});

test("edit mode prefills, submits with Enter and has a back button", async () => {
  const onSubmit = vi.fn();
  const onBack = vi.fn();
  render(<EditorView mode="edit" initial={{ name: "Pessoal", color: "#7c5cff", icon: "🏠" }} onSubmit={onSubmit} onBack={onBack} />);
  expect(screen.getByText("Editar workspace")).toBeInTheDocument();
  await userEvent.type(screen.getByLabelText("Nome"), "!{Enter}");
  expect(onSubmit).toHaveBeenCalledWith({ name: "Pessoal!", color: "#7c5cff", icon: "🏠" });
  await userEvent.click(screen.getByRole("button", { name: "Voltar" }));
  expect(onBack).toHaveBeenCalledOnce();
});
