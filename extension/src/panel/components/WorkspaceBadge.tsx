import type { WorkspaceView } from "../../core-pkg/workspaces_core.js";
import { textColorFor } from "../../shared/labels";
import { cn } from "../lib/utils";

/** Rounded square in the workspace color with its icon (or initial). */
export function WorkspaceBadge({ ws, className }: { ws: Pick<WorkspaceView, "name" | "color" | "icon">; className?: string }) {
  const label = ws.icon || ws.name.trim().charAt(0).toUpperCase();
  return (
    <span
      aria-hidden
      className={cn(
        "inline-flex size-5 shrink-0 items-center justify-center rounded-[6px] text-[11px] font-semibold leading-none shadow-[inset_0_0_0_1px_rgb(0_0_0/0.12)]",
        className,
      )}
      style={{ backgroundColor: ws.color, color: textColorFor(ws.color) }}
    >
      {label}
    </span>
  );
}
