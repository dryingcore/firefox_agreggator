import { ChevronLeft } from "lucide-react";
import type { ReactNode } from "react";
import { t } from "../../shared/i18n";

/** Firefox-panel style subview header: back arrow + centered title. */
export function SubviewHeader({ title, onBack }: { title: ReactNode; onBack: () => void }) {
  return (
    <header className="grid h-10 shrink-0 grid-cols-[1.75rem_1fr_1.75rem] items-center border-b px-1.5">
      <button
        type="button"
        aria-label={t("back")}
        onClick={onBack}
        className="inline-flex size-7 items-center justify-center rounded-md text-muted-foreground outline-none hover:bg-accent hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring"
      >
        <ChevronLeft className="size-4" />
      </button>
      <h2 className="flex items-center justify-center gap-2 truncate text-[13px] font-semibold">{title}</h2>
    </header>
  );
}
