import { z } from "zod";

const percentage = z.number().min(0).max(100).nullable();
const utcTimestamp = z.iso.datetime({ offset: false }).nullable();

export const usageWindowSchema = z.object({
  id: z.string().trim().min(1),
  label: z.string().trim().min(1),
  period: z.enum(["session", "daily", "weekly", "monthly", "custom"]),
  durationSeconds: z.number().int().positive().nullable(),
  usedPercent: percentage,
  remainingPercent: percentage,
  resetsAt: utcTimestamp,
  model: z.string().nullable(),
  sharedQuotaId: z.string().nullable(),
});

export const providerUsageSchema = z.object({
  provider: z.literal("codex"),
  source: z.literal("cli"),
  plan: z.string().nullable(),
  account: z.string().nullable(),
  status: z.enum([
    "connected",
    "partial",
    "disconnected",
    "expired",
    "unavailable",
    "error",
    "stale",
  ]),
  windows: z.array(usageWindowSchema),
  updatedAt: utcTimestamp,
  error: z.string().nullable(),
});

export type ProviderUsage = z.infer<typeof providerUsageSchema>;
export type UsageWindow = z.infer<typeof usageWindowSchema>;
