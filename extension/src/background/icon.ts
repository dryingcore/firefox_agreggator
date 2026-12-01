/** Toolbar icon: a filled rounded square in the workspace color. */
export function dotImageData(color: string, size: 16 | 32): ImageData {
  const canvas = new OffscreenCanvas(size, size);
  const ctx = canvas.getContext("2d")!;
  const pad = size / 8;
  const s = size - pad * 2;
  ctx.fillStyle = color;
  ctx.beginPath();
  ctx.roundRect(pad, pad, s, s, s / 3.2);
  ctx.fill();
  ctx.strokeStyle = "rgba(0,0,0,0.25)";
  ctx.lineWidth = size / 16;
  ctx.stroke();
  return ctx.getImageData(0, 0, size, size);
}
