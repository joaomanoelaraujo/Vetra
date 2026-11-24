export function PageHeader({ title, description }: { title: string; description?: string }) {
  return (
    <div className="border-b border-border px-6 py-5">
      <h1 className="text-xl font-semibold text-primary">{title}</h1>
      {description && <p className="mt-1 text-sm text-secondary">{description}</p>}
    </div>
  );
}
