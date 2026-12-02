// @vitest-environment jsdom
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { SettingsPanel } from "./SettingsPanel";

test("toggling tint sends SetSettings keeping the discard time", async () => {
  const send = vi.fn();
  render(<SettingsPanel settings={{ tintEnabled: true, discardAfterMinutes: 30 }} send={send} />);
  await userEvent.click(screen.getByRole("switch", { name: "Tingir o navegador" }));
  expect(send).toHaveBeenCalledWith({ type: "setSettings", settings: { tintEnabled: false, discardAfterMinutes: 30 } });
});

test("discard options are Nunca, 5, 15, 30, 60 and send minutes", async () => {
  const send = vi.fn();
  render(<SettingsPanel settings={{ tintEnabled: true, discardAfterMinutes: 15 }} send={send} />);
  const select = screen.getByRole("combobox", { name: "Liberar memória de abas escondidas" });
  expect([...select.querySelectorAll("option")].map((o) => o.textContent)).toEqual([
    "Nunca",
    "Após 5 min",
    "Após 15 min",
    "Após 30 min",
    "Após 60 min",
  ]);
  await userEvent.selectOptions(select, "0");
  expect(send).toHaveBeenCalledWith({ type: "setSettings", settings: { tintEnabled: true, discardAfterMinutes: 0 } });
});
