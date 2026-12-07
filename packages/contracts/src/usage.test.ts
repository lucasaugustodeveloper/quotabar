import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { describe, expect, it } from "vitest";
import { providerUsageSchema } from "./usage";

const fixture = (name: string): unknown =>
  JSON.parse(
    readFileSync(
      fileURLToPath(new URL(`../../../tests/fixtures/${name}`, import.meta.url)),
      "utf8",
    ),
  );

describe("Codex usage contract", () => {
  it("preserves missing fields in partial usage", () => {
    const usage = providerUsageSchema.parse(fixture("codex-partial.json"));
    expect(usage.status).toBe("partial");
    expect(usage.windows[0]?.usedPercent).toBe(42);
    expect(usage.windows[0]?.remainingPercent).toBeNull();
    expect(usage.windows[1]?.usedPercent).toBeNull();
    expect(usage.account).toBeNull();
  });

  it.each(["codex-success.json", "codex-error.json", "codex-unavailable.json", "codex-stale.json"])(
    "accepts %s",
    (name) => expect(providerUsageSchema.safeParse(fixture(name)).success).toBe(true),
  );

  it("rejects invalid percentages, periods, and UTC timestamps", () => {
    const base = fixture("codex-partial.json") as Record<string, any>;
    for (const change of [
      { ...base, windows: [{ ...base.windows[0], usedPercent: 101 }] },
      { ...base, windows: [{ ...base.windows[0], usedPercent: Infinity }] },
      { ...base, windows: [{ ...base.windows[0], period: "dailyish" }] },
      { ...base, updatedAt: "2026-01-01T00:00:00" },
      { ...base, windows: [{ ...base.windows[0], durationSeconds: 0 }] },
    ]) {
      expect(providerUsageSchema.safeParse(change).success).toBe(false);
    }
  });
});
