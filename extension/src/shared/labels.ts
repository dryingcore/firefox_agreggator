/** Shared by the toolbar icon (background) and the workspace badges (panel). */

function luminance(hex: string): number {
  const n = Number.parseInt(hex.slice(1), 16);
  const lin = (c: number) => {
    const v = c / 255;
    return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * lin((n >> 16) & 255) + 0.7152 * lin((n >> 8) & 255) + 0.0722 * lin(n & 255);
}

/** WCAG contrast ratio between two `#rrggbb` colors. */
export function contrastWith(a: string, b: string): number {
  const [hi, lo] = [luminance(a), luminance(b)].sort((x, y) => y - x) as [number, number];
  return (hi + 0.05) / (lo + 0.05);
}

/**
 * Letter color for a badge: black or white, whichever contrasts more. The
 * toolbar letter is ~10px, so the 4.5:1 normal-text rule applies; max
 * contrast guarantees at least ~4.58:1 for any background.
 */
export function textColorFor(hex: string): "#000000" | "#ffffff" {
  return contrastWith(hex, "#000000") >= contrastWith(hex, "#ffffff") ? "#000000" : "#ffffff";
}

export function actionTitle(name: string, shortcut: string | undefined): string {
  return shortcut ? `Workspaces: ${name} (${shortcut})` : `Workspaces: ${name}`;
}
