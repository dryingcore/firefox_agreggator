import type { WorkspaceView } from "../../core-pkg/workspaces_core.js";
import { t } from "../../shared/i18n";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
} from "./ui/alert-dialog";

export interface DeleteWorkspaceDialogProps {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  ws: Pick<WorkspaceView, "name" | "tabCount">;
  canDelete: boolean;
  onConfirm: () => void;
}

export function DeleteWorkspaceDialog({ open, onOpenChange, ws, canDelete, onConfirm }: DeleteWorkspaceDialogProps) {
  const n = ws.tabCount;
  const confirm = n === 0 ? t("deleteConfirm") : n === 1 ? t("deleteConfirmOne") : t("deleteConfirmMany", String(n));
  return (
    <AlertDialog open={open} onOpenChange={onOpenChange}>
      <AlertDialogContent className="max-w-[calc(100vw-1.5rem)] gap-3 p-4">
        <AlertDialogHeader className="gap-1.5 text-left">
          <AlertDialogTitle className="text-[15px]">{t("deleteTitle", ws.name)}</AlertDialogTitle>
          <AlertDialogDescription className="text-[12px]">
            {canDelete ? (n === 0 ? t("deleteBodyEmpty") : t("deleteBody")) : t("deleteOnlyOne")}
          </AlertDialogDescription>
        </AlertDialogHeader>
        <AlertDialogFooter className="flex-col-reverse gap-2">
          <AlertDialogCancel size="sm">{t("cancel")}</AlertDialogCancel>
          <AlertDialogAction size="sm" variant="destructive" disabled={!canDelete} onClick={onConfirm}>
            {confirm}
          </AlertDialogAction>
        </AlertDialogFooter>
      </AlertDialogContent>
    </AlertDialog>
  );
}
