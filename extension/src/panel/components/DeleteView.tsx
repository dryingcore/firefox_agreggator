import type { WorkspaceView } from "../../core-pkg/workspaces_core.js";
import { t } from "../../shared/i18n";
import { Button } from "./ui/button";
import { SubviewHeader } from "./SubviewHeader";

export interface DeleteViewProps {
  ws: Pick<WorkspaceView, "name" | "tabCount">;
  canDelete: boolean;
  onConfirm: () => void;
  onBack: () => void;
}

export function DeleteView({ ws, canDelete, onConfirm, onBack }: DeleteViewProps) {
  const n = ws.tabCount;
  const confirm = n === 0 ? t("deleteConfirm") : n === 1 ? t("deleteConfirmOne") : t("deleteConfirmMany", String(n));
  return (
    <div className="flex flex-col">
      <SubviewHeader title={t("delete").replace("…", "")} onBack={onBack} />
      <div className="flex flex-col gap-2 p-3 text-[12px]">
        <p className="text-[13px] font-semibold">{t("deleteTitle", ws.name)}</p>
        <p className="text-muted-foreground">{canDelete ? (n === 0 ? t("deleteBodyEmpty") : t("deleteBody")) : t("deleteOnlyOne")}</p>
        <div className="flex flex-col gap-1.5 pt-2">
          <Button size="sm" variant="destructive" disabled={!canDelete} onClick={onConfirm}>{confirm}</Button>
          <Button size="sm" variant="ghost" onClick={onBack}>{t("cancel")}</Button>
        </div>
      </div>
    </div>
  );
}
