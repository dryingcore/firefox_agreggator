import { t } from "../shared/i18n";
import { ScrollArea } from "./components/ui/scroll-area";
import { WorkspaceList } from "./components/WorkspaceList";
import { useCoreView } from "./useCoreView";

export function App() {
  const { view, send } = useCoreView();

  return (
    <div className="flex h-full flex-col">
      <header className="flex h-10 shrink-0 items-center gap-1 border-b px-3">
        <h1 className="flex-1 text-[13px] font-semibold tracking-tight">{t("panelTitle")}</h1>
      </header>
      <ScrollArea className="min-h-0 flex-1">
        {view ? (
          <WorkspaceList view={view} send={send} />
        ) : (
          <p className="p-3 text-muted-foreground">{t("loading")}</p>
        )}
      </ScrollArea>
    </div>
  );
}
