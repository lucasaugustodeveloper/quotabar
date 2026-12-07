import { describe, expect, it } from "vitest";
import { parsePreferences } from "./preferences";

const valid = {
  codexEnabled: true,
  claudeEnabled: false,
  geminiEnabled: false,
  display: "remaining",
  compact: true,
  refreshMinutes: 15,
};

describe("preferences", () => {
  it("accepts persisted non-secret preferences", () => {
    expect(parsePreferences(valid)).toEqual(valid);
  });

  it("rejects invalid intervals and malformed values", () => {
    expect(() => parsePreferences({ ...valid, refreshMinutes: 0 })).toThrow();
    expect(() => parsePreferences({ ...valid, refreshMinutes: 1441 })).toThrow();
    expect(() => parsePreferences({ ...valid, display: "unknown" })).toThrow();
  });
});
