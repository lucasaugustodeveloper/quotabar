import React, { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { providerUsageSchema, type ProviderUsage, type UsageWindow } from "@quotabar/contracts";
import "./style.css";

type Snapshot = { usage: ProviderUsage | null; lastFailure: ProviderUsage | null; stale: boolean };
type Page = "overview" | "codex" | "claude" | "gemini" | "history";
type Source = "all" | "cli" | "web";
type Display = "used" | "remaining";
type Provider = "codex" | "claude" | "gemini";
declare global {
  interface Window {
    __TAURI__?: { core: { invoke: <T>(command: string) => Promise<T> } };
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
function percent(value: number | null): string {
  return value === null ? "N/D" : `${Math.round(value)}%`;
}
function duration(seconds: number): string {
  if (seconds % 86400 === 0) return `${seconds / 86400} dias`;
  if (seconds % 3600 === 0) return `${seconds / 3600} horas`;
  return `${Math.round(seconds / 60)} min`;
}
function windowName(window: UsageWindow): string {
  const names: Record<UsageWindow["period"], string> = {
    session: "Sessão",
    daily: "Diário",
    weekly: "Semanal",
    monthly: "Mensal",
    custom: window.label === "Primary" || window.label === "Secondary" ? "Janela" : window.label,
  };
  return window.durationSeconds
    ? `${names[window.period]} · ${duration(window.durationSeconds)}`
    : names[window.period];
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
function QuotaWindow({
  window,
  display,
  now,
}: {
  window: UsageWindow;
  display: Display;
  now: number;
}) {
  const selected = display === "used" ? window.usedPercent : window.remainingPercent;
  const other = display === "used" ? window.remainingPercent : window.usedPercent;
  return (
    <div className="quota-window">
      <div className="quota-heading">
        <span>{windowName(window)}</span>
        <strong>
          {percent(selected)}
          {selected === null ? "" : display === "used" ? " usado" : " restante"}
        </strong>
        <span className="quota-other">
          {percent(other)}
          {other === null ? "" : display === "used" ? " restante" : " usado"}
        </span>
      </div>
      <div
        className="quota-track"
        role="progressbar"
        aria-label={`${windowName(window)}: ${display === "used" ? "usado" : "restante"}`}
        aria-valuemin={0}
        aria-valuemax={100}
        aria-valuenow={selected ?? undefined}
        aria-valuetext={percent(selected)}
      >
        {selected !== null && <span style={{ width: `${selected}%` }} />}
      </div>
      <div className="reset" title={window.resetsAt ?? undefined}>
        Reset{" "}
        {window.resetsAt ? relative((Date.parse(window.resetsAt) - now) / 1000) : "não informado"}
      </div>
    </div>
  );
}

function App() {
  const [snapshot, setSnapshot] = useState<Snapshot | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [page, setPage] = useState<Page>("overview");
  const [source, setSource] = useState<Source>("all");
  const [display, setDisplay] = useState<Display>("used");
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
  const usage = snapshot?.usage;
  const connected = usage && ["connected", "partial", "stale"].includes(usage.status) ? 1 : 0;
  const measured =
    usage?.windows.flatMap((item) => (item.usedPercent === null ? [] : [item.usedPercent])) ?? [];
  const greatest = measured.length ? Math.max(...measured) : null;
  const resets =
    usage?.windows.flatMap((item) => (item.resetsAt ? [Date.parse(item.resetsAt)] : [])) ?? [];
  const nextReset = resets.filter((time) => time > now).sort((a, b) => a - b)[0];
  const visible = providers.filter((provider) => page === "overview" || page === provider.id);
  return (
    <main className="app-shell">
      <header className="app-header">
        <div>
          <h1>QuotaBar</h1>
          <p>Monitor de uso das suas assinaturas de IA</p>
        </div>
        <button
          className="icon-button"
          type="button"
          aria-label="Configurações"
          title="Configurações em uma próxima etapa"
          disabled
        >
          ⚙
        </button>
      </header>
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
                onClick={() => setDisplay(id)}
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
          {visible.map((provider) => {
            const current = provider.id === "codex" ? usage : null;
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
          {usage?.updatedAt
            ? `Atualizado há ${relative((now - Date.parse(usage.updatedAt)) / 1000)}`
            : "Sem atualização"}
          {snapshot?.stale ? " · Dados antigos" : ""} · Somente Codex CLI integrado
        </span>
        <button type="button" disabled title="Atualização manual em uma próxima etapa">
          Atualizar agora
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
