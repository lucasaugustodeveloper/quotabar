import { renderToStaticMarkup } from "react-dom/server";
import { describe, expect, it } from "vitest";
import type { UsageWindow } from "@quotabar/contracts";
import { QuotaWindow } from "./QuotaWindow";

const base: UsageWindow = {
  id: "primary",
  label: "Primary",
  period: "session",
  durationSeconds: 18000,
  usedPercent: 42,
  remainingPercent: 58,
  resetsAt: "2026-01-01T05:00:00Z",
  model: null,
  sharedQuotaId: null,
};
const now = Date.parse("2026-01-01T04:59:58Z");

describe("quota window", () => {
  it("shows the selected percentage in the bar and updates its accessible value", () => {
    const used = renderToStaticMarkup(<QuotaWindow window={base} display="used" now={now} />);
    const remaining = renderToStaticMarkup(
      <QuotaWindow window={base} display="remaining" now={now} />,
    );

    expect(used).toContain("42% usado");
    expect(used).toContain('aria-valuenow="42"');
    expect(used).toContain("width:42%");
    expect(remaining).toContain("58% restante");
    expect(remaining).toContain('aria-valuenow="58"');
    expect(remaining).toContain("width:58%");
  });

  it("keeps missing percentages unknown and omits a measured bar", () => {
    const html = renderToStaticMarkup(
      <QuotaWindow
        window={{ ...base, remainingPercent: null, resetsAt: null }}
        display="remaining"
        now={now}
      />,
    );

    expect(html).toContain('aria-valuetext="N/D"');
    expect(html).not.toContain("aria-valuenow");
    expect(html).not.toContain("width:");
    expect(html).toContain("Reset não informado");
  });

  it("counts down locally, then marks an elapsed reset as awaiting new data", () => {
    const before = renderToStaticMarkup(<QuotaWindow window={base} display="used" now={now} />);
    const after = renderToStaticMarkup(
      <QuotaWindow window={base} display="used" now={now + 3000} />,
    );

    expect(before).toContain("Reset 2s");
    expect(after).toContain("Reset passou; aguardando atualização");
    expect(after).toContain("2026-01-01T05:00:00Z");
  });
});
