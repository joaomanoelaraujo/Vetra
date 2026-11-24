import { Lightbulb } from "lucide-react";

import { StubPage } from "../../components/ui/StubPage";

export function LightingPage() {
  return (
    <StubPage
      title="Iluminação"
      description="Cores, efeitos, brilho e velocidade do indicador LED do X11."
      icon={Lightbulb}
      roadmapNote="O protocolo de iluminação do X11 ainda não foi documentado por nenhuma fonte confiável que verificamos. Planejado para a Fase 8, condicionado a essa pesquisa."
    />
  );
}
