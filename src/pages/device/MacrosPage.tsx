import { Workflow } from "lucide-react";

import { StubPage } from "../../components/ui/StubPage";

export function MacrosPage() {
  return (
    <StubPage
      title="Macros"
      description="Gravação, edição e organização de macros."
      icon={Workflow}
      roadmapNote="Planejado para a Fase 8. O protocolo de macros do X11 está parcialmente documentado por terceiros; precisa de validação antes de qualquer escrita no dispositivo."
    />
  );
}
