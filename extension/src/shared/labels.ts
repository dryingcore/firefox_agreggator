/** Shared by the toolbar icon (background) and the workspace badges (panel). */

function luminance(hex: string): number {
  const n = Number.parseInt(hex.slice(1), 16);
  const lin = (c: number) => {
    const v = c / 255;
    return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * lin((n >> 16) & 255) + 0.7152 * lin((n >> 8) & 255) + 0.0722 * lin(n & 255);
}

/**
 * Letter color for a badge. Badge letters are large and bold, where WCAG AA
 * asks for 3:1 — so white is used whenever it reaches that (it reads better on
 * mid tones like indigo), and black otherwise (amber, cyan, green…).
 */
export function textColorFor(hex: string): "#000000" | "#ffffff" {
  const onWhite = 1.05 / (luminance(hex) + 0.05);
  return onWhite >= 3 ? "#ffffff" : "#000000";
}

export function actionTitle(name: string, shortcut: string | undefined): string {
  return shortcut ? `Workspaces: ${name} (${shortcut})` : `Workspaces: ${name}`;
}
