import { BarChart3 } from "lucide-react";

import { StubPage } from "../../components/ui/StubPage";

export function StatisticsPage() {
  return (
    <StubPage
      title="Estatísticas"
      description="Contagem de cliques, tempo de uso e distância percorrida — opcional e local."
      icon={BarChart3}
      roadmapNote="Planejado para a Fase 10, junto com o laboratório de diagnóstico de cliques e scroll."
    />
  );
}
