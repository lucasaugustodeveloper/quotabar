import React, { useEffect, useState } from "react";
import { createRoot } from "react-dom/client";
import { providerUsageSchema, type ProviderUsage } from "@quotabar/contracts";
import "./style.css";

type UsageSnapshot = {
  usage: ProviderUsage | null;
  lastFailure: ProviderUsage | null;
  stale: boolean;
};

declare global {
  interface Window {
    __TAURI__?: { core: { invoke: <T>(command: string) => Promise<T> } };
  }
}

function parseSnapshot(value: unknown): UsageSnapshot {
  if (typeof value !== "object" || value === null) throw new Error("Snapshot inválido");
  const data = value as Record<string, unknown>;
  return {
    usage: data.usage == null ? null : providerUsageSchema.parse(data.usage),
    lastFailure: data.lastFailure == null ? null : providerUsageSchema.parse(data.lastFailure),
    stale: data.stale === true,
  };
}

function percentage(value: number | null): string {
  return value === null ? "N/D" : `${Math.round(value)}%`;
}

function displayWindowName(id: string, fallback: string): string {
  if (id === "primary") return "Daily";
  if (id === "secondary") return "Weekly";
  return fallback;
}

function duration(value: number | null): string {
  if (value === null) return "N/D";
  if (value % 86400 === 0) return `${value / 86400} dias`;
  if (value % 3600 === 0) return `${value / 3600} horas`;
  return `${value / 60} minutos`;
}

function App() {
  const [snapshot, setSnapshot] = useState<UsageSnapshot | null>(null);
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    let active = true;
    async function load() {
      try {
        if (!window.__TAURI__) throw new Error("Tauri indisponível");
        const next = parseSnapshot(await window.__TAURI__.core.invoke("get_usage_snapshot"));
        if (active) {
          setSnapshot(next);
          setError(null);
        }
      } catch {
        if (active) setError("Não foi possível consultar os dados locais.");
      }
    }
    void load();
    const interval = window.setInterval(() => void load(), 3000);
    return () => {
      active = false;
      window.clearInterval(interval);
    };
  }, []);

  const usage = snapshot?.usage;
  return (
    <main>
      <header>
        <h1>QuotaBar</h1>
        <span>CLI</span>
      </header>
      <section aria-label="Cotas do Codex">
        <h2>Codex</h2>
        {error && <p role="alert">{error}</p>}
        {!error && !snapshot && <p>Carregando…</p>}
        {!error && snapshot && !usage && <p>Consultando cotas…</p>}
        {usage && (
          <>
            <p className="status">
              Estado: {usage.status}
              {snapshot?.stale ? " · dados antigos" : ""}
            </p>
            {usage.windows.length === 0 && <p>Cotas indisponíveis (N/D).</p>}
            {usage.windows.map((window) => (
              <div className="window" key={window.id}>
                <h3>{displayWindowName(window.id, window.label)}</h3>
                <p>Janela: {duration(window.durationSeconds)}</p>
                <p>
                  Restante: <strong>{percentage(window.remainingPercent)}</strong>
                </p>
                <p>Usado: {percentage(window.usedPercent)}</p>
                <p>Reset: {window.resetsAt ?? "N/D"}</p>
              </div>
            ))}
            {usage.updatedAt && <p className="updated">Atualizado: {usage.updatedAt}</p>}
            {snapshot?.lastFailure && (
              <p className="status">Última consulta: {snapshot.lastFailure.status}</p>
            )}
          </>
        )}
      </section>
    </main>
  );
}

createRoot(document.getElementById("root")!).render(
  <React.StrictMode>
    <App />
  </React.StrictMode>,
);
