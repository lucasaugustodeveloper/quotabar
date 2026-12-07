import type { UsageWindow } from "@quotabar/contracts";

type Display = "used" | "remaining";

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

function resetLabel(resetsAt: string | null, now: number): string {
  if (resetsAt === null) return "não informado";
  const seconds = Math.ceil((Date.parse(resetsAt) - now) / 1000);
  if (seconds <= 0) return "passou; aguardando atualização";
  const days = Math.floor(seconds / 86400);
  const hours = Math.floor((seconds % 86400) / 3600);
  const minutes = Math.floor((seconds % 3600) / 60);
  const remainder = seconds % 60;
  if (days) return `${days}d ${hours}h`;
  if (hours) return `${hours}h ${minutes}min`;
  if (minutes) return `${minutes}min ${remainder}s`;
  return `${remainder}s`;
}

export function QuotaWindow({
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
        Reset {resetLabel(window.resetsAt, now)}
      </div>
    </div>
  );
}
