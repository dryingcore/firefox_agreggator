import type { Settings, UiAction } from "../../core-pkg/workspaces_core.js";
import { t } from "../../shared/i18n";
import { SubviewHeader } from "./SubviewHeader";

const DISCARD_OPTIONS = [0, 5, 15, 30, 60] as const;

export function SettingsView({ settings, send, onBack }: { settings: Settings; send: (a: UiAction) => void; onBack: () => void }) {
  return (
    <div className="flex flex-col">
      <SubviewHeader title={t("settingsTitle")} onBack={onBack} />
      <div className="flex flex-col gap-1.5 p-3 text-[12px]">
        <label htmlFor="discard" className="font-medium">{t("discardLabel")}</label>
        <select
          id="discard"
          value={settings.discardAfterMinutes}
          onChange={(e) => send({ type: "setSettings", settings: { ...settings, discardAfterMinutes: Number(e.target.value) } })}
          className="h-7 rounded-md border bg-background px-2 text-[12px] outline-none focus-visible:ring-2 focus-visible:ring-ring"
        >
          {DISCARD_OPTIONS.map((m) => (
            <option key={m} value={m}>{m === 0 ? t("discardNever") : t("minutes", String(m))}</option>
          ))}
        </select>
        <span className="text-muted-foreground">{t("discardHint")}</span>
      </div>
    </div>
  );
}
