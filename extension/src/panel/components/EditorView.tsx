import { useState, type FormEvent } from "react";
import { t } from "../../shared/i18n";
import { Button } from "./ui/button";
import { Input } from "./ui/input";
import { Label } from "./ui/label";
import { PaletteField } from "./PaletteField";
import { SubviewHeader } from "./SubviewHeader";
import { WorkspaceBadge } from "./WorkspaceBadge";

export interface WorkspaceDraft {
  name: string;
  color: string;
  icon?: string;
}

export interface EditorViewProps {
  mode: "create" | "edit";
  initial: WorkspaceDraft;
  onSubmit: (draft: { name: string; color: string; icon: string | undefined }) => void;
  onBack: () => void;
}

export function EditorView({ mode, initial, onSubmit, onBack }: EditorViewProps) {
  const [name, setName] = useState(initial.name);
  const [color, setColor] = useState(initial.color);
  const [icon, setIcon] = useState(initial.icon ?? "");
  const trimmed = name.trim();

  const submit = (e?: FormEvent) => {
    e?.preventDefault();
    if (trimmed) onSubmit({ name: trimmed, color, icon: icon.trim() || undefined });
  };

  return (
    <div className="flex flex-col">
      <SubviewHeader
        onBack={onBack}
        title={
          <>
            <WorkspaceBadge ws={{ name: trimmed || "?", color, icon: icon.trim() || undefined }} />
            {t(mode === "create" ? "createTitle" : "editTitle")}
          </>
        }
      />
      <form onSubmit={submit} className="flex flex-col gap-3 p-3">
        <div className="grid grid-cols-[1fr_4rem] gap-2">
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="ws-name" className="text-xs">{t("nameLabel")}</Label>
            <Input id="ws-name" autoFocus value={name} maxLength={40} placeholder={t("namePlaceholder")} onChange={(e) => setName(e.target.value)} className="h-8 text-[13px]" />
          </div>
          <div className="flex flex-col gap-1.5">
            <Label htmlFor="ws-icon" className="text-xs">{t("iconLabel")}</Label>
            <Input id="ws-icon" value={icon} maxLength={2} title={t("iconHint")} placeholder="🙂" onChange={(e) => setIcon(e.target.value)} className="h-8 text-center text-[13px]" />
          </div>
        </div>
        <div className="flex flex-col gap-1.5">
          <span id="ws-color-label" className="text-xs font-medium">{t("colorLabel")}</span>
          <PaletteField value={color} onChange={setColor} labelledBy="ws-color-label" />
        </div>
        <div className="flex justify-end gap-2 pt-1">
          <Button type="button" variant="ghost" size="sm" onClick={onBack}>{t("cancel")}</Button>
          <Button type="submit" size="sm" disabled={!trimmed}>{t(mode === "create" ? "create" : "save")}</Button>
        </div>
      </form>
    </div>
  );
}
