import { Plus, Settings2 } from "lucide-react";
import { useState } from "react";
import type { WorkspaceView } from "../core-pkg/workspaces_core.js";
import { t } from "../shared/i18n";
import { DeleteView } from "./components/DeleteView";
import { EditorView } from "./components/EditorView";
import { OnboardingBanner } from "./components/OnboardingBanner";
import { SettingsView } from "./components/SettingsView";
import { ShortcutsFooter } from "./components/ShortcutsFooter";
import { WorkspaceList } from "./components/WorkspaceList";
import { nextFreeColor } from "./palette";
import { useCoreView } from "./useCoreView";
import { useShortcuts } from "./useShortcuts";

type Screen =
  | { kind: "list" }
  | { kind: "create" }
  | { kind: "edit"; ws: WorkspaceView }
  | { kind: "delete"; ws: WorkspaceView }
  | { kind: "settings" };

const headerButton =
  "inline-flex size-7 items-center justify-center rounded-md text-muted-foreground outline-none transition-colors hover:bg-accent hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring";

/** Toolbar popup: workspace list plus Firefox-panel style subviews. */
export function App() {
  const { view, windowId, send } = useCoreView();
  const shortcuts = useShortcuts();
  const [screen, setScreen] = useState<Screen>({ kind: "list" });
  const back = () => setScreen({ kind: "list" });

  if (!view || windowId === null) {
    return <p className="p-3 text-muted-foreground">{t("loading")}</p>;
  }

  if (screen.kind === "create" || screen.kind === "edit") {
    const editing = screen.kind === "edit" ? screen.ws : null;
    return (
      <EditorView
        mode={screen.kind}
        initial={
          editing
            ? { name: editing.name, color: editing.color, icon: editing.icon ?? undefined }
            : { name: "", color: nextFreeColor(view.workspaces.map((w) => w.color)) }
        }
        onBack={back}
        onSubmit={({ name, color, icon }) => {
          if (editing) {
            if (name !== editing.name) send({ type: "rename", id: editing.id, name });
            if (color !== editing.color) send({ type: "recolor", id: editing.id, color });
            if ((icon ?? null) !== (editing.icon ?? null)) send({ type: "setIcon", id: editing.id, icon });
          } else {
            send({ type: "create", windowId, id: crypto.randomUUID(), name, color, icon });
          }
          back();
        }}
      />
    );
  }

  if (screen.kind === "delete") {
    return (
      <DeleteView
        ws={screen.ws}
        canDelete={view.workspaces.length > 1}
        onBack={back}
        onConfirm={() => {
          send({ type: "delete", id: screen.ws.id });
          back();
        }}
      />
    );
  }

  if (screen.kind === "settings") {
    return <SettingsView settings={view.settings} send={send} onBack={back} />;
  }

  const importWindows = async () => {
    const windows = await browser.windows.getAll({ windowTypes: ["normal"] });
    const others = windows.filter((w) => w.id !== undefined && w.id !== windowId && !w.incognito);
    send({
      type: "importWindows",
      targetWindowId: windowId,
      entries: others.map((w, i) => ({ windowId: w.id!, id: crypto.randomUUID(), name: t("windowName", String(i + 1)) })),
    });
    send({ type: "dismissOnboarding" });
  };

  return (
    <div className="flex flex-col">
      <header className="flex h-10 shrink-0 items-center gap-0.5 border-b pl-3 pr-1.5">
        <h1 className="flex-1 text-[13px] font-semibold tracking-tight">{t("panelTitle")}</h1>
        <button type="button" aria-label={t("newWorkspace")} title={t("newWorkspace")} className={headerButton} onClick={() => setScreen({ kind: "create" })}>
          <Plus className="size-4" />
        </button>
        <button type="button" aria-label={t("settings")} title={t("settings")} className={headerButton} onClick={() => setScreen({ kind: "settings" })}>
          <Settings2 className="size-4" />
        </button>
      </header>
      <div className="max-h-[420px] overflow-y-auto overscroll-contain">
        {view.firstRun && (
          <OnboardingBanner
            otherWindowCount={view.otherWindowCount}
            onImport={() => void importWindows()}
            onDismiss={() => send({ type: "dismissOnboarding" })}
          />
        )}
        <WorkspaceList
          view={view}
          send={send}
          onEdit={(ws) => setScreen({ kind: "edit", ws })}
          onDelete={(ws) => setScreen({ kind: "delete", ws })}
          onNavigate={() => window.close()}
        />
      </div>
      <ShortcutsFooter panel={shortcuts.panel} switches={shortcuts.switches} />
    </div>
  );
}
