import type { UiAction, View } from "../../core-pkg/workspaces_core.js";
import { WorkspaceItem } from "./WorkspaceItem";

export function WorkspaceList({ view, send }: { view: View; send: (a: UiAction) => void }) {
  return (
    <div role="list" className="flex flex-col gap-0.5 py-1">
      {view.workspaces.map((ws) => (
        <div role="listitem" key={ws.id}>
          <WorkspaceItem ws={ws} windowId={view.windowId} send={send} />
        </div>
      ))}
    </div>
  );
}
