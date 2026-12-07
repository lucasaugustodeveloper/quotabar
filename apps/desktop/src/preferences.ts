export type Preferences = {
  codexEnabled: boolean;
  claudeEnabled: boolean;
  geminiEnabled: boolean;
  display: "used" | "remaining";
  compact: boolean;
  refreshMinutes: number;
  notificationsEnabled: boolean;
  theme: "moon" | "dawn";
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
    (data.refreshMinutes as number) > 1440 ||
    (data.notificationsEnabled !== undefined && typeof data.notificationsEnabled !== "boolean") ||
    (data.theme !== undefined && data.theme !== "moon" && data.theme !== "dawn")
  )
    throw new Error("Configurações inválidas");
  return {
    ...data,
    notificationsEnabled: data.notificationsEnabled === true,
    theme: data.theme === "dawn" ? "dawn" : "moon",
  } as Preferences;
}
