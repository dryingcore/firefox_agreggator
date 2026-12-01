const KEY = "recentColors";
const MAX = 8;

export function loadRecentColors(): string[] {
  try {
    const v = JSON.parse(localStorage.getItem(KEY) ?? "[]");
    return Array.isArray(v) ? v.filter((c): c is string => typeof c === "string").slice(0, MAX) : [];
  } catch {
    return [];
  }
}

export function pushRecentColor(hex: string): void {
  const next = [hex, ...loadRecentColors().filter((c) => c !== hex)].slice(0, MAX);
  try {
    localStorage.setItem(KEY, JSON.stringify(next));
  } catch {
    /* storage unavailable: recent colors are a convenience */
  }
}
