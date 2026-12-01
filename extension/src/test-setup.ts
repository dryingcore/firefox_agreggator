import "@testing-library/jest-dom/vitest";
import { cleanup } from "@testing-library/react";
import { afterEach } from "vitest";
import { readFileSync } from "node:fs";
import { resolve } from "node:path";

// Real pt_BR messages so tests also check the copy.
const messages = JSON.parse(
  readFileSync(resolve(import.meta.dirname, "../public/_locales/pt_BR/messages.json"), "utf8"),
) as Record<string, { message: string }>;

function getMessage(key: string, subs?: string | string[]): string {
  const list = subs === undefined ? [] : Array.isArray(subs) ? subs : [subs];
  const m = messages[key]?.message ?? "";
  return m.replace(/\$(\d)/g, (_, i: string) => list[Number(i) - 1] ?? "");
}

(globalThis as unknown as { browser: unknown }).browser = { i18n: { getMessage } };

afterEach(() => cleanup());
