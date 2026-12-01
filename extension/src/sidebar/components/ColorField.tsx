import { useEffect, useState } from "react";
import { HexColorPicker } from "react-colorful";
import { t } from "../../shared/i18n";
import { cn } from "../lib/utils";
import { Input } from "./ui/input";
import { loadRecentColors } from "./recentColors";

const HEX = /^#[0-9a-f]{6}$/i;

function toRgb(hex: string): [number, number, number] {
  const n = Number.parseInt(hex.slice(1), 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

function toHex(rgb: [number, number, number]): string {
  return `#${rgb.map((c) => c.toString(16).padStart(2, "0")).join("")}`;
}

/** Full RGB picker: saturation/brightness area, hue strip, HEX and R/G/B fields, recent colors. */
export function ColorField({ value, onChange }: { value: string; onChange: (hex: string) => void }) {
  const [hexDraft, setHexDraft] = useState(value);
  const [rgbDraft, setRgbDraft] = useState(() => toRgb(value).map(String));
  const [recent] = useState(loadRecentColors);

  useEffect(() => {
    setHexDraft(value);
    setRgbDraft(toRgb(value).map(String));
  }, [value]);

  const commitHex = (text: string) => {
    setHexDraft(text);
    if (HEX.test(text)) onChange(text.toLowerCase());
  };

  const commitChannel = (i: number, text: string) => {
    const next = [...rgbDraft];
    next[i] = text;
    setRgbDraft(next);
    const n = Number.parseInt(text, 10);
    if (Number.isNaN(n)) return;
    const rgb = toRgb(value);
    rgb[i] = Math.min(255, Math.max(0, n));
    onChange(toHex(rgb));
  };

  const channels = [t("colorR"), t("colorG"), t("colorB")];

  return (
    <div className="flex flex-col gap-3">
      <HexColorPicker color={value} onChange={(c) => onChange(c.toLowerCase())} className="!h-36 !w-full" />
      <div className="grid grid-cols-[1.6fr_1fr_1fr_1fr] gap-1.5">
        <Input
          aria-label={t("colorHex")}
          value={hexDraft}
          spellCheck={false}
          maxLength={7}
          onChange={(e) => commitHex(e.target.value.trim())}
          onBlur={() => setHexDraft(value)}
          className="h-7 px-2 font-mono text-xs"
        />
        {channels.map((label, i) => (
          <Input
            key={label}
            aria-label={label}
            title={label}
            type="number"
            min={0}
            max={255}
            value={rgbDraft[i]}
            onChange={(e) => commitChannel(i, e.target.value)}
            onBlur={() => setRgbDraft(toRgb(value).map(String))}
            className="h-7 px-1.5 text-center text-xs tabular-nums [appearance:textfield] [&::-webkit-inner-spin-button]:appearance-none"
          />
        ))}
      </div>
      {recent.length > 0 && (
        <div className="flex flex-col gap-1.5">
          <span className="text-[11px] text-muted-foreground">{t("recentColors")}</span>
          <div className="flex flex-wrap gap-1.5">
            {recent.map((c) => (
              <button
                key={c}
                type="button"
                title={c}
                aria-label={c}
                onClick={() => onChange(c)}
                className={cn(
                  "size-5 rounded-md shadow-[inset_0_0_0_1px_rgb(0_0_0/0.15)] transition-transform hover:scale-110",
                  c === value && "ring-2 ring-ring ring-offset-1 ring-offset-background",
                )}
                style={{ backgroundColor: c }}
              />
            ))}
          </div>
        </div>
      )}
    </div>
  );
}
