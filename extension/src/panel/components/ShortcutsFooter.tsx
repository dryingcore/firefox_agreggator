import { t } from "../../shared/i18n";

/** "Ctrl+Alt+1", "Ctrl+Alt+2", … → "Ctrl+Alt+1…4" when they form a run from 1. */
export function formatSwitchShortcuts(list: string[]): string {
  if (list.length === 0) return "";
  const parts = list.map((s) => /^(.*\+)(\d)$/.exec(s));
  const prefix = parts[0]?.[1];
  const isRun = list.length > 1 && parts.every((m, i) => m && m[1] === prefix && Number(m[2]) === i + 1);
  return isRun ? `${prefix}1…${list.length}` : list.join(", ");
}

function Kbd({ children }: { children: string }) {
  return <kbd className="rounded border bg-background px-1 py-px font-sans text-[10.5px] text-foreground">{children}</kbd>;
}

export function ShortcutsFooter({ panel, switches }: { panel: string | undefined; switches: string[] }) {
  const range = formatSwitchShortcuts(switches);
  if (!panel && !range) return null;
  return (
    <footer className="flex flex-col gap-1 border-t bg-muted/50 px-3 py-2 text-[11px] text-muted-foreground">
      {panel && (
        <span>
          <Kbd>{panel}</Kbd> {t("footerOpen")}
        </span>
      )}
      {range && (
        <span>
          <Kbd>{range}</Kbd> {t("footerSwitch")}
        </span>
      )}
    </footer>
  );
}
