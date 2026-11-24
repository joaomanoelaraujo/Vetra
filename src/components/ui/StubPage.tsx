import { Construction, type LucideIcon } from "lucide-react";

import { EmptyState } from "./EmptyState";
import { PageHeader } from "./PageHeader";

export function StubPage({
  title,
  description,
  icon = Construction,
  roadmapNote,
}: {
  title: string;
  description: string;
  icon?: LucideIcon;
  roadmapNote: string;
}) {
  return (
    <div>
      <PageHeader title={title} description={description} />
      <EmptyState icon={icon} title="Ainda não implementado" description={roadmapNote} />
    </div>
  );
}
