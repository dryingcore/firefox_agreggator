import { textColorFor } from "../shared/labels";

/** Toolbar icon: rounded square in the workspace color with its icon or initial. */
export function badgeImageData(color: string, label: string, size: 16 | 32): ImageData {
  const canvas = new OffscreenCanvas(size, size);
  const ctx = canvas.getContext("2d")!;
  const pad = size / 16;
  const s = size - pad * 2;
  ctx.fillStyle = color;
  ctx.beginPath();
  ctx.roundRect(pad, pad, s, s, s / 4);
  ctx.fill();
  ctx.fillStyle = textColorFor(color);
  ctx.font = `600 ${Math.round(size * 0.62)}px system-ui, sans-serif`;
  ctx.textAlign = "center";
  ctx.textBaseline = "middle";
  ctx.fillText(label, size / 2, size / 2 + size * 0.04);
  return ctx.getImageData(0, 0, size, size);
}
