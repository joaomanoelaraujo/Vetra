import { Minus, Square, SquareStack, X } from "lucide-react";
import { useEffect, useState } from "react";

import { appWindow, closeWindow, minimizeWindow, toggleMaximizeWindow } from "../../lib/appWindow";

export function TitleBar() {
  const [maximized, setMaximized] = useState(false);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    appWindow.isMaximized().then(setMaximized);
    appWindow
      .onResized(() => {
        appWindow.isMaximized().then(setMaximized);
      })
      .then((fn) => {
        unlisten = fn;
      });
    return () => unlisten?.();
  }, []);

  return (
    <header
      data-tauri-drag-region
      onDoubleClick={toggleMaximizeWindow}
      className="flex h-9 shrink-0 items-center justify-between border-b border-border bg-sidebar pl-3"
    >
      <div data-tauri-drag-region className="flex items-center gap-2 text-xs font-medium text-secondary">
        <span className="h-2 w-2 rounded-full bg-accent" aria-hidden />
        <span data-tauri-drag-region>Vetra</span>
      </div>
      <div className="flex h-full items-stretch">
        <TitleBarButton label="Minimizar" onClick={minimizeWindow}>
          <Minus size={14} />
        </TitleBarButton>
        <TitleBarButton label={maximized ? "Restaurar" : "Maximizar"} onClick={toggleMaximizeWindow}>
          {maximized ? <SquareStack size={13} /> : <Square size={12} />}
        </TitleBarButton>
        <TitleBarButton label="Fechar" onClick={closeWindow} danger>
          <X size={14} />
        </TitleBarButton>
      </div>
    </header>
  );
}

function TitleBarButton({
  children,
  label,
  onClick,
  danger,
}: {
  children: React.ReactNode;
  label: string;
  onClick: () => void;
  danger?: boolean;
}) {
  return (
    <button
      type="button"
      aria-label={label}
      onClick={onClick}
      className={`flex w-11 items-center justify-center text-secondary transition-colors duration-100 hover:text-primary ${
        danger ? "hover:bg-danger hover:text-white" : "hover:bg-surface-hover"
      }`}
    >
      {children}
    </button>
  );
}
