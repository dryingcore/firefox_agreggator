// @vitest-environment jsdom
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { PALETTE } from "../palette";
import { PaletteField } from "./PaletteField";

test("palette has the 12 colors of the spec, in order", () => {
  expect(PALETTE.map((c) => c.hex)).toEqual([
    "#5b8def", "#3bb4c8", "#2eb67d", "#8fb339", "#f5a524", "#e8743b",
    "#e5484d", "#e0559b", "#a259ff", "#7c5cff", "#8b8d98", "#a0785a",
  ]);
});

test("shows the palette as radio options and selects the current color", async () => {
  const onChange = vi.fn();
  render(<PaletteField value="#2eb67d" onChange={onChange} />);
  const radios = screen.getAllByRole("radio");
  expect(radios).toHaveLength(12);
  expect(screen.getByRole("radio", { name: "Verde" })).toHaveAttribute("aria-checked", "true");
  await userEvent.click(screen.getByRole("radio", { name: "Laranja" }));
  expect(onChange).toHaveBeenCalledWith("#e8743b");
});

test("a color outside the palette leaves nothing selected", () => {
  render(<PaletteField value="#123456" onChange={vi.fn()} />);
  expect(screen.getAllByRole("radio").filter((r) => r.getAttribute("aria-checked") === "true")).toHaveLength(0);
});
