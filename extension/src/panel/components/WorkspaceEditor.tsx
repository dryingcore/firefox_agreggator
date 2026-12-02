import { useEffect, useState, type FormEvent } from "react";
import { t } from "../../shared/i18n";
import { Button } from "./ui/button";
import { Dialog, DialogContent, DialogFooter, DialogHeader, DialogTitle } from "./ui/dialog";
import { Input } from "./ui/input";
import { Label } from "./ui/label";
import { ColorField } from "./ColorField";
import { pushRecentColor } from "./recentColors";
import { WorkspaceBadge } from "./WorkspaceBadge";

export interface WorkspaceDraft {
  name: string;
  color: string;
  icon?: string;
}

export interface WorkspaceEditorProps {
  mode: "create" | "edit";
  open: boolean;
  onOpenChange: (open: boolean) => void;
  initial: WorkspaceDraft;
  onSubmit: (draft: { name: string; color: string; icon: string | undefined }) => void;
}

export function WorkspaceEditor({ mode, open, onOpenChange, initial, onSubmit }: WorkspaceEditorProps) {
  const [name, setName] = useState(initial.name);
  const [color, setColor] = useState(initial.color);
  const [icon, setIcon] = useState(initial.icon ?? "");

  useEffect(() => {
    if (open) {
      setName(initial.name);
      setColor(initial.color);
      setIcon(initial.icon ?? "");
    }
  }, [open, initial.name, initial.color, initial.icon]);

  const trimmed = name.trim();
  const submit = (e?: FormEvent) => {
    e?.preventDefault();
    if (!trimmed) return;
    pushRecentColor(color);
    onSubmit({ name: trimmed, color, icon: icon.trim() || undefined });
  };

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent className="max-w-[calc(100vw-1.5rem)] gap-4 p-4" showCloseButton={false}>
        <DialogHeader className="text-left">
          <DialogTitle className="flex items-center gap-2 text-[15px]">
            <WorkspaceBadge ws={{ name: trimmed || "?", color, icon: icon.trim() || undefined }} />
            {t(mode === "create" ? "createTitle" : "editTitle")}
          </DialogTitle>
        </DialogHeader>
        <form onSubmit={submit} className="flex flex-col gap-3">
          <div className="grid grid-cols-[1fr_4.5rem] gap-2">
            <div className="flex flex-col gap-1.5">
              <Label htmlFor="ws-name" className="text-xs">{t("nameLabel")}</Label>
              <Input
                id="ws-name"
                autoFocus
                value={name}
                maxLength={40}
                placeholder={t("namePlaceholder")}
                onChange={(e) => setName(e.target.value)}
                className="h-8 text-[13px]"
              />
            </div>
            <div className="flex flex-col gap-1.5">
              <Label htmlFor="ws-icon" className="text-xs">{t("iconLabel")}</Label>
              <Input
                id="ws-icon"
                value={icon}
                maxLength={2}
                title={t("iconHint")}
                placeholder="🙂"
                onChange={(e) => setIcon(e.target.value)}
                className="h-8 text-center text-[13px]"
              />
            </div>
          </div>
          <div className="flex flex-col gap-1.5">
            <span className="text-xs font-medium">{t("colorLabel")}</span>
            <ColorField value={color} onChange={setColor} />
          </div>
          <DialogFooter className="flex-row justify-end gap-2 pt-1">
            <Button type="button" variant="ghost" size="sm" onClick={() => onOpenChange(false)}>
              {t("cancel")}
            </Button>
            <Button type="submit" size="sm" disabled={!trimmed}>
              {t(mode === "create" ? "create" : "save")}
            </Button>
          </DialogFooter>
        </form>
      </DialogContent>
    </Dialog>
  );
}
