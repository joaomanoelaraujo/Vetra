import { Zap } from "lucide-react";

import { StubPage } from "../../components/ui/StubPage";

export function AutomationsPage() {
  return (
    <StubPage
      title="Automações"
      description="Regras de alternância automática de perfil por aplicativo em primeiro plano."
      icon={Zap}
      roadmapNote="Depende do sistema de Perfis (Fase 9) estar pronto primeiro."
    />
  );
}
