import type { Settings, UiAction } from "../../core-pkg/workspaces_core.js";
import { t } from "../../shared/i18n";
import { Switch } from "./ui/switch";

const DISCARD_OPTIONS = [0, 5, 15, 30, 60] as const;

export function SettingsPanel({ settings, send }: { settings: Settings; send: (a: UiAction) => void }) {
  const update = (patch: Partial<Settings>) => send({ type: "setSettings", settings: { ...settings, ...patch } });
  return (
    <div className="flex flex-col gap-4 text-[12px]">
      <div className="flex items-start justify-between gap-3">
        <div className="flex flex-col gap-0.5">
          <span id="tint-label" className="font-medium">{t("tintLabel")}</span>
          <span className="text-muted-foreground">{t("tintHint")}</span>
        </div>
        <Switch
          aria-labelledby="tint-label"
          checked={settings.tintEnabled}
          onCheckedChange={(v) => update({ tintEnabled: v })}
        />
      </div>
      <div className="flex flex-col gap-1.5">
        <label htmlFor="discard" className="font-medium">{t("discardLabel")}</label>
        <select
          id="discard"
          value={settings.discardAfterMinutes}
          onChange={(e) => update({ discardAfterMinutes: Number(e.target.value) })}
          className="h-7 rounded-md border bg-background px-2 text-[12px] outline-none focus-visible:ring-2 focus-visible:ring-ring"
        >
          {DISCARD_OPTIONS.map((m) => (
            <option key={m} value={m}>
              {m === 0 ? t("discardNever") : t("minutes", String(m))}
            </option>
          ))}
        </select>
        <span className="text-muted-foreground">{t("discardHint")}</span>
      </div>
    </div>
  );
}
