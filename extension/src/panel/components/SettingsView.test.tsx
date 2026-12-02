// @vitest-environment jsdom
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { SettingsView } from "./SettingsView";

test("only the discard setting remains and it sends minutes", async () => {
  const send = vi.fn();
  render(<SettingsView settings={{ discardAfterMinutes: 15 }} send={send} onBack={vi.fn()} />);
  expect(screen.queryByRole("switch")).not.toBeInTheDocument();
  const select = screen.getByRole("combobox", { name: "Liberar memória de abas escondidas" });
  expect([...select.querySelectorAll("option")].map((o) => o.textContent)).toEqual(["Nunca", "Após 5 min", "Após 15 min", "Após 30 min", "Após 60 min"]);
  await userEvent.selectOptions(select, "60");
  expect(send).toHaveBeenCalledWith({ type: "setSettings", settings: { discardAfterMinutes: 60 } });
});
