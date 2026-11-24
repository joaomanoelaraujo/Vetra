import { Gauge } from "lucide-react";

import { StubPage } from "../../components/ui/StubPage";

export function PerformancePage() {
  return (
    <StubPage
      title="Desempenho"
      description="DPI, polling rate, debounce, lift-off distance, motion sync e angle snapping."
      icon={Gauge}
      roadmapNote="O protocolo de DPI e polling rate do X11 já está implementado e testado isoladamente (Fase 3), mas a escrita ao vivo no dispositivo ainda não foi conectada à interface — chega na Fase 7."
    />
  );
}
