import { useDraggable } from "@dnd-kit/core";
import { Globe } from "lucide-react";
import { useState } from "react";
import type { TabView } from "../../core-pkg/workspaces_core.js";
import { t } from "../../shared/i18n";
import { cn } from "../lib/utils";

export function TabRow({ tab, onFocus }: { tab: TabView; onFocus: () => void }) {
  const [iconFailed, setIconFailed] = useState(false);
  // Dragging a tab onto another workspace moves it there (see WorkspaceList).
  const { setNodeRef, listeners, attributes, isDragging } = useDraggable({
    id: `tab:${tab.id}`,
    data: { kind: "tab", tabId: tab.id },
  });
  const icon = tab.favIconUrl && !iconFailed && !tab.favIconUrl.startsWith("chrome://") ? tab.favIconUrl : null;
  return (
    <button
      ref={setNodeRef}
      {...attributes}
      {...listeners}
      type="button"
      onClick={onFocus}
      title={tab.discarded ? `${tab.title} — ${t("tabDiscarded")}` : tab.title}
      className={cn(
        "flex h-7 w-full min-w-0 items-center gap-2 rounded-md pl-9 pr-2 text-left text-[12px] transition-colors hover:bg-accent/70",
        tab.active && "font-medium",
        tab.discarded && "opacity-60",
        isDragging && "opacity-30",
      )}
    >
      {icon ? (
        <img src={icon} alt="" className="size-4 shrink-0" onError={() => setIconFailed(true)} />
      ) : (
        <Globe aria-hidden className="size-4 shrink-0 text-muted-foreground" />
      )}
      <span className="truncate">{tab.title || tab.url}</span>
    </button>
  );
}
