import { BatteryCharging } from "lucide-react";

import { StubPage } from "../../components/ui/StubPage";

export function PowerPage() {
  return (
    <StubPage
      title="Energia"
      description="Histórico de bateria, autonomia estimada e limites de notificação."
      icon={BatteryCharging}
      roadmapNote="O parser do evento de bateria do X11 já foi implementado e testado (Fase 4), mas ainda não está conectado a uma leitura contínua em segundo plano nem a um histórico persistido. Chega na Fase 4 completa."
    />
  );
}
