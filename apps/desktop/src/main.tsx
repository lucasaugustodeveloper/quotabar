import React, { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { providerUsageSchema, type ProviderUsage } from "@quotabar/contracts";
import { QuotaWindow } from "./QuotaWindow";
import { parsePreferences, type Preferences } from "./preferences";
import "./style.css";

type Snapshot = { usage: ProviderUsage | null; lastFailure: ProviderUsage | null; stale: boolean };
type Page = "overview" | "codex" | "claude" | "gemini" | "history";
type Source = "all" | "cli" | "web";
type Display = "used" | "remaining";
type Provider = "codex" | "claude" | "gemini";
declare global {
  interface Window {
    __TAURI__?: {
      core: { invoke: <T>(command: string, args?: Record<string, unknown>) => Promise<T> };
    };
  }
}

const providers: { id: Provider; name: string; company: string; initial: string }[] = [
  { id: "codex", name: "Codex", company: "OpenAI", initial: "O" },
  { id: "claude", name: "Claude Code", company: "Anthropic", initial: "C" },
  { id: "gemini", name: "Gemini CLI", company: "Google", initial: "G" },
];

function parseSnapshot(value: unknown): Snapshot {
  if (typeof value !== "object" || value === null) throw new Error("Snapshot inválido");
  const data = value as Record<string, unknown>;
  return {
    usage: data.usage == null ? null : providerUsageSchema.parse(data.usage),
    lastFailure: data.lastFailure == null ? null : providerUsageSchema.parse(data.lastFailure),
    stale: data.stale === true,
  };
}
function relative(seconds: number): string {
  const total = Math.max(0, Math.ceil(seconds));
  if (total === 0) return "agora";
  const days = Math.floor(total / 86400),
    hours = Math.floor((total % 86400) / 3600);
  const minutes = Math.floor((total % 3600) / 60),
    remainder = total % 60;
  if (days) return `${days}d ${hours}h`;
  if (hours) return `${hours}h ${minutes}min`;
  if (minutes) return `${minutes}min ${remainder}s`;
  return `${remainder}s`;
}
function statusLabel(status: ProviderUsage["status"] | undefined, stale: boolean): string {
  if (stale) return "Dados antigos";
  const labels: Record<ProviderUsage["status"], string> = {
    connected: "Conectado",
    partial: "Dados parciais",
    disconnected: "Desconectado",
    expired: "Sessão expirada",
    unavailable: "Indisponível",
    error: "Erro",
    stale: "Dados antigos",
  };
  return status ? labels[status] : "Não integrado";
}
function App() {
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [page, setPage] = useState<Page>("overview");
  const [source, setSource] = useState<Source>("all");
  const [display, setDisplay] = useState<Display>("used");
  const [preferences, setPreferences] = useState<Preferences | null>(null);
  const [draft, setDraft] = useState<Preferences | null>(null);
  const [settingsOpen, setSettingsOpen] = useState(false);
  const [saving, setSaving] = useState(false);
  const [refreshing, setRefreshing] = useState(false);
  const [actionError, setActionError] = useState<string | null>(null);
  const [autostart, setAutostart] = useState(false);
  const [autostartBusy, setAutostartBusy] = useState(false);
  const [now, setNow] = useState(Date.now());
  useEffect(() => {
    let active = true;
    async function load() {
      try {
        if (!window.__TAURI__) throw new Error("Tauri indisponível");
        const data = parseSnapshot(await window.__TAURI__.core.invoke("get_usage_snapshot"));
        if (active) {
          setSnapshot(data);
          setError(null);
        }
      } catch {
        if (active) setError("Não foi possível consultar os dados locais.");
      }
    }
    void load();
    const poll = window.setInterval(() => void load(), 3000);
    const clock = window.setInterval(() => setNow(Date.now()), 1000);
    return () => {
      active = false;
      window.clearInterval(poll);
      window.clearInterval(clock);
    };
  }, []);
  useEffect(() => {
    if (!window.__TAURI__) return;
    let active = true;
    void window.__TAURI__.core
      .invoke("get_preferences")
      .then((value) => {
        const loaded = parsePreferences(value);
        if (active) {
          setPreferences(loaded);
          setDraft(loaded);
          setDisplay(loaded.display);
        }
      })
      .catch(() => {
        if (active) setActionError("Não foi possível carregar as configurações.");
      });
    return () => {
      active = false;
    };
  }, []);
  useEffect(() => {
    if (!window.__TAURI__) return;
    void window.__TAURI__.core
      .invoke<boolean>("get_autostart")
      .then(setAutostart)
      .catch(() => {
        setActionError("Não foi possível consultar o início automático.");
      });
  }, []);

  async function changeAutostart(enabled: boolean) {
    if (!window.__TAURI__) return;
    setAutostartBusy(true);
    setActionError(null);
    try {
      setAutostart(await window.__TAURI__.core.invoke<boolean>("set_autostart", { enabled }));
    } catch {
      setActionError("Não foi possível alterar o início automático.");
    } finally {
      setAutostartBusy(false);
    }
  }

  async function savePreferences(next: Preferences) {
    if (!window.__TAURI__) return;
    setSaving(true);
    setActionError(null);
    try {
      const saved = parsePreferences(
        await window.__TAURI__.core.invoke("save_preferences", { preferences: next }),
      );
      setPreferences(saved);
      setDraft(saved);
      setDisplay(saved.display);
      setSettingsOpen(false);
    } catch {
      setActionError("Não foi possível salvar as configurações.");
    } finally {
      setSaving(false);
    }
  }

  async function refresh() {
    if (!window.__TAURI__) return;
    setRefreshing(true);
    setActionError(null);
    try {
      setSnapshot(parseSnapshot(await window.__TAURI__.core.invoke("refresh_usage")));
    } catch {
      setActionError("Não foi possível atualizar as cotas.");
    } finally {
      setRefreshing(false);
    }
  }
  const usage = snapshot?.usage;
  const codexEnabled = preferences?.codexEnabled ?? true;
  const connected =
    codexEnabled && usage && ["connected", "partial", "stale"].includes(usage.status) ? 1 : 0;
  const measured = codexEnabled
    ? (usage?.windows.flatMap((item) => (item.usedPercent === null ? [] : [item.usedPercent])) ??
      [])
    : [];
  const greatest = measured.length ? Math.max(...measured) : null;
  const resets = codexEnabled
    ? (usage?.windows.flatMap((item) => (item.resetsAt ? [Date.parse(item.resetsAt)] : [])) ?? [])
    : [];
  const nextReset = resets.filter((time) => time > now).sort((a, b) => a - b)[0];
  const visible = providers.filter(
    (provider) =>
      (page === "overview" || page === provider.id) &&
      (preferences === null || preferences[`${provider.id}Enabled`]),
  );
  return (
    <main
      className={`app-shell${preferences?.compact ? " compact" : ""}`}
      data-theme={preferences?.theme ?? "moon"}
    >
      <header className="app-header">
        <div>
          <h1>QuotaBar</h1>
          <p>Monitor de uso das suas assinaturas de IA</p>
        </div>
        <button
          className="icon-button"
          type="button"
          aria-label="Configurações"
          title="Configurações"
          aria-expanded={settingsOpen}
          onClick={() => {
            setDraft(preferences);
            setSettingsOpen(!settingsOpen);
          }}
        >
          ⚙
        </button>
      </header>
      {settingsOpen && draft && (
        <section className="settings-panel" aria-label="Configurações">
          <h2>Configurações</h2>
          <fieldset>
            <legend>Provedores exibidos</legend>
            <label>
              <input
                type="checkbox"
                checked={draft.codexEnabled}
                onChange={(event) => setDraft({ ...draft, codexEnabled: event.target.checked })}
              />{" "}
              Codex CLI
            </label>
            <label>
              <input
                type="checkbox"
                checked={draft.claudeEnabled}
                onChange={(event) => setDraft({ ...draft, claudeEnabled: event.target.checked })}
              />{" "}
              Claude Code (sem integração)
            </label>
            <label>
              <input
                type="checkbox"
                checked={draft.geminiEnabled}
                onChange={(event) => setDraft({ ...draft, geminiEnabled: event.target.checked })}
              />{" "}
              Gemini CLI (sem integração)
            </label>
          </fieldset>
          <label>
            Atualização automática (minutos)
            <input
              type="number"
              min="1"
              max="1440"
              step="1"
              value={draft.refreshMinutes}
              onChange={(event) =>
                setDraft({ ...draft, refreshMinutes: Number(event.target.value) })
              }
            />
          </label>
          <label>
            <input
              type="checkbox"
              checked={draft.compact}
              onChange={(event) => setDraft({ ...draft, compact: event.target.checked })}
            />{" "}
            Modo compacto
          </label>
          <label>
            Tema
            <select
              value={draft.theme}
              onChange={(event) =>
                setDraft({ ...draft, theme: event.target.value as Preferences["theme"] })
              }
            >
              <option value="moon">Rosé Pine Moon</option>
              <option value="dawn">Rosé Pine Dawn</option>
            </select>
          </label>
          <label>
            <input
              type="checkbox"
              checked={draft.notificationsEnabled}
              onChange={(event) =>
                setDraft({ ...draft, notificationsEnabled: event.target.checked })
              }
            />{" "}
            Alertas de uso e renovação do Codex
          </label>
          <button
            className="test-notification"
            type="button"
            onClick={() => {
              void window.__TAURI__?.core.invoke("test_notification").catch(() => {
                setActionError("Não foi possível enviar uma notificação de teste.");
              });
            }}
          >
            Testar notificação
          </button>
          <label>
            <input
              type="checkbox"
              checked={autostart}
              disabled={autostartBusy}
              onChange={(event) => void changeAutostart(event.target.checked)}
            />{" "}
            Iniciar com a sessão (aplica imediatamente)
          </label>
          <div className="settings-actions">
            <button type="button" onClick={() => setSettingsOpen(false)}>
              Cancelar
            </button>
            <button
              type="button"
              disabled={
                saving ||
                !Number.isInteger(draft.refreshMinutes) ||
                draft.refreshMinutes < 1 ||
                draft.refreshMinutes > 1440
              }
              onClick={() => void savePreferences(draft)}
            >
              {saving ? "Salvando…" : "Salvar"}
            </button>
          </div>
        </section>
      )}
      {actionError && (
        <p className="failure" role="alert">
          {actionError}
        </p>
      )}
      <nav className="top-nav" aria-label="Seções">
        {(
          [
            ["overview", "Visão geral"],
            ["codex", "Codex"],
            ["claude", "Claude"],
            ["gemini", "Gemini"],
            ["history", "Histórico"],
          ] as const
        ).map(([id, label]) => (
          <button
            key={id}
            type="button"
            className={page === id ? "active" : ""}
            aria-current={page === id ? "page" : undefined}
            onClick={() => setPage(id)}
          >
            {label}
          </button>
        ))}
      </nav>
      <section className="summary" aria-label="Resumo">
        <div className="summary-card">
          <span>Provedores conectados</span>
          <strong className="foam">{connected} / 3</strong>
        </div>
        <div className="summary-card">
          <span>Maior consumo</span>
          <strong className="rose">
            {greatest === null ? "N/D" : `${Math.round(greatest)}% · Codex`}
          </strong>
        </div>
        <div className="summary-card">
          <span>Próximo reset</span>
          <strong className="iris">{nextReset ? relative((nextReset - now) / 1000) : "N/D"}</strong>
        </div>
      </section>
      <div className="toolbar">
        <div className="segmented" aria-label="Fonte">
          {(
            [
              ["all", "Todos"],
              ["cli", "CLI"],
              ["web", "Web"],
            ] as const
          ).map(([id, label]) => (
            <button
              key={id}
              type="button"
              className={source === id ? "active" : ""}
              aria-pressed={source === id}
              onClick={() => setSource(id)}
            >
              {label}
            </button>
          ))}
        </div>
        <div className="display-control">
          <span>Exibir:</span>
          <div className="segmented" aria-label="Percentual exibido">
            {(
              [
                ["used", "Usado"],
                ["remaining", "Restante"],
              ] as const
            ).map(([id, label]) => (
              <button
                key={id}
                type="button"
                className={display === id ? "active" : ""}
                aria-pressed={display === id}
                onClick={() => {
                  setDisplay(id);
                  if (preferences) void savePreferences({ ...preferences, display: id });
                }}
              >
                {label}
              </button>
            ))}
          </div>
        </div>
      </div>
      {page === "history" ? (
        <p className="notice">Histórico ainda não disponível.</p>
      ) : source === "web" ? (
        <p className="notice">Integrações Web ainda não disponíveis.</p>
      ) : null}
      {page !== "history" && source !== "web" && (
        <section className="providers" aria-label="Provedores">
          {visible.length === 0 && <p className="notice">Nenhum provedor habilitado.</p>}
          {visible.map((provider) => {
            const current = provider.id === "codex" && codexEnabled ? usage : null;
            return (
              <article className={`provider-card ${provider.id}`} key={provider.id}>
                <div className="provider-identity">
                  <div className="identity-line">
                    <span className="provider-icon" aria-hidden="true">
                      {provider.initial}
                    </span>
                    <h2>{provider.name}</h2>
                  </div>
                  <p>{provider.company} · CLI</p>
                  <small>
                    {current?.plan ? `${current.plan} · ` : ""}
                    {provider.id === "codex" && !current
                      ? error
                        ? "Dados indisponíveis"
                        : "Consultando"
                      : statusLabel(current?.status, !!snapshot?.stale && provider.id === "codex")}
                  </small>
                </div>
                <div className="provider-windows">
                  {provider.id === "codex" && error && (
                    <p className="failure" role="alert">
                      {error}
                    </p>
                  )}
                  {current?.windows.length ? (
                    current.windows.map((item) => (
                      <QuotaWindow key={item.id} window={item} display={display} now={now} />
                    ))
                  ) : (
                    <p className="empty-quotas">
                      {provider.id === "codex" && !snapshot && !error
                        ? "Carregando cotas…"
                        : "Cotas indisponíveis (N/D)"}
                    </p>
                  )}
                  {provider.id === "codex" && snapshot?.lastFailure && (
                    <p className="failure">
                      Última consulta: {statusLabel(snapshot.lastFailure.status, false)}
                    </p>
                  )}
                </div>
              </article>
            );
          })}
        </section>
      )}
      <footer>
        <span>
          <i aria-hidden="true" />
          {codexEnabled && usage?.updatedAt
            ? `Atualizado há ${relative((now - Date.parse(usage.updatedAt)) / 1000)}`
            : "Sem atualização"}
          {snapshot?.stale ? " · Dados antigos" : ""} · Somente Codex CLI integrado
        </span>
        <button type="button" disabled={refreshing || !codexEnabled} onClick={() => void refresh()}>
          {refreshing ? "Atualizando…" : "Atualizar agora"}
        </button>
      </footer>
    </main>
  );
}
createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
