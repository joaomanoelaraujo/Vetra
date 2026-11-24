import { Layers, Pencil, Play, Plus, Trash2 } from "lucide-react";
import { useEffect, useState } from "react";

import { EmptyState } from "../../components/ui/EmptyState";
import { PageHeader } from "../../components/ui/PageHeader";
import type { Profile } from "../../lib/types";
import { activeDevice, useDeviceStore } from "../../store/deviceStore";
import { useProfilesStore } from "../../store/profilesStore";

const DPI_OPTIONS = [400, 800, 1200, 1600, 2400, 3200, 5000];
const POLLING_RATE_OPTIONS = [125, 250, 500, 1000];

interface FormState {
  name: string;
  dpi: number | null;
  pollingRateHz: number | null;
  linkedExecutable: string;
}

const EMPTY_FORM: FormState = { name: "", dpi: null, pollingRateHz: null, linkedExecutable: "" };

function ProfileForm({
  initial,
  onCancel,
  onSubmit,
}: {
  initial: FormState;
  onCancel: () => void;
  onSubmit: (form: FormState) => Promise<void>;
}) {
  const [form, setForm] = useState(initial);
  const [error, setError] = useState<string | null>(null);
  const [saving, setSaving] = useState(false);

  async function submit() {
    setSaving(true);
    setError(null);
    try {
      await onSubmit(form);
    } catch (err) {
      setError(String(err));
    } finally {
      setSaving(false);
    }
  }

  return (
    <div className="rounded-lg border border-accent/40 bg-surface px-5 py-4">
      <div className="mb-3">
        <label className="mb-1 block text-xs font-medium text-tertiary">Nome</label>
        <input
          type="text"
          value={form.name}
          onChange={(e) => setForm({ ...form, name: e.target.value })}
          placeholder="ex: Jogos competitivos"
          className="w-full rounded-md border border-border bg-bg px-3 py-1.5 text-sm text-primary"
        />
      </div>

      <div className="mb-3 grid grid-cols-2 gap-3">
        <div>
          <label className="mb-1 block text-xs font-medium text-tertiary">DPI (opcional)</label>
          <select
            value={form.dpi ?? ""}
            onChange={(e) => setForm({ ...form, dpi: e.target.value ? Number(e.target.value) : null })}
            className="w-full rounded-md border border-border bg-bg px-3 py-1.5 text-sm text-primary"
          >
            <option value="">Não alterar</option>
            {DPI_OPTIONS.map((d) => (
              <option key={d} value={d}>
                {d}
              </option>
            ))}
          </select>
        </div>
        <div>
          <label className="mb-1 block text-xs font-medium text-tertiary">Polling rate (opcional)</label>
          <select
            value={form.pollingRateHz ?? ""}
            onChange={(e) => setForm({ ...form, pollingRateHz: e.target.value ? Number(e.target.value) : null })}
            className="w-full rounded-md border border-border bg-bg px-3 py-1.5 text-sm text-primary"
          >
            <option value="">Não alterar</option>
            {POLLING_RATE_OPTIONS.map((hz) => (
              <option key={hz} value={hz}>
                {hz} Hz
              </option>
            ))}
          </select>
        </div>
      </div>

      <div className="mb-4">
        <label className="mb-1 block text-xs font-medium text-tertiary">
          Executável vinculado (opcional — para alternância automática em Automações)
        </label>
        <input
          type="text"
          value={form.linkedExecutable}
          onChange={(e) => setForm({ ...form, linkedExecutable: e.target.value })}
          placeholder="ex: valorant.exe"
          className="w-full rounded-md border border-border bg-bg px-3 py-1.5 text-sm text-primary"
        />
      </div>

      {error && <div className="mb-3 rounded-md border border-danger/30 bg-danger-muted px-3 py-2 text-xs text-danger">{error}</div>}

      <div className="flex items-center gap-2">
        <button
          type="button"
          disabled={saving}
          onClick={submit}
          className="rounded-md bg-accent px-3 py-1.5 text-xs font-medium text-on-accent transition-colors duration-100 hover:bg-accent-hover disabled:opacity-50"
        >
          {saving ? "Salvando..." : "Salvar"}
        </button>
        <button
          type="button"
          onClick={onCancel}
          className="rounded-md border border-border px-3 py-1.5 text-xs font-medium text-secondary hover:bg-surface-hover"
        >
          Cancelar
        </button>
      </div>
    </div>
  );
}

