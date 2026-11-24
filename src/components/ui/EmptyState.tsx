import type { LucideIcon } from "lucide-react";

export function EmptyState({
  icon: Icon,
  title,
  description,
}: {
  icon: LucideIcon;
  title: string;
  description: string;
}) {
  return (
    <div className="flex flex-col items-center justify-center gap-3 px-6 py-20 text-center">
      <div className="flex h-11 w-11 items-center justify-center rounded-md bg-surface text-tertiary">
        <Icon size={20} />
      </div>
      <div className="max-w-sm">
        <div className="text-md font-medium text-primary">{title}</div>
        <p className="mt-1 text-sm text-secondary">{description}</p>
      </div>
    </div>
  );
}
