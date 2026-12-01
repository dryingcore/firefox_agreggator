// @vitest-environment jsdom
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { expect, test, vi } from "vitest";
import { ColorField } from "./ColorField";

test("ColorField hex input updates color", async () => {
  const onChange = vi.fn();
  render(<ColorField value="#000000" onChange={onChange} />);
  const hex = screen.getByLabelText("Hexadecimal");
  await userEvent.clear(hex);
  await userEvent.type(hex, "#FF0000");
  expect(onChange).toHaveBeenLastCalledWith("#ff0000");
});

test("ColorField RGB inputs clamp to 0..255", async () => {
  const onChange = vi.fn();
  render(<ColorField value="#000000" onChange={onChange} />);
  const r = screen.getByLabelText("Vermelho");
  await userEvent.clear(r);
  await userEvent.type(r, "300");
  expect(onChange).toHaveBeenLastCalledWith("#ff0000");
});

test("ColorField ignores invalid hex", async () => {
  const onChange = vi.fn();
  render(<ColorField value="#000000" onChange={onChange} />);
  const hex = screen.getByLabelText("Hexadecimal");
  await userEvent.clear(hex);
  await userEvent.type(hex, "#12");
  expect(onChange).not.toHaveBeenCalled();
});

test("ColorField follows external value changes", () => {
  const { rerender } = render(<ColorField value="#000000" onChange={vi.fn()} />);
  rerender(<ColorField value="#5b8def" onChange={vi.fn()} />);
  expect(screen.getByLabelText("Hexadecimal")).toHaveValue("#5b8def");
  expect(screen.getByLabelText("Verde")).toHaveValue(141);
});
