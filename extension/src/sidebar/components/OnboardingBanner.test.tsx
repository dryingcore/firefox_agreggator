// @vitest-environment jsdom
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { OnboardingBanner } from "./OnboardingBanner";

test("offers importing other windows and dismisses", async () => {
  const onImport = vi.fn();
  const onDismiss = vi.fn();
  render(<OnboardingBanner otherWindowCount={3} onImport={onImport} onDismiss={onDismiss} />);
  await userEvent.click(screen.getByRole("button", { name: "Importar as outras 3 janelas como workspaces" }));
  expect(onImport).toHaveBeenCalledOnce();
  await userEvent.click(screen.getByRole("button", { name: "Entendi" }));
  expect(onDismiss).toHaveBeenCalledOnce();
});

test("singular import label and no import button without other windows", () => {
  const { rerender } = render(<OnboardingBanner otherWindowCount={1} onImport={vi.fn()} onDismiss={vi.fn()} />);
  expect(screen.getByRole("button", { name: "Importar a outra janela como workspace" })).toBeInTheDocument();
  rerender(<OnboardingBanner otherWindowCount={0} onImport={vi.fn()} onDismiss={vi.fn()} />);
  expect(screen.queryByRole("button", { name: /Importar/ })).not.toBeInTheDocument();
  expect(screen.getByText(/Abrir janelas e abas anteriores/)).toBeInTheDocument();
});
