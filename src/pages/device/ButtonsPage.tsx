import { MousePointerClick } from "lucide-react";

import { StubPage } from "../../components/ui/StubPage";

export function ButtonsPage() {
  return (
    <StubPage
      title="Botões"
      description="Editor visual de remapeamento de botões do Attack Shark X11."
      icon={MousePointerClick}
      roadmapNote="Planejado para a Fase 8, após a comunicação ao vivo com o dispositivo (Fase 7) estar concluída."
    />
  );
}
