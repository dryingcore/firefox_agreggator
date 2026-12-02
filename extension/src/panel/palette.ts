/** The fixed workspace palette (spec revision 2). Mid tones that work on light and dark themes. */
export const PALETTE = [
  { hex: "#5b8def", name: "colorBlue" },
  { hex: "#3bb4c8", name: "colorCyan" },
  { hex: "#2eb67d", name: "colorGreen" },
  { hex: "#8fb339", name: "colorOlive" },
  { hex: "#f5a524", name: "colorAmber" },
  { hex: "#e8743b", name: "colorOrange" },
  { hex: "#e5484d", name: "colorRed" },
  { hex: "#e0559b", name: "colorPink" },
  { hex: "#a259ff", name: "colorPurple" },
  { hex: "#7c5cff", name: "colorIndigo" },
  { hex: "#8b8d98", name: "colorGray" },
  { hex: "#a0785a", name: "colorBrown" },
] as const;

/** First palette color no workspace uses yet. */
export function nextFreeColor(used: Iterable<string>): string {
  const taken = new Set([...used].map((c) => c.toLowerCase()));
  return (PALETTE.find((c) => !taken.has(c.hex)) ?? PALETTE[0]).hex;
}
