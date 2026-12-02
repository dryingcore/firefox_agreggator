import { ChevronRight } from "lucide-react";
import { useState, type CSSProperties, type ReactNode } from "react";
import type { UiAction, WorkspaceView } from "../../core-pkg/workspaces_core.js";
import { t } from "../../shared/i18n";
import { cn } from "../lib/utils";
import { Collapsible, CollapsibleContent } from "./ui/collapsible";
import { TabRow } from "./TabRow";
import { WorkspaceBadge } from "./WorkspaceBadge";

export interface WorkspaceItemProps {
  ws: WorkspaceView;
  windowId: number;
  send: (action: UiAction) => void;
  /** Extra controls (menu) shown on hover. */
  actions?: ReactNode;
  /** A dragged tab is hovering this workspace. */
  isDropTarget?: boolean;
  /** Called after switching or focusing a tab (the popup closes itself). */
  onNavigate?: () => void;
}

export function WorkspaceItem({ ws, windowId, send, actions, isDropTarget, onNavigate }: WorkspaceItemProps) {
  const [expanded, setExpanded] = useState(ws.isActive);
  const style = { "--ws-color": ws.color } as CSSProperties;

  return (
    <Collapsible open={expanded} onOpenChange={setExpanded} data-workspace={ws.id} style={style}>
      <div
        className={cn(
          "group/ws relative mx-1.5 flex h-8 items-center rounded-md transition-colors duration-150",
          ws.isActive
            ? "bg-[color-mix(in_srgb,var(--ws-color)_16%,transparent)]"
            : "hover:bg-accent/60",
          isDropTarget && "ring-2 ring-[var(--ws-color)] ring-inset",
        )}
      >
        {ws.isActive && (
          <span aria-hidden className="absolute inset-y-1.5 left-0 w-[3px] rounded-full bg-[var(--ws-color)]" />
        )}
        <button
          type="button"
          aria-current={ws.isActive ? "true" : undefined}
          onClick={() => {
            send({ type: "switch", windowId, workspaceId: ws.id });
            onNavigate?.();
          }}
          className="flex h-full min-w-0 flex-1 items-center gap-2 rounded-md pl-2.5 text-left outline-none focus-visible:ring-2 focus-visible:ring-ring"
        >
          <WorkspaceBadge ws={ws} />
          <span className={cn("truncate", ws.isActive && "font-semibold")}>{ws.name}</span>
        </button>
        <div className="flex shrink-0 items-center gap-0.5 pr-1">
          <div className="opacity-0 transition-opacity group-hover/ws:opacity-100 group-focus-within/ws:opacity-100">
            {actions}
          </div>
          <span className="min-w-5 text-right text-[11px] tabular-nums text-muted-foreground">{ws.tabCount}</span>
          <button
            type="button"
            aria-label={t(expanded ? "hideTabs" : "showTabs", ws.name)}
            aria-expanded={expanded}
            onClick={() => setExpanded((v) => !v)}
            className="inline-flex size-6 items-center justify-center rounded text-muted-foreground hover:bg-accent hover:text-foreground"
          >
            <ChevronRight className={cn("size-3.5 transition-transform duration-150", expanded && "rotate-90")} />
          </button>
        </div>
      </div>
      <CollapsibleContent className="data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=open]:animate-in data-[state=open]:fade-in-0">
        <div className="mx-1.5 py-0.5">
          {ws.tabs.map((tab) => (
            <TabRow key={tab.id} tab={tab} onFocus={() => {
                send({ type: "focusTab", windowId, tabId: tab.id });
                onNavigate?.();
              }} />
          ))}
        </div>
      </CollapsibleContent>
    </Collapsible>
  );
}
