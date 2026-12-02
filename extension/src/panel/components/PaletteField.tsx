import { Check } from "lucide-react";
import { t } from "../../shared/i18n";
import { textColorFor } from "../../shared/labels";
import { cn } from "../lib/utils";
import { PALETTE } from "../palette";

export function PaletteField({ value, onChange, labelledBy }: { value: string; onChange: (hex: string) => void; labelledBy?: string }) {
  const current = value.toLowerCase();
  return (
    <div role="radiogroup" aria-labelledby={labelledBy} className="grid grid-cols-6 gap-2">
      {PALETTE.map((c) => {
        const checked = c.hex === current;
        return (
          <button
            key={c.hex}
            type="button"
            role="radio"
            aria-checked={checked}
            aria-label={t(c.name)}
            title={t(c.name)}
            onClick={() => onChange(c.hex)}
            className={cn(
              "inline-flex aspect-square items-center justify-center rounded-lg shadow-[inset_0_0_0_1px_rgb(0_0_0/0.12)] outline-none transition-transform hover:scale-105 focus-visible:ring-2 focus-visible:ring-ring focus-visible:ring-offset-2 focus-visible:ring-offset-background",
              checked && "ring-2 ring-foreground/70 ring-offset-2 ring-offset-background",
            )}
            style={{ backgroundColor: c.hex }}
          >
            {checked && <Check className="size-3.5" style={{ color: textColorFor(c.hex) }} strokeWidth={3} />}
          </button>
        );
      })}
    </div>
  );
}
