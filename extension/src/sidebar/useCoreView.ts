import { useCallback, useEffect, useRef, useState } from "react";
import type { UiAction, View } from "../core-pkg/workspaces_core.js";

/**
 * Connects the sidebar to the background for this window. The background
 * pushes a fresh View after every change; the port reconnects if the event
 * page is restarted.
 */
export function useCoreView() {
  const [view, setView] = useState<View | null>(null);
  const [windowId, setWindowId] = useState<number | null>(null);
  const portRef = useRef<browser.runtime.Port | null>(null);

  useEffect(() => {
    let closed = false;
    const connect = (id: number) => {
      const port = browser.runtime.connect({ name: `sidebar:${id}` });
      portRef.current = port;
      port.onMessage.addListener((msg) => {
        const m = msg as { type?: string; view?: View };
        if (m.type === "view" && m.view) setView(m.view);
      });
      port.onDisconnect.addListener(() => {
        if (!closed) setTimeout(() => !closed && connect(id), 250);
      });
    };
    void browser.windows.getCurrent().then((w) => {
      if (closed || w.id === undefined) return;
      setWindowId(w.id);
      connect(w.id);
    });
    return () => {
      closed = true;
      portRef.current?.disconnect();
    };
  }, []);

  const send = useCallback((action: UiAction) => {
    portRef.current?.postMessage({ type: "action", action });
  }, []);

  return { view, windowId, send };
}
