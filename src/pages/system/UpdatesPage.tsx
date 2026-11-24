import { Download } from "lucide-react";

import { StubPage } from "../../components/ui/StubPage";

export function UpdatesPage() {
  return (
    <StubPage
      title="Atualizações"
      description="Verificação e instalação de novas versões do Vetra."
      icon={Download}
      roadmapNote="Planejado para a Fase 12, junto do instalador assinado e do canal de distribuição."
    />
  );
}