function ProfileCard({
  profile,
  onEdit,
  onDelete,
  onApply,
  applying,
  canApply,
}: {
  profile: Profile;
  onEdit: () => void;
  onDelete: () => void;
  onApply: () => void;
  applying: boolean;
  canApply: boolean;
}) {
  return (
    <div className="flex items-center justify-between rounded-lg border border-border bg-surface px-4 py-3">
      <div className="min-w-0 flex-1">
        <div className="truncate text-sm font-medium text-primary">{profile.name}</div>
        <div className="mt-0.5 flex flex-wrap gap-x-3 text-xs text-tertiary">
          {profile.dpi != null && <span>{profile.dpi} DPI</span>}
          {profile.pollingRateHz != null && <span>{profile.pollingRateHz} Hz</span>}
          {profile.linkedExecutable && <span>vinculado a {profile.linkedExecutable}</span>}
          {profile.dpi == null && profile.pollingRateHz == null && <span>Sem valores definidos</span>}
        </div>
      </div>
      <div className="flex shrink-0 items-center gap-1.5">
        <button
          type="button"
          disabled={!canApply || applying}
          onClick={onApply}
          title="Aplicar agora"
          className="flex items-center gap-1 rounded-md border border-border px-2 py-1.5 text-xs font-medium text-secondary transition-colors duration-100 hover:bg-surface-hover hover:text-primary disabled:cursor-not-allowed disabled:opacity-40"
        >
          <Play size={12} />
          {applying ? "Aplicando..." : "Aplicar"}
        </button>
        <button type="button" onClick={onEdit} title="Editar" className="rounded-md border border-border p-1.5 text-secondary hover:bg-surface-hover hover:text-primary">
          <Pencil size={12} />
        </button>
        <button type="button" onClick={onDelete} title="Excluir" className="rounded-md border border-border p-1.5 text-secondary hover:bg-danger-muted hover:text-danger">
          <Trash2 size={12} />
        </button>
      </div>
    </div>
  );
}

export function ProfilesPage() {
  const { profiles, error, refresh, createProfile, updateProfile, deleteProfile, applyProfile } = useProfilesStore();
  const devices = useDeviceStore((s) => s.devices);
  const liveState = useDeviceStore((s) => s.liveState);
  const device = activeDevice(devices);
  const confirmed = liveState?.identity.kind === "confirmed";

  const [creating, setCreating] = useState(false);
  const [editingId, setEditingId] = useState<string | null>(null);
  const [applyingId, setApplyingId] = useState<string | null>(null);
  const [applyError, setApplyError] = useState<string | null>(null);

  useEffect(() => {
    refresh();
  }, [refresh]);

  async function handleApply(id: string) {
    setApplyingId(id);
    setApplyError(null);
    try {
      await applyProfile(id);
    } catch (err) {
      setApplyError(String(err));
    } finally {
      setApplyingId(null);
    }
  }

  const editing = profiles.find((p) => p.id === editingId);

  return (
    <div>
      <PageHeader
        title="Perfis"
        description="Perfis locais que agrupam DPI e polling rate, aplicáveis com um clique ou automaticamente por aplicativo (Automações)."
      />
      <div className="p-5">
        <p className="mb-4 text-xs text-tertiary">
          Um perfil só guarda o que o Vetra sabe escrever no X11 hoje (DPI de um estágio, polling rate) — botões,
          macros e iluminação dependem da Fase 8, ainda não implementada. "Aplicar" reenvia os mesmos comandos já
          validados em hardware na página Desempenho, não grava nada no próprio dispositivo.
        </p>

        {error && <div className="mb-4 rounded-md border border-danger/30 bg-danger-muted px-3 py-2 text-sm text-danger">{error}</div>}
        {applyError && <div className="mb-4 rounded-md border border-danger/30 bg-danger-muted px-3 py-2 text-sm text-danger">{applyError}</div>}

        {!device && (
          <div className="mb-4 rounded-md border border-warning/30 bg-warning-muted px-3 py-2 text-sm text-warning">
            Nenhum dispositivo conectado — você pode criar e editar perfis, mas "Aplicar" ficará desabilitado até um
            X11 confirmado estar conectado.
          </div>
        )}

        <div className="space-y-2">
          {profiles
            .filter((p) => p.id !== editingId)
            .map((profile) => (
              <ProfileCard
                key={profile.id}
                profile={profile}
                onEdit={() => {
                  setEditingId(profile.id);
                  setCreating(false);
                }}
                onDelete={() => deleteProfile(profile.id)}
                onApply={() => handleApply(profile.id)}
                applying={applyingId === profile.id}
                canApply={confirmed}
              />
            ))}

          {editing && (
            <ProfileForm
              initial={{
                name: editing.name,
                dpi: editing.dpi,
                pollingRateHz: editing.pollingRateHz,
                linkedExecutable: editing.linkedExecutable ?? "",
              }}
              onCancel={() => setEditingId(null)}
              onSubmit={async (form) => {
                await updateProfile(editing.id, { ...form, linkedExecutable: form.linkedExecutable || null });
                setEditingId(null);
              }}
            />
          )}
        </div>

        {profiles.length === 0 && !creating && (
          <EmptyState icon={Layers} title="Nenhum perfil ainda" description="Crie um perfil para começar a reaplicar configurações com um clique." />
        )}

        {creating ? (
          <div className="mt-3">
            <ProfileForm
              initial={EMPTY_FORM}
              onCancel={() => setCreating(false)}
              onSubmit={async (form) => {
                await createProfile({ ...form, linkedExecutable: form.linkedExecutable || null });
                setCreating(false);
              }}
            />
          </div>
        ) : (
          <button
            type="button"
            onClick={() => {
              setCreating(true);
              setEditingId(null);
            }}
            className="mt-3 flex items-center gap-1.5 rounded-md border border-dashed border-border px-3 py-2 text-xs font-medium text-secondary transition-colors duration-100 hover:bg-surface-hover hover:text-primary"
          >
            <Plus size={13} />
            Novo perfil
          </button>
        )}
      </div>
    </div>
  );
}
