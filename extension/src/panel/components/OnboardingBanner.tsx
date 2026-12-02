import { Sparkles } from "lucide-react";
import { t } from "../../shared/i18n";
import { Button } from "./ui/button";

export interface OnboardingBannerProps {
  otherWindowCount: number;
  onImport: () => void;
  onDismiss: () => void;
}

export function OnboardingBanner({ otherWindowCount, onImport, onDismiss }: OnboardingBannerProps) {
  const importLabel =
    otherWindowCount === 1 ? t("importWindowsOne") : t("importWindowsMany", String(otherWindowCount));
  return (
    <section className="m-2 flex flex-col gap-2 rounded-lg border bg-muted/60 p-3 text-[12px] ">
      <h2 className="flex items-center gap-1.5 text-[13px] font-semibold">
        <Sparkles className="size-3.5 text-primary" aria-hidden />
        {t("onboardingTitle")}
      </h2>
      <p className="text-muted-foreground">{t("onboardingBody")}</p>
      <p className="text-muted-foreground">{t("onboardingRestore")}</p>
      <div className="flex flex-col gap-1.5 pt-1">
        {otherWindowCount > 0 && (
          <Button size="sm" className="h-auto min-h-7 whitespace-normal py-1 text-[12px]" onClick={onImport}>
            {importLabel}
          </Button>
        )}
        <Button size="sm" variant="ghost" className="h-7 text-[12px]" onClick={onDismiss}>
          {t("gotIt")}
        </Button>
      </div>
    </section>
  );
}
