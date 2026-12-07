export type Preferences = {
  codexEnabled: boolean;
  claudeEnabled: boolean;
  geminiEnabled: boolean;
  display: "used" | "remaining";
  compact: boolean;
  refreshMinutes: number;
};

export function parsePreferences(value: unknown): Preferences {
  if (typeof value !== "object" || value === null) throw new Error("Configurações inválidas");
  const data = value as Record<string, unknown>;
  if (
    typeof data.codexEnabled !== "boolean" ||
    typeof data.claudeEnabled !== "boolean" ||
    typeof data.geminiEnabled !== "boolean" ||
    (data.display !== "used" && data.display !== "remaining") ||
    typeof data.compact !== "boolean" ||
    !Number.isInteger(data.refreshMinutes) ||
    (data.refreshMinutes as number) < 1 ||
    (data.refreshMinutes as number) > 1440
  )
    throw new Error("Configurações inválidas");
  return data as Preferences;
}
