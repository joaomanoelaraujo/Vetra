import { invoke } from "@tauri-apps/api/core";
import { useEffect, useState } from "react";

import { PageHeader } from "../../components/ui/PageHeader";

export function AboutPage() {
  const [version, setVersion] = useState<string | null>(null);

  useEffect(() => {
    invoke<string>("app_version").then(setVersion).catch(() => setVersion(null));
  }, []);

  return (
    <div>
      <PageHeader title="Sobre" description="Informações do software." />
      <div className="p-5">
        <div className="rounded-lg border border-border bg-surface px-5 py-4">
          <div className="text-md font-medium text-primary">Vetra</div>
          <div className="mt-1 text-sm text-secondary">Versão {version ?? "—"}</div>
          <p className="mt-3 max-w-xl text-sm text-secondary">
            Software independente de gerenciamento de periféricos, com suporte inicial ao Attack Shark X11. Não é
            afiliado ao fabricante do dispositivo. Funciona totalmente offline, sem conta e sem telemetria por
            padrão.
          </p>
        </div>
        <p className="mt-4 px-1 text-xs text-tertiary">
          O protocolo HID do Attack Shark X11 utilizado neste software foi documentado por terceiros via engenharia
          reversa, sob licença MIT — ver HARDWARE.md no repositório para as fontes e atribuições completas.
        </p>
      </div>
    </div>
  );
}
