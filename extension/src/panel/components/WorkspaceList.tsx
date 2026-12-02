import {
  closestCenter,
  DndContext,
  pointerWithin,
  PointerSensor,
  useSensor,
  useSensors,
  type CollisionDetection,
  type DragEndEvent,
  type DragStartEvent,
} from "@dnd-kit/core";
import { SortableContext, useSortable, verticalListSortingStrategy } from "@dnd-kit/sortable";
import { CSS } from "@dnd-kit/utilities";
import { useState, type ReactNode } from "react";
import type { UiAction, View, WorkspaceView } from "../../core-pkg/workspaces_core.js";
import { WorkspaceItem } from "./WorkspaceItem";
import { WorkspaceMenu } from "./WorkspaceMenu";

type DragData = { kind: "ws"; id: string } | { kind: "tab"; tabId: number };

// Tabs drop on whatever workspace is under the pointer; workspaces sort by center.
const collision: CollisionDetection = (args) => {
  const hits = pointerWithin(args);
  return hits.length > 0 ? hits : closestCenter(args);
};

function SortableWorkspace({ ws, children }: { ws: WorkspaceView; children: (isTabOver: boolean) => ReactNode }) {
  // Pointer-only drag (no keyboard sensor), so the wrapper stays a plain list item.
  const { setNodeRef, listeners, transform, transition, isDragging, isOver, active } = useSortable({
    id: `ws:${ws.id}`,
    data: { kind: "ws", id: ws.id } satisfies DragData,
  });
  const tabOver = isOver && (active?.data.current as DragData | undefined)?.kind === "tab";
  return (
    <div
      ref={setNodeRef}
      role="listitem"
      style={{ transform: CSS.Translate.toString(transform), transition }}
      className={isDragging ? "relative z-10 opacity-80" : undefined}
      {...listeners}
    >
      {children(tabOver)}
    </div>
  );
}

export interface WorkspaceListProps {
  view: View;
  send: (a: UiAction) => void;
  onEdit: (ws: WorkspaceView) => void;
  onDelete: (ws: WorkspaceView) => void;
  onNavigate?: () => void;
}

export function WorkspaceList({ view, send, onEdit, onDelete, onNavigate }: WorkspaceListProps) {
  const sensors = useSensors(useSensor(PointerSensor, { activationConstraint: { distance: 6 } }));
  const [dragging, setDragging] = useState<DragData | null>(null);
  const ids = view.workspaces.map((w) => `ws:${w.id}`);

  const onDragStart = (e: DragStartEvent) => setDragging((e.active.data.current as DragData) ?? null);
  const onDragEnd = ({ active, over }: DragEndEvent) => {
    setDragging(null);
    const from = active.data.current as DragData | undefined;
    const to = over?.data.current as DragData | undefined;
    if (!from || to?.kind !== "ws") return;
    if (from.kind === "tab") {
      send({ type: "moveTab", tabId: from.tabId, workspaceId: to.id });
    } else if (from.id !== to.id) {
      send({ type: "reorder", id: from.id, toIndex: view.workspaces.findIndex((w) => w.id === to.id) });
    }
  };

  return (
    <DndContext
      sensors={sensors}
      collisionDetection={collision}
      onDragStart={onDragStart}
      onDragEnd={onDragEnd}
      onDragCancel={() => setDragging(null)}
    >
      <SortableContext items={ids} strategy={verticalListSortingStrategy}>
        <div role="list" className="flex flex-col gap-0.5 py-1" data-dragging={dragging?.kind}>
          {view.workspaces.map((ws) => (
            <SortableWorkspace key={ws.id} ws={ws}>
              {(isTabOver) => (
                <WorkspaceItem
                  ws={ws}
                  windowId={view.windowId}
                  send={send}
                  isDropTarget={isTabOver}
                  onNavigate={onNavigate}
                  actions={<WorkspaceMenu name={ws.name} onEdit={() => onEdit(ws)} onDelete={() => onDelete(ws)} />}
                />
              )}
            </SortableWorkspace>
          ))}
        </div>
      </SortableContext>
    </DndContext>
  );
}
