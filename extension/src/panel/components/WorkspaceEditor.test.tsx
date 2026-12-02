// @vitest-environment jsdom
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { WorkspaceEditor } from "./WorkspaceEditor";

test("editor requires a non-empty trimmed name", async () => {
  const onSubmit = vi.fn();
  render(<WorkspaceEditor mode="create" open onOpenChange={vi.fn()} initial={{ name: "", color: "#5b8def" }} onSubmit={onSubmit} />);
  const name = screen.getByLabelText("Nome");
  const create = screen.getByRole("button", { name: "Criar" });
  await userEvent.type(name, "   ");
  expect(create).toBeDisabled();
  await userEvent.type(name, "Empresa B ");
  await userEvent.click(create);
  expect(onSubmit).toHaveBeenCalledWith({ name: "Empresa B", color: "#5b8def", icon: undefined });
});

test("edit mode prefills and submits with Enter", async () => {
  const onSubmit = vi.fn();
  render(
    <WorkspaceEditor mode="edit" open onOpenChange={vi.fn()} initial={{ name: "Pessoal", color: "#7c5cff", icon: "🏠" }} onSubmit={onSubmit} />,
  );
  expect(screen.getByText("Editar workspace")).toBeInTheDocument();
  const name = screen.getByLabelText("Nome");
  expect(name).toHaveValue("Pessoal");
  await userEvent.type(name, "!{Enter}");
  expect(onSubmit).toHaveBeenCalledWith({ name: "Pessoal!", color: "#7c5cff", icon: "🏠" });
});
