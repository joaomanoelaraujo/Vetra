import { Layers } from "lucide-react";

import { StubPage } from "../../components/ui/StubPage";

export function ProfilesPage() {
  return (
    <StubPage
      title="Perfis"
      description="Perfis locais com associação a executáveis e alternância automática."
      icon={Layers}
      roadmapNote="Planejado para a Fase 9, após perfis poderem de fato ser aplicados ao dispositivo."
    />
  );
}
