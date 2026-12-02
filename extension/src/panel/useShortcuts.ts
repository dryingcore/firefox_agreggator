import { useEffect, useState } from "react";

export interface Shortcuts {
  panel: string | undefined;
  /** Shortcuts of ws-1…ws-9 that are set, in order. */
  switches: string[];
}

/** Reads the user's actual shortcuts (they can be remapped in about:addons). */
export function useShortcuts(): Shortcuts {
  const [shortcuts, setShortcuts] = useState<Shortcuts>({ panel: undefined, switches: [] });
  useEffect(() => {
    void browser.commands
      .getAll()
      .then((all) => {
        const get = (name: string) => all.find((c) => c.name === name)?.shortcut || undefined;
        const switches = [1, 2, 3, 4, 5, 6, 7, 8, 9].map((i) => get(`ws-${i}`)).filter((s): s is string => !!s);
        setShortcuts({ panel: get("_execute_action"), switches });
      })
      .catch(() => undefined);
  }, []);
  return shortcuts;
}
