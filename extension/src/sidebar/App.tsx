import { Plus, Settings2 } from "lucide-react";
import { useMemo, useState } from "react";
import type { WorkspaceView } from "../core-pkg/workspaces_core.js";
import { t } from "../shared/i18n";
import { DeleteWorkspaceDialog } from "./components/DeleteWorkspaceDialog";
import { OnboardingBanner } from "./components/OnboardingBanner";
import { SettingsPanel } from "./components/SettingsPanel";
import { Popover, PopoverContent, PopoverTrigger } from "./components/ui/popover";
import { ScrollArea } from "./components/ui/scroll-area";
import { Tooltip, TooltipContent, TooltipTrigger } from "./components/ui/tooltip";
import { WorkspaceEditor } from "./components/WorkspaceEditor";
import { WorkspaceList } from "./components/WorkspaceList";
import { useCoreView } from "./useCoreView";

/** Same palette the core uses when importing windows. */
const SUGGESTED_COLORS = ["#5b8def", "#e8743b", "#2eb67d", "#a259ff", "#e5484d", "#f5a524"];

type Editing = { mode: "create" } | { mode: "edit"; ws: WorkspaceView } | null;

const headerButton =
  "inline-flex size-7 items-center justify-center rounded-md text-muted-foreground outline-none transition-colors hover:bg-accent hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring";

export function App() {
  const { view, windowId, send } = useCoreView();
  const [editing, setEditing] = useState<Editing>(null);
  const [deleting, setDeleting] = useState<WorkspaceView | null>(null);

  const nextColor = useMemo(() => {
    const used = new Set(view?.workspaces.map((w) => w.color.toLowerCase()));
    return SUGGESTED_COLORS.find((c) => !used.has(c)) ?? SUGGESTED_COLORS[0]!;
  }, [view]);

  const importWindows = async () => {
    if (windowId === null) return;
    const windows = await browser.windows.getAll({ windowTypes: ["normal"] });
    const others = windows.filter((w) => w.id !== undefined && w.id !== windowId);
    send({
      type: "importWindows",
      targetWindowId: windowId,
      entries: others.map((w, i) => ({ windowId: w.id!, id: crypto.randomUUID(), name: t("windowName", String(i + 1)) })),
    });
    send({ type: "dismissOnboarding" });
  };

  return (
    <div className="flex h-full flex-col">
      <header className="flex h-10 shrink-0 items-center gap-0.5 border-b pl-3 pr-1.5">
        <h1 className="flex-1 text-[13px] font-semibold tracking-tight">{t("panelTitle")}</h1>
        <Tooltip>
          <TooltipTrigger asChild>
            <button type="button" aria-label={t("newWorkspace")} className={headerButton} onClick={() => setEditing({ mode: "create" })}>
              <Plus className="size-4" />
            </button>
          </TooltipTrigger>
          <TooltipContent side="bottom">{t("newWorkspace")}</TooltipContent>
        </Tooltip>
        {view && (
          <Popover>
            <PopoverTrigger aria-label={t("settings")} className={headerButton}>
              <Settings2 className="size-4" />
            </PopoverTrigger>
            <PopoverContent align="end" className="w-64 p-3">
              <SettingsPanel settings={view.settings} send={send} />
            </PopoverContent>
          </Popover>
        )}
      </header>

      <ScrollArea className="min-h-0 flex-1">
        {view?.firstRun && (
          <OnboardingBanner
            otherWindowCount={view.otherWindowCount}
            onImport={() => void importWindows()}
            onDismiss={() => send({ type: "dismissOnboarding" })}
          />
        )}
        {view ? (
          <WorkspaceList view={view} send={send} onEdit={(ws) => setEditing({ mode: "edit", ws })} onDelete={setDeleting} />
        ) : (
          <p className="p-3 text-muted-foreground">{t("loading")}</p>
        )}
      </ScrollArea>

      <WorkspaceEditor
        mode={editing?.mode ?? "create"}
        open={editing !== null}
        onOpenChange={(open) => !open && setEditing(null)}
        initial={
          editing?.mode === "edit"
            ? { name: editing.ws.name, color: editing.ws.color, icon: editing.ws.icon ?? undefined }
            : { name: "", color: nextColor }
        }
        onSubmit={({ name, color, icon }) => {
          if (editing?.mode === "edit") {
            const ws = editing.ws;
            if (name !== ws.name) send({ type: "rename", id: ws.id, name });
            if (color !== ws.color) send({ type: "recolor", id: ws.id, color });
            if ((icon ?? null) !== (ws.icon ?? null)) send({ type: "setIcon", id: ws.id, icon });
          } else if (windowId !== null) {
            send({ type: "create", windowId, id: crypto.randomUUID(), name, color, icon });
          }
          setEditing(null);
        }}
      />

      {deleting && (
        <DeleteWorkspaceDialog
          open
          onOpenChange={(open) => !open && setDeleting(null)}
          ws={deleting}
          canDelete={(view?.workspaces.length ?? 0) > 1}
          onConfirm={() => {
            send({ type: "delete", id: deleting.id });
            setDeleting(null);
          }}
        />
      )}
    </div>
  );
}
